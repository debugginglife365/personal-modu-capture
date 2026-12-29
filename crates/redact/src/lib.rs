//! 모두의 캡쳐 엔진: 기기 안에서만 도는 개인정보 인식, 한·영 OCR, QR·바코드 읽기.
//!
//! 사용법은 README.md, 측정 숫자는 RESULTS.md를 본다.
#![deny(unsafe_code)]

mod detect;
mod types;

#[cfg(feature = "code")]
pub mod code;
#[cfg(feature = "ocr")]
pub mod ocr;

pub use detect::detect;
pub use types::{Confidence, Finding, Kind, Rect, Source, TextBox};
