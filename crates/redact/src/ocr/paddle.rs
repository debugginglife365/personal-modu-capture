//! Linux 후보 엔진: PaddleOCR(글자 위치 DBNet + 한국어 읽기 CTC)를 ONNX Runtime으로 돌린다.
//!
//! 화면 캡처를 대상으로 하므로 기울지 않은 가로 글자만 다룬다.

use super::{fit, unscale, OcrEngine, OcrError, OcrOptions};
use crate::types::{Rect, TextBox};
use image::RgbImage;
use ort::environment::Environment;
use ort::session::Session;
use ort::value::Tensor;
use std::path::Path;
use std::sync::Mutex;

const MAX_SIDE: u32 = 2560;
const DET_THRESH: f32 = 0.3;
const DET_BOX_THRESH: f32 = 0.5;
const DET_UNCLIP: f32 = 1.5;
const REC_HEIGHT: u32 = 48;
const REC_MAX_WIDTH: u32 = 3200;

/// ONNX Runtime 환경은 프로세스에 하나만 만들 수 있다
static ENV: Mutex<Option<Environment>> = Mutex::new(None);

pub struct PaddleOcr {
    det: Mutex<Session>,
    rec: Mutex<Session>,
    dict: Vec<char>,
    scale: f32,
}

fn fail(e: impl std::fmt::Display) -> OcrError {
    OcrError::Engine(e.to_string())
}

impl PaddleOcr {
    pub fn open(options: &OcrOptions) -> Result<Self, OcrError> {
        for l in &options.languages {
            if !["ko", "en"].contains(&l.split('-').next().unwrap_or("")) {
                let available = vec!["ko".into(), "en".into()];
                return Err(OcrError::LanguageMissing { language: l.clone(), available });
            }
        }
        let files = options
            .paddle
            .as_ref()
            .ok_or_else(|| OcrError::Unsupported("Linux OCR 파일 위치(OcrOptions::paddle)가 없음".into()))?;
        for p in [&files.runtime, &files.det_model, &files.rec_model, &files.rec_config] {
            if !p.is_file() {
                return Err(OcrError::FileMissing(p.clone()));
            }
        }
        let config = std::fs::read_to_string(&files.rec_config).map_err(fail)?;
        let dict = parse_dict(&config).ok_or_else(|| OcrError::Engine("글자 목록을 읽지 못함".into()))?;
        let mut env = ENV.lock().unwrap_or_else(|e| e.into_inner());
        if env.is_none() {
            // 공식 배포본의 사용 기록 전송을 끈다
            let e = ort::init_from(&files.runtime).map_err(fail)?.with_telemetry(false).build().map_err(fail)?;
            *env = Some(e);
        }
        let env = env.as_ref().unwrap();
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 4);
        let load = |p: &Path| {
            Session::builder(env)
                .map_err(fail)?
                .with_intra_threads(threads)
                .map_err(fail)?
                .commit_from_file(p)
                .map_err(fail)
        };
        Ok(Self {
            det: Mutex::new(load(&files.det_model)?),
            rec: Mutex::new(load(&files.rec_model)?),
            dict,
            scale: options.scale,
        })
    }

    fn find_lines(&self, img: &RgbImage) -> Result<Vec<Rect>, OcrError> {
        // 32의 배수로 오른쪽·아래를 가장자리 색으로 채운다(늘리지 않아 작은 글자가 흐려지지 않는다)
        let (w, h) = img.dimensions();
        let (pw, ph) = (w.div_ceil(32) as usize * 32, h.div_ceil(32) as usize * 32);
        let (mean, std) = ([0.485, 0.456, 0.406], [0.229, 0.224, 0.225]);
        let mut data = vec![0f32; 3 * pw * ph];
        for y in 0..ph {
            for x in 0..pw {
                let p = img.get_pixel((x as u32).min(w - 1), (y as u32).min(h - 1));
                for c in 0..3 {
                    // 모델은 BGR 순서로 배웠다
                    data[c * pw * ph + y * pw + x] = (p[2 - c] as f32 / 255.0 - mean[c]) / std[c];
                }
            }
        }
        let input = Tensor::from_array(([1usize, 3, ph, pw], data)).map_err(fail)?;
        let mut det = self.det.lock().unwrap_or_else(|e| e.into_inner());
        let out = det.run(ort::inputs![input]).map_err(fail)?;
        let (shape, map) = out[0].try_extract_tensor::<f32>().map_err(fail)?;
        let dims: Vec<usize> = shape.iter().map(|&d| d as usize).collect();
        if dims.len() != 4 || dims[2] != ph || dims[3] != pw {
            return Err(OcrError::Engine("글자 위치 모델의 출력 모양이 다름".into()));
        }
        Ok(components(map, pw, ph, w as f32, h as f32))
    }

    fn read_line(&self, img: &RgbImage, r: Rect) -> Result<Option<TextBox>, OcrError> {
        let (x, y) = (r.x as u32, r.y as u32);
        let w = (r.w.ceil() as u32).min(img.width() - x).max(1);
        let h = (r.h.ceil() as u32).min(img.height() - y).max(1);
        let crop = image::imageops::crop_imm(img, x, y, w, h).to_image();
        let rw = ((w as f32 * REC_HEIGHT as f32 / h as f32).ceil() as u32).clamp(16, REC_MAX_WIDTH);
        let crop = image::imageops::resize(&crop, rw, REC_HEIGHT, image::imageops::FilterType::Triangle);
        // 너무 짧으면 읽기 모델이 불안정하므로 오른쪽을 0으로 채운다
        let (tw, th) = (rw.max(160) as usize, REC_HEIGHT as usize);
        let mut data = vec![0f32; 3 * tw * th];
        for (px, py, p) in crop.enumerate_pixels() {
            for c in 0..3 {
                data[c * tw * th + py as usize * tw + px as usize] = p[2 - c] as f32 / 127.5 - 1.0;
            }
        }
        let input = Tensor::from_array(([1usize, 3, th, tw], data)).map_err(fail)?;
        let mut rec = self.rec.lock().unwrap_or_else(|e| e.into_inner());
        let out = rec.run(ort::inputs![input]).map_err(fail)?;
        let (shape, probs) = out[0].try_extract_tensor::<f32>().map_err(fail)?;
        let dims: Vec<usize> = shape.iter().map(|&d| d as usize).collect();
        // 빈칸(blank) + 글자 목록 + 띄어쓰기
        if dims.len() != 3 || dims[2] != self.dict.len() + 2 {
            return Err(OcrError::Engine("글자 목록과 읽기 모델이 맞지 않음".into()));
        }
        let (steps, classes) = (dims[1], dims[2]);
        let step_px = tw as f32 / steps as f32 * w as f32 / rw as f32;
        // (글자, 처음 나온 칸, 마지막 칸, 확률)
        let mut found: Vec<(char, usize, usize, f32)> = Vec::new();
        let mut prev = 0;
        for t in 0..steps {
            let row = &probs[t * classes..(t + 1) * classes];
            let (k, p) = row.iter().enumerate().fold((0, f32::MIN), |m, (i, &v)| if v > m.1 { (i, v) } else { m });
            if k != 0 {
                if k == prev {
                    found.last_mut().unwrap().2 = t;
                } else {
                    found.push((self.dict.get(k - 1).copied().unwrap_or(' '), t, t, p));
                }
            }
            prev = k;
        }
        while found.last().is_some_and(|f| f.0 == ' ') {
            found.pop();
        }
        if found.is_empty() {
            return Ok(None);
        }
        let score = found.iter().map(|f| f.3).sum::<f32>() / found.len() as f32;
        if score < 0.4 {
            return Ok(None);
        }
        let centers: Vec<f32> =
            found.iter().map(|f| (r.x + (f.1 + f.2 + 1) as f32 / 2.0 * step_px).min(r.right())).collect();
        let chars = (0..found.len())
            .map(|i| {
                let a = if i == 0 { r.x } else { (centers[i - 1] + centers[i]) / 2.0 };
                let b = if i + 1 == found.len() { r.right() } else { (centers[i] + centers[i + 1]) / 2.0 };
                Rect::new(a, r.y, (b - a).max(0.0), r.h)
            })
            .collect();
        Ok(Some(TextBox { text: found.iter().map(|f| f.0).collect(), rect: r, chars, score }))
    }
}

impl OcrEngine for PaddleOcr {
    fn name(&self) -> &'static str {
        "paddle-ocr"
    }

    fn recognize(&self, image: &RgbImage) -> Result<Vec<TextBox>, OcrError> {
        let (img, k) = fit(image, self.scale, MAX_SIDE)?;
        // 위치는 맞춘 그림에서 찾고, 글자는 원래 그림에서 읽는다(줄어든 글자를 읽지 않게)
        let mut lines: Vec<TextBox> =
            self.find_lines(&img)?.into_iter().map(|r| TextBox::new("", r)).collect();
        unscale(&mut lines, k);
        let (w, h) = (image.width() as f32, image.height() as f32);
        let mut out = Vec::new();
        for l in lines {
            let r = l.rect;
            let (x, y) = (r.x.clamp(0.0, w - 1.0), r.y.clamp(0.0, h - 1.0));
            let r = Rect::new(x, y, (r.right().min(w) - x).max(1.0), (r.bottom().min(h) - y).max(1.0));
            out.extend(self.read_line(image, r)?);
        }
        Ok(out)
    }
}

/// 글자 지도에서 이어진 덩어리를 찾아 네모로 만들고, 학습 때 줄인 만큼 넓힌다.
fn components(map: &[f32], pw: usize, ph: usize, w: f32, h: f32) -> Vec<Rect> {
    let mut seen = vec![false; pw * ph];
    let mut stack = Vec::new();
    let mut out = Vec::new();
    for start in 0..pw * ph {
        if seen[start] || map[start] <= DET_THRESH {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        let (mut x0, mut y0, mut x1, mut y1) = (pw, ph, 0, 0);
        let (mut sum, mut n) = (0f32, 0usize);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % pw, i / pw);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            sum += map[i];
            n += 1;
            for ny in y.saturating_sub(1)..=(y + 1).min(ph - 1) {
                for nx in x.saturating_sub(1)..=(x + 1).min(pw - 1) {
                    let j = ny * pw + nx;
                    if !seen[j] && map[j] > DET_THRESH {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
        let (bw, bh) = ((x1 - x0 + 1) as f32, (y1 - y0 + 1) as f32);
        if bw < 3.0 || bh < 3.0 || sum / (n as f32) < DET_BOX_THRESH {
            continue;
        }
        let d = bw * bh * DET_UNCLIP / (2.0 * (bw + bh));
        let (x, y) = ((x0 as f32 - d).max(0.0), (y0 as f32 - d).max(0.0));
        let (r, b) = ((x1 as f32 + 1.0 + d).min(w), (y1 as f32 + 1.0 + d).min(h));
        if r - x >= 2.0 && b - y >= 2.0 {
            out.push(Rect::new(x, y, r - x, b - y));
        }
    }
    out
}

/// `inference.yml`의 `character_dict` 목록. 한 줄에 한 글자다.
fn parse_dict(yml: &str) -> Option<Vec<char>> {
    let body = yml.split_once("character_dict:")?.1;
    let mut out = Vec::new();
    for line in body.lines().skip(1) {
        let Some(v) = line.strip_prefix("  - ") else { break };
        let inner = |q: char| v.strip_prefix(q).and_then(|s| s.strip_suffix(q)).filter(|s| !s.is_empty());
        let s = match (inner('\''), inner('"')) {
            (Some("''"), _) => "'",
            (Some(s), _) => s,
            (_, Some(s)) => s.strip_prefix('\\').filter(|r| !r.is_empty()).unwrap_or(s),
            _ => v,
        };
        // 두 글자로 된 항목이 있어도 자리는 지켜야 한다
        out.push(s.chars().next()?);
    }
    (!out.is_empty()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dict_quotes() {
        let y = "PostProcess:\n  character_dict:\n  - 가\n  - ''''\n  - '\"'\n  - '#'\n  - A\n  - \\\n";
        assert_eq!(parse_dict(y).unwrap(), ['가', '\'', '"', '#', 'A', '\\']);
    }
}
