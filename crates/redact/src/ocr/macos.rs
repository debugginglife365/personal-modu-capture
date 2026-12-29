//! macOS Vision. 한국어는 macOS 13부터 읽는다.
#![allow(unsafe_code)] // Objective-C 호출에만 쓴다

use super::{fit, unscale, OcrEngine, OcrError, OcrOptions};
use crate::types::{Rect, TextBox};
use image::RgbImage;
use objc2::rc::{autoreleasepool, Retained};
use objc2::{msg_send, AnyThread};
use objc2_foundation::{NSArray, NSData, NSDictionary, NSError, NSRange, NSString};
use objc2_vision::{
    VNImageRequestHandler, VNRecognizeTextRequest, VNRecognizedText, VNRectangleObservation, VNRequest,
    VNRequestTextRecognitionLevel,
};
use std::io::Cursor;

pub struct VisionOcr {
    languages: Vec<String>,
    scale: f32,
}

fn request(languages: &[String]) -> Retained<VNRecognizeTextRequest> {
    let req = VNRecognizeTextRequest::new();
    req.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
    // 번호나 열쇠를 낱말로 고쳐 쓰지 않게 한다
    req.setUsesLanguageCorrection(false);
    let list: Vec<_> = languages.iter().map(|l| NSString::from_str(l)).collect();
    req.setRecognitionLanguages(&NSArray::from_retained_slice(&list));
    req
}

fn fail(e: Retained<NSError>) -> OcrError {
    OcrError::Engine(format!("{} ({})", e.domain(), e.code()))
}

impl VisionOcr {
    pub fn open(options: &OcrOptions) -> Result<Self, OcrError> {
        autoreleasepool(|_| {
            let req = VNRecognizeTextRequest::new();
            req.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
            // SAFETY: 인자가 없는 조회이고 결과는 문자열 배열이다
            let found = unsafe { req.supportedRecognitionLanguagesAndReturnError() }.map_err(fail)?;
            let available: Vec<String> = found.iter().map(|s| s.to_string()).collect();
            let base = |s: &str| s.split('-').next().unwrap_or(s).to_ascii_lowercase();
            let mut languages = Vec::new();
            for want in &options.languages {
                match available.iter().find(|a| *a == want).or_else(|| available.iter().find(|a| base(a) == base(want))) {
                    Some(a) => languages.push(a.clone()),
                    None => return Err(OcrError::LanguageMissing { language: want.clone(), available }),
                }
            }
            Ok(Self { languages, scale: options.scale })
        })
    }
}

/// Vision 좌표(0~1, 왼쪽 아래 원점)를 픽셀로
fn to_px(r: &VNRectangleObservation, w: f32, h: f32) -> Rect {
    // SAFETY: 값을 돌려주는 속성이다
    let b = unsafe { r.boundingBox() };
    let (x, y) = (b.origin.x as f32, b.origin.y as f32);
    let (bw, bh) = (b.size.width as f32, b.size.height as f32);
    Rect::new(x * w, (1.0 - y - bh) * h, bw * w, bh * h)
}

/// 낱말마다의 위치로 글자 상자를 만든다. 얻지 못하면 비워 둔다(폭으로 어림).
fn char_rects(text: &VNRecognizedText, s: &str, line: Rect, w: f32, h: f32) -> Vec<Rect> {
    let chars: Vec<char> = s.chars().collect();
    let mut out: Vec<Rect> = Vec::with_capacity(chars.len());
    let (mut i, mut utf16) = (0, 0);
    while i < chars.len() {
        if chars[i] == ' ' {
            let x = out.last().map_or(line.x, |r| r.right());
            out.push(Rect::new(x, line.y, 0.0, line.h));
            i += 1;
            utf16 += 1;
            continue;
        }
        let from = i;
        while i < chars.len() && chars[i] != ' ' {
            i += 1;
        }
        let word: String = chars[from..i].iter().collect();
        let range = NSRange::new(utf16, word.encode_utf16().count());
        utf16 += range.length;
        // SAFETY: 범위는 이 문자열의 UTF-16 길이 안이고, 실패하면 nil을 돌려준다
        let found: Result<Retained<VNRectangleObservation>, Retained<NSError>> =
            unsafe { msg_send![text, boundingBoxForRange: range, error: _] };
        let Ok(found) = found else { return Vec::new() };
        let r = to_px(&found, w, h);
        out.extend(TextBox::new(word, Rect::new(r.x, line.y, r.w, line.h)).char_rects());
    }
    out
}

impl OcrEngine for VisionOcr {
    fn name(&self) -> &'static str {
        "apple-vision"
    }

    fn recognize(&self, image: &RgbImage) -> Result<Vec<TextBox>, OcrError> {
        let (img, k) = fit(image, self.scale, 8000)?;
        let (w, h) = (img.width() as f32, img.height() as f32);
        let mut bmp = Cursor::new(Vec::new());
        img.write_to(&mut bmp, image::ImageFormat::Bmp).map_err(|e| OcrError::BadImage(e.to_string()))?;
        let mut boxes = autoreleasepool(|_| {
            let data = NSData::with_bytes(bmp.get_ref());
            let handler = VNImageRequestHandler::initWithData_options(
                VNImageRequestHandler::alloc(),
                &data,
                &NSDictionary::new(),
            );
            let req = request(&self.languages);
            let base: Retained<VNRequest> = Retained::into_super(Retained::into_super(req.clone()));
            handler.performRequests_error(&NSArray::from_retained_slice(&[base])).map_err(fail)?;
            let mut out = Vec::new();
            for o in req.results().iter().flat_map(|r| r.iter()) {
                let Some(top) = o.topCandidates(1).firstObject() else { continue };
                let rect = to_px(&o, w, h);
                let text = top.string().to_string();
                let chars = char_rects(&top, &text, rect, w, h);
                out.push(TextBox { text, rect, chars, score: top.confidence() });
            }
            Ok(out)
        })?;
        unscale(&mut boxes, k);
        Ok(boxes)
    }
}
