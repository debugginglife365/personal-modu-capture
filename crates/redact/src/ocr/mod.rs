//! 교체 가능한 OCR. 앱은 [`open`]으로 연 [`OcrEngine`]만 쓰고 OS를 가리지 않는다.
//!
//! | OS | 엔진 |
//! |---|---|
//! | Windows | Windows.Media.Ocr (시스템) |
//! | macOS | Vision (시스템) |
//! | Linux | PaddleOCR 한국어 모델 + ONNX Runtime (후보, 파일을 따로 받아야 함) |

use crate::types::{Rect, TextBox};
use image::RgbImage;
use std::borrow::Cow;
use std::fmt;
use std::path::PathBuf;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "linux")]
mod paddle;
#[cfg(windows)]
mod windows;

/// 그림에서 글자와 위치를 읽는 엔진
pub trait OcrEngine: Send + Sync {
    /// 엔진 이름(설정·기록용)
    fn name(&self) -> &'static str;

    /// 그림의 글자를 읽는다. 좌표는 넘긴 그림의 픽셀이다.
    ///
    /// 수백 ms가 걸리므로 화면을 그리는 스레드에서 부르지 않는다.
    fn recognize(&self, image: &RgbImage) -> Result<Vec<TextBox>, OcrError>;
}

#[derive(Clone, Debug)]
pub struct OcrOptions {
    /// 읽을 언어(BCP-47). 앞에 있는 것이 주 언어다.
    ///
    /// Windows는 첫 언어의 인식기 하나만 쓴다(한국어 인식기는 영문도 읽는다).
    pub languages: Vec<String>,
    /// 읽기 전에 그림을 키우는 배율. 엔진이 받을 수 있는 크기까지만 적용한다.
    pub scale: f32,
    /// Linux 전용: 모델과 런타임이 있는 곳. Windows와 macOS에서는 보지 않는다.
    pub paddle: Option<PaddleFiles>,
}

impl Default for OcrOptions {
    fn default() -> Self {
        // Windows OCR은 화면의 작은 글자를 그대로 주면 잘 놓친다. 3배에서 누락률이 절반이 됐다(RESULTS.md)
        let scale = if cfg!(windows) { 3.0 } else { 1.0 };
        Self { languages: vec!["ko-KR".into(), "en-US".into()], scale, paddle: None }
    }
}

/// Linux 후보 엔진이 쓰는 파일. `scripts/fetch-linux-ocr.sh`가 받는다.
#[derive(Clone, Debug)]
pub struct PaddleFiles {
    /// `libonnxruntime.so`
    pub runtime: PathBuf,
    /// 글자 위치 모델 `inference.onnx`
    pub det_model: PathBuf,
    /// 글자 읽기 모델 `inference.onnx`
    pub rec_model: PathBuf,
    /// 글자 읽기 모델의 `inference.yml`(글자 목록)
    pub rec_config: PathBuf,
}

/// OCR 오류. 앱은 종류를 보고 안내를 고른다.
#[derive(Debug)]
#[non_exhaustive]
pub enum OcrError {
    /// 이 언어를 읽는 기능(Windows의 OCR 언어 팩 등)이 설치되지 않았다.
    LanguageMissing {
        language: String,
        /// 지금 읽을 수 있는 언어
        available: Vec<String>,
    },
    /// 이 OS나 OS 버전에는 쓸 수 있는 OCR이 없다.
    Unsupported(String),
    /// 엔진에 필요한 파일이 없다(Linux).
    FileMissing(PathBuf),
    /// 그림이 비었거나 다룰 수 없는 크기다.
    BadImage(String),
    /// 엔진이 돌다가 실패했다.
    Engine(String),
}

impl OcrError {
    /// 사용자가 언어 팩을 설치하면 풀리는 오류인가
    pub fn is_language_missing(&self) -> bool {
        matches!(self, OcrError::LanguageMissing { .. })
    }

    /// 언어 팩을 설치하는 Windows 명령(관리자 PowerShell). 다른 오류나 OS에서는 `None`.
    pub fn install_command(&self) -> Option<String> {
        match self {
            OcrError::LanguageMissing { language, .. } if cfg!(windows) => Some(windows_install_command(language)),
            _ => None,
        }
    }
}

fn windows_install_command(language: &str) -> String {
    // 기능 이름에는 지역까지 들어간다(ko-KR)
    let full = if language.eq_ignore_ascii_case("ko") { "ko-KR" } else { language };
    format!("Add-WindowsCapability -Online -Name \"Language.OCR~~~{full}~0.0.1.0\"")
}

impl fmt::Display for OcrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OcrError::LanguageMissing { language, available } => {
                write!(f, "OCR 언어가 설치되지 않음: {language} (있는 언어: {})", available.join(", "))
            }
            OcrError::Unsupported(s) => write!(f, "이 시스템에서 OCR을 쓸 수 없음: {s}"),
            OcrError::FileMissing(p) => write!(f, "OCR 파일이 없음: {}", p.display()),
            OcrError::BadImage(s) => write!(f, "그림을 읽을 수 없음: {s}"),
            OcrError::Engine(s) => write!(f, "OCR 실패: {s}"),
        }
    }
}

impl std::error::Error for OcrError {}

/// 이 OS의 OCR 엔진을 연다. 한 번 열어 두고 계속 쓴다.
pub fn open(options: &OcrOptions) -> Result<Box<dyn OcrEngine>, OcrError> {
    if options.languages.is_empty() {
        return Err(OcrError::Unsupported("언어를 하나 이상 지정해야 함".into()));
    }
    #[cfg(windows)]
    return Ok(Box::new(windows::WindowsOcr::open(options)?));
    #[cfg(target_os = "macos")]
    return Ok(Box::new(macos::VisionOcr::open(options)?));
    #[cfg(target_os = "linux")]
    return Ok(Box::new(paddle::PaddleOcr::open(options)?));
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    Err(OcrError::Unsupported(std::env::consts::OS.into()))
}

/// 세로로 긴 그림을 나눠 읽을 구간: (시작, 끝, 이 구간이 맡는 시작, 맡는 끝).
/// 경계의 글자가 잘리지 않게 `overlap`만큼 겹치고, 상자는 가운데가 맡는 범위에 있는 것만 쓴다.
#[cfg_attr(not(windows), allow(dead_code))]
fn strips(height: u32, max: u32, overlap: u32) -> Vec<(u32, u32, u32, u32)> {
    if height <= max {
        return vec![(0, height, 0, height)];
    }
    let max = max.max(overlap * 2 + 1);
    let mut out = Vec::new();
    let mut start = 0;
    loop {
        let end = (start + max).min(height);
        let from = if start == 0 { 0 } else { start + overlap / 2 };
        let to = if end == height { height } else { end - overlap / 2 };
        out.push((start, end, from, to));
        if end == height {
            return out;
        }
        start = end - overlap;
    }
}

/// 배율을 적용한 그림과 실제 배율. 긴 변이 `max_side`를 넘지 않게 한다.
fn fit(image: &RgbImage, scale: f32, max_side: u32) -> Result<(Cow<'_, RgbImage>, f32), OcrError> {
    let (w, h) = image.dimensions();
    if w == 0 || h == 0 {
        return Err(OcrError::BadImage("빈 그림".into()));
    }
    let scale = if scale.is_finite() { scale.clamp(0.25, 4.0) } else { 1.0 };
    let k = scale.min(max_side as f32 / w.max(h) as f32);
    if (k - 1.0).abs() < 0.01 {
        return Ok((Cow::Borrowed(image), 1.0));
    }
    let size = |v: u32| ((v as f32 * k) as u32).clamp(1, max_side);
    let out = image::imageops::resize(image, size(w), size(h), image::imageops::FilterType::CatmullRom);
    Ok((Cow::Owned(out), k))
}

/// 읽은 그림의 좌표를 원래 그림 좌표로 되돌린다.
fn unscale(boxes: &mut [TextBox], k: f32) {
    if k == 1.0 {
        return;
    }
    let f = |r: &mut Rect| *r = Rect::new(r.x / k, r.y / k, r.w / k, r.h / k);
    for b in boxes {
        f(&mut b.rect);
        b.chars.iter_mut().for_each(f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_error_is_distinct() {
        let e = OcrError::LanguageMissing { language: "ko".into(), available: vec!["en-US".into()] };
        assert!(e.is_language_missing());
        assert!(!OcrError::Engine("x".into()).is_language_missing());
        assert_eq!(e.install_command().is_some(), cfg!(windows));
        assert!(windows_install_command("ko").contains("Language.OCR~~~ko-KR~0.0.1.0"));
    }

    #[test]
    fn strips_cover_every_line_once() {
        assert_eq!(strips(500, 1000, 80), vec![(0, 500, 0, 500)]);
        let s = strips(3461, 866, 80);
        assert!(s.iter().all(|&(a, b, ..)| b - a <= 866));
        assert_eq!((s[0].2, s.last().unwrap().3), (0, 3461));
        assert!(s.windows(2).all(|w| w[0].3 == w[1].2), "맡는 범위는 빈틈없이 이어진다: {s:?}");
    }

    #[test]
    fn fit_respects_limit_and_round_trips() {
        let img = RgbImage::new(1000, 500);
        let (out, k) = fit(&img, 3.0, 2000).unwrap();
        assert_eq!(out.dimensions(), (2000, 1000));
        let mut b = [TextBox::new("가", Rect::new(200.0, 100.0, 40.0, 20.0))];
        unscale(&mut b, k);
        assert_eq!(b[0].rect, Rect::new(100.0, 50.0, 20.0, 10.0));
        assert!(matches!(fit(&RgbImage::new(0, 5), 1.0, 100), Err(OcrError::BadImage(_))));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn missing_file_is_distinct() {
        let p = PathBuf::from("/nonexistent/x");
        let files = PaddleFiles { runtime: p.clone(), det_model: p.clone(), rec_model: p.clone(), rec_config: p };
        let r = open(&OcrOptions { paddle: Some(files), ..Default::default() });
        assert!(matches!(r.err(), Some(OcrError::FileMissing(_))));
    }
}
