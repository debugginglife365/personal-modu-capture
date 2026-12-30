//! 스크롤 캡처: 같은 영역을 스크롤하며 찍은 그림들을 세로로 잇는다.
//! 위·아래에 고정된 머리말·꼬리말은 한 번만 넣는다.

use image::RgbaImage;

/// 한 줄을 가로로 나눈 구간 수
const STRIPES: usize = 32;
type Row = [u64; STRIPES];

/// 한 줄의 구간별 지문. 오른쪽 끝은 스크롤 막대가 움직이므로 뺀다.
fn rows(img: &RgbaImage) -> Vec<Row> {
    let w = img.width() as usize;
    let used = w.saturating_sub((w / 20).clamp(0, 24)) * 4;
    let chunk = (used.div_ceil(STRIPES * 4) * 4).max(4);
    img.as_raw()
        .chunks_exact(w * 4)
        .map(|row| {
            let mut out = [0; STRIPES];
            for (slot, part) in out.iter_mut().zip(row[..used].chunks(chunk)) {
                *slot = part.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ u64::from(b >> 2)).wrapping_mul(0x100_0000_01b3));
            }
            out
        })
        .collect()
}

/// 앞 그림에서 뒤 그림으로 넘어갈 때 내용이 올라간 줄 수. 움직이지 않았거나 알 수 없으면 None.
/// 두 그림에서 똑같은 세로 구간(고정된 옆 메뉴)은 비교에서 빼고,
/// 나머지 구간의 70%가 맞으면 같은 줄로 본다(움직이는 광고, 떠 있는 버튼).
fn shift(a: &[Row], b: &[Row], top: usize, bottom: usize) -> Option<usize> {
    let (a, b) = (&a[top..a.len() - bottom], &b[top..b.len() - bottom]);
    let n = a.len();
    if n < 16 {
        return None;
    }
    let active: Vec<usize> = (0..STRIPES).filter(|&k| a.iter().zip(b).any(|(x, y)| x[k] != y[k])).collect();
    if active.is_empty() {
        return None;
    }
    let need = (active.len() * 7).div_ceil(10);
    let score = |d: usize| {
        let same = a[d..].iter().zip(&b[..n - d]).filter(|(x, y)| active.iter().filter(|&&k| x[k] == y[k]).count() >= need).count();
        same * 1000 / (n - d)
    };
    // 겹치는 부분이 높이의 1/8은 되어야 믿는다
    let min_overlap = (n / 8).max(8);
    let still = score(0);
    (1..=n - min_overlap)
        .map(|d| (score(d), n - d, d))
        .filter(|&(sc, ..)| sc >= 900 && sc > still)
        // 가장 잘 맞는 것, 같으면 겹침이 긴 것
        .max_by_key(|&(sc, overlap, _)| (sc, overlap))
        .map(|(_, _, d)| d)
}

pub struct Stitcher {
    width: u32,
    data: Vec<u8>,
    last: RgbaImage,
    last_rows: Vec<Row>,
    /// 고정된 꼬리말 높이. 처음 움직였을 때 정한다.
    fixed: Option<(usize, usize)>,
}

impl Stitcher {
    pub fn new(first: RgbaImage) -> Self {
        Self { width: first.width(), data: first.as_raw().clone(), last_rows: rows(&first), last: first, fixed: None }
    }

    /// 다음 그림을 붙인다. 새 내용이 없으면 false(끝에 닿았거나 맞출 수 없음).
    pub fn push(&mut self, next: RgbaImage) -> bool {
        if next.dimensions() != self.last.dimensions() {
            return false;
        }
        let new_rows = rows(&next);
        let h = new_rows.len();
        let (top, bottom) = self.fixed.unwrap_or_else(|| {
            let same = |i: usize| self.last_rows[i] == new_rows[i];
            let top = (0..h).take_while(|&i| same(i)).count().min(h / 3);
            let bottom = (0..h).rev().take_while(|&i| same(i)).count().min(h / 3);
            (top, bottom)
        });
        let Some(d) = shift(&self.last_rows, &new_rows, top, bottom) else { return false };
        let stride = self.width as usize * 4;
        // 이전에 넣어 둔 꼬리말을 떼고, 새로 나타난 줄과 꼬리말을 붙인다
        self.data.truncate(self.data.len() - bottom * stride);
        self.data.extend_from_slice(&next.as_raw()[(h - bottom - d) * stride..]);
        self.fixed = Some((top, bottom));
        self.last = next;
        self.last_rows = new_rows;
        true
    }

    pub fn height(&self) -> u32 {
        (self.data.len() / (self.width as usize * 4)) as u32
    }

    pub fn finish(self) -> RgbaImage {
        let h = self.height();
        RgbaImage::from_raw(self.width, h, self.data).expect("줄 단위로만 붙였다")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    /// 긴 문서의 y번째 줄부터 보이는 화면. 위 20줄과 아래 10줄은 고정.
    fn view(y: u32, header: u32, footer: u32) -> RgbaImage {
        RgbaImage::from_fn(200, 300, |x, row| {
            let v = if row < header {
                (x % 7 + row) as u8
            } else if row >= 300 - footer {
                (x % 5 + row) as u8 ^ 0x55
            } else {
                let line = y + row - header;
                ((line * 37 + x * (line % 11 + 1)) % 251) as u8
            };
            Rgba([v, v.wrapping_mul(3), v.wrapping_add(90), 255])
        })
    }

    #[test]
    fn stitches_with_fixed_header_and_footer() {
        let (h, f) = (20, 10);
        let mut s = Stitcher::new(view(0, h, f));
        for y in [90, 180, 260] {
            assert!(s.push(view(y, h, f)), "y={y}");
        }
        assert!(!s.push(view(260, h, f)), "끝에서는 새 내용이 없다");
        let out = s.finish();
        assert_eq!(out.height(), 300 + 260);
        let want = view(260, h, f);
        // 마지막 화면이 결과의 아래쪽과 같아야 한다
        for row in h..300 {
            assert_eq!(out.get_pixel(50, 260 + row), want.get_pixel(50, row), "row={row}");
        }
        for line in 0..400 {
            let v = ((line * 37 + 50 * (line % 11 + 1)) % 251) as u8;
            assert_eq!(out.get_pixel(50, h + line)[0], v, "line={line}");
        }
    }

    /// 왼쪽에 고정 메뉴, 오른쪽 아래에 움직이는 광고가 있는 화면
    fn busy(y: u32, tick: u32) -> RgbaImage {
        let mut img = view(y, 0, 0);
        for row in 0..300 {
            for x in 0..50 {
                img.put_pixel(x, row, Rgba([(row % 90) as u8, x as u8, 7, 255]));
            }
            if (200..260).contains(&row) {
                for x in 150..170 {
                    img.put_pixel(x, row, Rgba([(tick * 40) as u8, row as u8, x as u8, 255]));
                }
            }
        }
        img
    }

    #[test]
    fn fixed_sidebar_and_animation_do_not_stop_stitching() {
        let mut s = Stitcher::new(busy(0, 0));
        for (i, y) in [90, 180, 260].into_iter().enumerate() {
            assert!(s.push(busy(y, i as u32 + 1)), "y={y}");
        }
        assert!(!s.push(busy(260, 5)), "광고만 바뀌면 끝으로 본다");
        assert_eq!(s.height(), 300 + 260);
    }

    #[test]
    fn unrelated_image_is_not_appended() {
        let mut s = Stitcher::new(view(0, 0, 0));
        assert!(!s.push(view(5000, 0, 0)));
        assert_eq!(s.height(), 300);
    }
}
