//! Windows.Media.Ocr. 모델을 앱에 넣지 않고 Windows에 설치된 OCR 언어를 쓴다.

use super::{fit, strips, unscale, OcrEngine, OcrError, OcrOptions};
use crate::types::{Rect, TextBox};
use image::RgbImage;
use windows::core::HSTRING;
use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine as WinEngine;
use windows::Storage::Streams::DataWriter;

pub struct WindowsOcr {
    engine: WinEngine,
    scale: f32,
    max_side: u32,
}

fn fail(e: windows::core::Error) -> OcrError {
    // 메시지에는 화면 글자가 들어가지 않는다
    OcrError::Engine(format!("{} (0x{:08X})", e.message(), e.code().0))
}

fn installed() -> Vec<String> {
    WinEngine::AvailableRecognizerLanguages()
        .map(|v| v.into_iter().filter_map(|l| l.LanguageTag().ok()).map(|t| t.to_string()).collect())
        .unwrap_or_default()
}

impl WindowsOcr {
    pub fn open(options: &OcrOptions) -> Result<Self, OcrError> {
        let tag = &options.languages[0];
        let missing = || OcrError::LanguageMissing { language: tag.clone(), available: installed() };
        let language = Language::CreateLanguage(&HSTRING::from(tag.as_str()))
            .map_err(|_| OcrError::Unsupported(format!("잘못된 언어 이름: {tag}")))?;
        let supported = WinEngine::IsLanguageSupported(&language)
            .map_err(|e| OcrError::Unsupported(format!("Windows.Media.Ocr 없음 (0x{:08X})", e.code().0)))?;
        if !supported {
            return Err(missing());
        }
        // 언어가 없으면 빈 값을 돌려주는데, windows 크레이트에서는 오류로 나온다
        let engine = WinEngine::TryCreateFromLanguage(&language).map_err(|_| missing())?;
        let max_side = WinEngine::MaxImageDimension().map_err(fail)?;
        Ok(Self { engine, scale: options.scale, max_side })
    }

    fn run(&self, img: &RgbImage) -> windows::core::Result<Vec<TextBox>> {
        let mut bgra = Vec::with_capacity(img.width() as usize * img.height() as usize * 4);
        for p in img.pixels() {
            bgra.extend_from_slice(&[p[2], p[1], p[0], 255]);
        }
        let writer = DataWriter::new()?;
        writer.WriteBytes(&bgra)?;
        let buffer = writer.DetachBuffer()?;
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
            &buffer,
            BitmapPixelFormat::Bgra8,
            img.width() as i32,
            img.height() as i32,
        )?;
        let result = self.engine.RecognizeAsync(&bitmap)?.join()?;
        let mut out = Vec::new();
        for line in result.Lines()? {
            let from = out.len();
            for word in line.Words()? {
                let r = word.BoundingRect()?;
                out.push(TextBox::new(word.Text()?.to_string(), Rect::new(r.X, r.Y, r.Width, r.Height)));
            }
            // "-"나 "." 같은 낱말은 상자가 납작하므로 높이는 줄에 맞춘다(줄 묶기가 어긋나지 않게)
            let words: &mut [TextBox] = &mut out[from..];
            if let Some(all) = words.iter().map(|b| b.rect).reduce(|a, b| a.union(&b)) {
                for b in words {
                    b.rect.y = all.y;
                    b.rect.h = all.h;
                }
            }
        }
        Ok(out)
    }
}

impl OcrEngine for WindowsOcr {
    fn name(&self) -> &'static str {
        "windows-media-ocr"
    }

    fn recognize(&self, image: &RgbImage) -> Result<Vec<TextBox>, OcrError> {
        // 긴 그림을 통째로 넘기면 엔진 한도에 맞춰 다시 줄어드므로 세로로 나눠 읽는다
        let (w, h) = image.dimensions();
        let max_h = (self.max_side as f32 / self.scale.max(1.0)) as u32;
        let mut out = Vec::new();
        for (start, end, from, to) in strips(h, max_h, 80) {
            let part = image::imageops::crop_imm(image, 0, start, w, end - start).to_image();
            let (img, k) = fit(&part, self.scale, self.max_side)?;
            let mut boxes = self.run(&img).map_err(fail)?;
            unscale(&mut boxes, k);
            for mut b in boxes {
                b.rect.y += start as f32;
                b.chars.iter_mut().for_each(|c| c.y += start as f32);
                let mid = b.rect.y + b.rect.h / 2.0;
                if mid >= from as f32 && mid < to as f32 {
                    out.push(b);
                }
            }
        }
        Ok(out)
    }
}
