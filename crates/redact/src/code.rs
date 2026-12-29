//! QR·바코드 읽기(rxing, 순수 Rust, 모든 OS 공통)

use crate::types::Rect;
use image::RgbImage;
use rxing::BarcodeFormat;

/// 찾은 코드 하나. `text`는 믿을 수 없는 입력이므로 주소를 자동으로 열지 않는다.
#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub text: String,
    /// `QR_CODE`, `EAN_13` 같은 형식 이름
    pub format: String,
    /// 어림한 위치. 막대 코드는 높이가 실제보다 작다.
    pub rect: Rect,
}

/// 그림 안의 QR·바코드를 모두 읽는다. 없으면 빈 목록이다.
pub fn read_codes(image: &RgbImage) -> Vec<Code> {
    let (w, h) = image.dimensions();
    if w == 0 || h == 0 {
        return Vec::new();
    }
    let luma: Vec<u8> = image
        .pixels()
        .map(|p| ((p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000) as u8)
        .collect();
    let mut out = decode(luma.clone(), w, h);
    if out.is_empty() {
        // 어두운 테마처럼 흑백이 뒤집힌 코드
        out = decode(luma.into_iter().map(|v| 255 - v).collect(), w, h);
    }
    out
}

fn decode(luma: Vec<u8>, w: u32, h: u32) -> Vec<Code> {
    // 코드가 없으면 오류로 돌아온다
    let found = rxing::helpers::detect_multiple_in_luma(luma, w, h).unwrap_or_default();
    let mut out: Vec<Code> = Vec::new();
    for r in found {
        let p = r.getPoints();
        let fold = |f: fn(f32, f32) -> f32, init: f32, y: bool| p.iter().fold(init, |m, q| f(m, if y { q.y } else { q.x }));
        let (x0, y0) = (fold(f32::min, f32::MAX, false), fold(f32::min, f32::MAX, true));
        let (x1, y1) = (fold(f32::max, 0.0, false), fold(f32::max, 0.0, true));
        let mut rect = if p.is_empty() { Rect::default() } else { Rect::new(x0, y0, x1 - x0, y1 - y0) };
        if matches!(r.getBarcodeFormat(), BarcodeFormat::QR_CODE | BarcodeFormat::MICRO_QR_CODE) {
            // 점은 모서리 무늬의 가운데이므로 바깥까지 넓힌다
            let m = 0.25 * rect.w.max(rect.h);
            rect = Rect::new((rect.x - m).max(0.0), (rect.y - m).max(0.0), rect.w + 2.0 * m, rect.h + 2.0 * m);
        }
        let code = Code { text: r.getText().to_string(), format: format!("{:?}", r.getBarcodeFormat()), rect };
        if !out.iter().any(|c| c.text == code.text && c.format == code.format && c.rect.overlap_x(&rect) > 0.0 && c.rect.overlap_y(&rect) >= 0.0) {
            out.push(code);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rxing::{MultiFormatWriter, Writer};

    fn draw(img: &mut RgbImage, text: &str, f: &BarcodeFormat, x: u32, y: u32, w: i32, h: i32, invert: bool) {
        let m = MultiFormatWriter.encode(text, f, w, h).unwrap();
        for by in 0..m.getHeight() {
            for bx in 0..m.getWidth() {
                let v = if m.get(bx, by) != invert { 0 } else { 255 };
                img.put_pixel(x + bx, y + by, image::Rgb([v; 3]));
            }
        }
    }

    #[test]
    fn reads_several_codes() {
        let mut img = RgbImage::from_pixel(900, 400, image::Rgb([255; 3]));
        draw(&mut img, "https://example.com/가나다", &BarcodeFormat::QR_CODE, 40, 60, 220, 220, false);
        draw(&mut img, "8801234567893", &BarcodeFormat::EAN_13, 480, 80, 320, 140, false);
        let codes = read_codes(&img);
        let qr = codes.iter().find(|c| c.format == "QR_CODE").expect("QR");
        assert_eq!(qr.text, "https://example.com/가나다");
        assert!(qr.rect.contains((150.0, 170.0)));
        assert!(codes.iter().any(|c| c.text == "8801234567893"));
    }

    #[test]
    fn reads_inverted_and_empty() {
        let mut img = RgbImage::from_pixel(300, 300, image::Rgb([0; 3]));
        draw(&mut img, "dark", &BarcodeFormat::QR_CODE, 40, 40, 220, 220, true);
        assert_eq!(read_codes(&img)[0].text, "dark");
        assert!(read_codes(&RgbImage::from_pixel(200, 100, image::Rgb([255; 3]))).is_empty());
    }
}
