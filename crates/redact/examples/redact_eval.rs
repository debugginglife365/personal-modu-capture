//! 가짜 개인정보 시험 그림으로 OCR 인식률, 가림 누락률, 오탐을 재는 실행 파일.
//!
//! 모든 값은 씨앗(seed) 숫자로 지어낸다. 실제 개인정보는 쓰지 않는다. 사용법은 README.md.

use ab_glyph::{point, Font, FontVec, PxScale, ScaleFont};
use image::{Rgb, RgbImage};
use modu_redact::ocr::{self, OcrError, OcrOptions, PaddleFiles};
use modu_redact::{detect, Confidence, Finding, Kind, Rect, TextBox};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Instant;

const USAGE: &str = "\
redact_eval [옵션]
  --mode image|text   image=그림을 그려 OCR부터(기본), text=OCR이 완벽하다고 보고 인식 규칙만
  --scenes N          시험 장면 수 (기본 image 60, text 1500)
  --seed N            씨앗 숫자 (기본 1000)
  --scale F           OCR 전에 키우는 배율 (기본 1.0)
  --lang TAG          주 언어 (기본 ko-KR)
  --font PATH         글꼴 추가(여러 번 가능). 하나라도 주면 기본 글꼴은 쓰지 않는다
  --paddle DIR        Linux 후보 OCR 파일 폴더 (기본 ~/.cache/modu-capture-ocr)
  --dump DIR          시험 그림과 가린 그림을 PNG로 저장
  --show              놓친 것과 잘못 가린 것을 출력(가짜 값)
  --out FILE          결과 표를 파일로도 저장
  --check             OCR을 열 수 있는지만 확인
종료 코드: 0 정상, 2 잘못된 옵션, 3 OCR 언어 없음, 4 그 밖의 OCR 오류";

// ------------------------------------------------------------ 무작위

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a, T: ?Sized>(&mut self, v: &[&'a T]) -> &'a T {
        v[self.below(v.len())]
    }
    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
    fn num(&mut self, n: usize) -> String {
        (0..n).map(|_| char::from(b'0' + self.below(10) as u8)).collect()
    }
    fn from(&mut self, set: &str, n: usize) -> String {
        let set: Vec<char> = set.chars().collect();
        (0..n).map(|_| set[self.below(set.len())]).collect()
    }
    /// '#'을 숫자로 바꾼다
    fn fill(&mut self, form: &str) -> String {
        form.chars().map(|c| if c == '#' { char::from(b'0' + self.below(10) as u8) } else { c }).collect()
    }
}

const ALNUM: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const HEX: &str = "0123456789abcdef";

fn value(r: &mut Rng, kind: Kind) -> String {
    match kind {
        Kind::ResidentId => {
            let date = format!("{}{:02}{:02}", r.num(2), 1 + r.below(12), 1 + r.below(28));
            let sep = r.pick(&["-", "-", "-", "-", " - ", " "]);
            let back = if r.chance(12) { format!("{}******", 1 + r.below(4)) } else { format!("{}{}", 1 + r.below(8), r.num(6)) };
            format!("{date}{sep}{back}")
        }
        Kind::Phone => {
            let form = r.pick(&[
                "010-####-####", "010-####-####", "010-####-####", "010 #### ####", "010.####.####", "010########",
                "+82 10-####-####", "+82-10-####-####", "02-###-####", "(02) ####-####", "031-###-####", "051-###-####",
                "070-####-####", "0507-####-####", "+1 415-555-01##",
            ]);
            r.fill(form)
        }
        Kind::Account => {
            let form = r.pick(&[
                "110-###-######", "1002-###-######", "######-##-######", "###-######-##-###", "###-######-#####",
                "3333-##-#######", "301-####-####-##", "100-###-######", "1000-####-####", "110#########",
            ]);
            r.fill(form)
        }
        Kind::Card => {
            let mut d: Vec<u32> = format!("{}{}", r.pick(&["4", "5", "9", "35", "62"]), r.num(15))
                .chars().take(15).map(|c| c.to_digit(10).unwrap()).collect();
            let sum: u32 = d.iter().rev().enumerate().map(|(i, &x)| if i % 2 == 0 { x * 2 / 10 + x * 2 % 10 } else { x }).sum();
            d.push((10 - sum % 10) % 10);
            let s: String = d.iter().map(|x| char::from(b'0' + *x as u8)).collect();
            let sep = r.pick(&["-", "-", " ", " ", ""]);
            [&s[..4], &s[4..8], &s[8..12], &s[12..]].join(sep)
        }
        Kind::Email => {
            let name = r.pick(&["hong", "gildong.kim", "minsu_lee", "sales", "j.park", "cs-team", "Yuna.Choi", "dev01"]);
            let host = r.pick(&["example.com", "example.co.kr", "mail.example.org", "test-shop.kr", "example.net", "naver.com", "gmail.com"]);
            format!("{name}{}@{host}", r.num(2))
        }
        Kind::ApiKey => match r.below(8) {
            0 => format!("sk-proj-{}", r.from(ALNUM, 40)),
            1 => format!("sk-ant-api03-{}", r.from(ALNUM, 48)),
            2 => format!("ghp_{}", r.from(ALNUM, 36)),
            3 => format!("AKIA{}", r.from("ABCDEFGHIJKLMNOPQRSTUVWXYZ234567", 16)),
            4 => format!("AIza{}", r.from(ALNUM, 35)),
            5 => format!("xoxb-{}-{}", r.num(12), r.from(ALNUM, 24)),
            6 => format!("eyJ{}.{}.{}", r.from(ALNUM, 17), r.from(ALNUM, 30), r.from(ALNUM, 27)),
            _ => r.from(HEX, 32),
        },
    }
}

/// 개인정보가 아닌데 비슷해 보이는 값: (이름표, 값)
fn decoy(r: &mut Rng) -> (&'static str, String) {
    let ymd = format!("20{}{:02}{:02}", 10 + r.below(17), 1 + r.below(12), 1 + r.below(28));
    match r.below(18) {
        0 => ("주문번호", format!("{ymd}-{}", r.num(7))),
        1 => ("운송장", r.fill("####-####-####")),
        2 => ("사업자등록번호", r.fill("1##-##-#####")),
        3 => ("법인등록번호", r.fill("110111-0######")),
        4 => ("합계", format!("{},{},{}원", 1 + r.below(99), r.num(3), r.num(3))),
        5 => ("일시", format!("{}-{}-{} {:02}:{:02}:{:02}", &ymd[..4], &ymd[4..6], &ymd[6..], r.below(24), r.below(60), r.below(60))),
        6 => ("서버", format!("192.168.{}.{}", r.below(256), r.below(256))),
        7 => ("버전", r.fill("v#.##.#-beta.#")),
        8 => ("ISBN", r.fill("978-89-####-###-#")),
        9 => ("ID", format!("{}-{}-4{}-a{}-{}", r.from(HEX, 8), r.from(HEX, 4), r.from(HEX, 3), r.from(HEX, 3), r.from(HEX, 12))),
        10 => ("commit", r.from(HEX, 40)),
        11 => ("모델", r.fill("SM-S9##N")),
        12 => ("좌표", r.fill("37.####, 126.####")),
        13 => ("접수번호", r.fill("2026-######")),
        14 => ("파일", r.fill("screenshot-####@2x.png")),
        15 => ("패키지", r.fill("react@18.#.#")),
        16 => ("시각", r.fill("17354#######0")),
        _ => ("링크", "https://example.com/docs/getting-started".into()),
    }
}

// ------------------------------------------------------------ 장면

/// 한 줄에 놓인 글. `spans`는 가려야 할 글자 범위와 값 번호.
struct Line {
    text: String,
    x: f32,
    y: f32,
    spans: Vec<(usize, usize, usize)>,
}

struct Scene {
    lines: Vec<Line>,
    truths: Vec<(Kind, String)>,
    decoys: usize,
    size: f32,
    dark: bool,
    font: usize,
    layout: &'static str,
    w: u32,
    h: u32,
}

fn label(r: &mut Rng, kind: Kind) -> &'static str {
    match kind {
        Kind::ResidentId => r.pick(&["주민번호", "주민등록번호", "주민등록번호(외국인등록번호)"]),
        Kind::Phone => r.pick(&["전화", "연락처", "휴대폰", "Tel"]),
        Kind::Account => r.pick(&["계좌", "계좌번호", "입금계좌", "국민은행", "신한은행", "카카오뱅크"]),
        Kind::Card => r.pick(&["카드", "카드번호", "결제카드"]),
        Kind::Email => r.pick(&["이메일", "메일", "E-mail"]),
        Kind::ApiKey => r.pick(&["API 키", "API_KEY", "access_token", "SECRET_KEY"]),
    }
}

fn width(f: &FontVec, size: f32, s: &str) -> f32 {
    let f = f.as_scaled(PxScale::from(size));
    s.chars().map(|c| f.h_advance(f.glyph_id(c))).sum()
}

fn scene(r: &mut Rng, fonts: &[FontVec]) -> Scene {
    let font = r.below(fonts.len());
    let f = &fonts[font];
    // ab_glyph의 크기는 줄 높이 기준이라 화면 글꼴 크기(px)보다 조금 크게 잡는다
    let px = [12.0, 13.0, 14.0, 16.0, 18.0, 20.0, 24.0][r.below(7)];
    let size = px * f.height_unscaled() / f.units_per_em().unwrap_or(1000.0);
    let step = (px * (1.45 + 0.1 * r.below(5) as f32)).round();
    let mut s = Scene {
        lines: vec![], truths: vec![], decoys: 0, size: px, dark: r.chance(40), font, layout: "", w: 0, h: 0,
    };
    let kind = |r: &mut Rng| Kind::ALL[r.below(6)];
    let (x0, mut y) = (16.0 + r.below(40) as f32, 14.0 + r.below(30) as f32);
    match r.below(4) {
        0 => {
            s.layout = "이름표: 값";
            for _ in 0..8 {
                let (l, v, k) = if r.chance(65) {
                    let k = kind(r);
                    (label(r, k), value(r, k), Some(k))
                } else {
                    s.decoys += 1;
                    let (l, v) = decoy(r);
                    (l, v, None)
                };
                let sep = r.pick(&[": ", " : ", "  "]);
                let mut line = Line { text: format!("{l}{sep}{v}"), x: x0, y, spans: vec![] };
                if let Some(k) = k {
                    let a = (l.chars().count(), sep.chars().count());
                    line.spans.push((a.0 + a.1, a.0 + a.1 + v.chars().count(), s.truths.len()));
                    s.truths.push((k, v));
                }
                s.lines.push(line);
                y += step;
            }
        }
        1 => {
            s.layout = "표";
            let kinds = [Kind::Phone, Kind::ResidentId, Kind::Account, Kind::Email];
            let skip = r.below(4);
            let mut x = x0;
            let mut cols: Vec<(&str, Option<Kind>)> = vec![("이름", None)];
            cols.extend(kinds.iter().enumerate().filter(|(i, _)| *i != skip).map(|(_, &k)| (label(r, k), Some(k))));
            cols.push(("주문번호", None));
            for (head, k) in cols {
                let mut cells = vec![(head.to_string(), None)];
                for _ in 0..5 {
                    cells.push(match k {
                        Some(k) => (value(r, k), Some(k)),
                        None if head == "이름" => (r.pick(&["홍길동", "김철수", "이영희", "박민수"]).to_string(), None),
                        None => {
                            s.decoys += 1;
                            (format!("202612{:02}-{}", 1 + r.below(28), r.num(6)), None)
                        }
                    });
                }
                let w = cells.iter().map(|c| width(f, size, &c.0)).fold(0.0, f32::max);
                for (i, (t, k)) in cells.into_iter().enumerate() {
                    let mut line = Line { text: t.clone(), x, y: y + i as f32 * step, spans: vec![] };
                    if let Some(k) = k {
                        line.spans.push((0, t.chars().count(), s.truths.len()));
                        s.truths.push((k, t));
                    }
                    s.lines.push(line);
                }
                x += w + px * (1.8 + r.below(3) as f32);
            }
        }
        2 => {
            s.layout = "문장(줄바꿈)";
            let max = px * (22.0 + r.below(12) as f32);
            for _ in 0..4 {
                let k = kind(r);
                let v = value(r, k);
                let named = r.chance(70);
                let head = match (k, named) {
                    (_, false) => r.pick(&["안녕하세요, 확인 부탁드립니다. ", "전달드립니다 ", "내일까지 "]).to_string(),
                    (k, true) => format!("{} {} ", r.pick(&["고객님", "문의하신", "담당자"]), label(r, k)),
                };
                let tail = r.pick(&[" 입니다. 감사합니다.", " 으로 부탁드려요.", " 확인했습니다. 내일 다시 연락드리겠습니다."]);
                let all: Vec<char> = format!("{head}{v}{tail}").chars().collect();
                let (a, b) = (head.chars().count(), head.chars().count() + v.chars().count());
                let id = s.truths.len();
                s.truths.push((k, v));
                // 메신저처럼 폭을 넘으면 글자 단위로 줄을 바꾼다
                let mut i = 0;
                while i < all.len() {
                    let from = i;
                    let mut w = 0.0;
                    while i < all.len() {
                        w += width(f, size, &all[i].to_string());
                        if w > max {
                            break;
                        }
                        i += 1;
                    }
                    let mut line = Line { text: all[from..i].iter().collect(), x: x0, y, spans: vec![] };
                    if a < i && b > from {
                        line.spans.push((a.max(from) - from, b.min(i) - from, id));
                    }
                    s.lines.push(line);
                    y += step;
                }
                y += step * 0.8;
            }
        }
        _ => {
            s.layout = "비슷한 값만";
            for _ in 0..9 {
                let (l, v) = decoy(r);
                s.decoys += 1;
                let text = if r.chance(75) { format!("{l}: {v}") } else { v };
                s.lines.push(Line { text, x: x0, y, spans: vec![] });
                y += step;
            }
        }
    }
    let right = s.lines.iter().map(|l| l.x + width(f, size, &l.text)).fold(0.0, f32::max);
    let bottom = s.lines.iter().map(|l| l.y).fold(0.0, f32::max) + step;
    (s.w, s.h) = ((right + 30.0) as u32, (bottom + 20.0) as u32);
    s
}

/// 글자마다의 상자(가로는 글꼴의 폭, 세로는 줄 높이)
fn char_boxes(l: &Line, f: &FontVec, px: f32) -> Vec<Rect> {
    let size = px * f.height_unscaled() / f.units_per_em().unwrap_or(1000.0);
    let sf = f.as_scaled(PxScale::from(size));
    let mut x = l.x;
    l.text
        .chars()
        .map(|c| {
            let w = sf.h_advance(sf.glyph_id(c));
            let r = Rect::new(x, l.y, w, sf.height());
            x += w;
            r
        })
        .collect()
}

fn render(s: &Scene, f: &FontVec) -> RgbImage {
    let (bg, fg) = if s.dark { ([30u8, 31, 34], [220u8, 222, 226]) } else { ([255; 3], [32, 34, 38]) };
    let mut img = RgbImage::from_pixel(s.w, s.h, Rgb(bg));
    let size = PxScale::from(s.size * f.height_unscaled() / f.units_per_em().unwrap_or(1000.0));
    let sf = f.as_scaled(size);
    for l in &s.lines {
        for (c, b) in l.text.chars().zip(char_boxes(l, f, s.size)) {
            let g = sf.glyph_id(c).with_scale_and_position(size, point(b.x, l.y + sf.ascent()));
            let Some(o) = f.outline_glyph(g) else { continue };
            let at = o.px_bounds().min;
            o.draw(|gx, gy, a| {
                let (x, y) = (at.x as i32 + gx as i32, at.y as i32 + gy as i32);
                if x >= 0 && y >= 0 && (x as u32) < s.w && (y as u32) < s.h {
                    let p = img.get_pixel_mut(x as u32, y as u32);
                    for i in 0..3 {
                        p[i] = (p[i] as f32 + (fg[i] as f32 - p[i] as f32) * a.min(1.0)) as u8;
                    }
                }
            });
        }
    }
    img
}

// ------------------------------------------------------------ 채점

#[derive(Default, Clone)]
struct Count {
    total: usize,
    /// 모든 글자가 가려짐
    full: usize,
    /// 일부 글자만 가려짐
    part: usize,
    /// 모두 가려졌고 종류도 맞음
    kind_ok: usize,
    /// `Confirmed`만 가렸을 때 모두 가려짐
    confirmed: usize,
}

#[derive(Default)]
struct Score {
    kind: BTreeMap<&'static str, Count>,
    size: BTreeMap<String, Count>,
    layout: BTreeMap<&'static str, Count>,
    chars: BTreeMap<String, (usize, usize)>,
    decoys: usize,
    false_all: usize,
    false_confirmed: usize,
    false_kind: BTreeMap<&'static str, usize>,
    ms: Vec<f64>,
    notes: Vec<String>,
}

fn distance(a: &[char], b: &[char]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut diag = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let v = (diag + (x != y) as usize).min(row[j] + 1).min(row[j + 1] + 1);
            diag = std::mem::replace(&mut row[j + 1], v);
        }
    }
    row[b.len()]
}

fn size_group(px: f32) -> String {
    match px as u32 {
        0..=14 => "12~14px",
        15..=18 => "16~18px",
        _ => "20~24px",
    }
    .into()
}

fn grade(score: &mut Score, s: &Scene, f: &FontVec, seen: &[TextBox], found: &[Finding], n: usize) {
    let boxes: Vec<Vec<Rect>> = s.lines.iter().map(|l| char_boxes(l, f, s.size)).collect();
    // OCR 글자 정확도: 줄 위에 놓인 글자를 왼쪽부터 모아 원문과 비교(띄어쓰기 제외)
    let read: Vec<(char, Rect)> =
        seen.iter().flat_map(|b| b.text.chars().zip(b.char_rects())).filter(|c| c.0 != ' ').collect();
    for (l, b) in s.lines.iter().zip(&boxes) {
        let area = Rect::new(b[0].x - s.size, b[0].y, b.last().unwrap().right() - b[0].x + 2.0 * s.size, b[0].h);
        let mut got: Vec<_> = read.iter().filter(|c| area.contains(c.1.center())).collect();
        got.sort_by(|p, q| p.1.x.total_cmp(&q.1.x));
        let got: Vec<char> = got.iter().map(|c| c.0).collect();
        let want: Vec<char> = l.text.chars().filter(|c| *c != ' ').collect();
        let e = score.chars.entry(size_group(s.size)).or_default();
        e.0 += want.len();
        e.1 += distance(&want, &got).min(want.len());
    }
    let mut truth_chars: Vec<Rect> = Vec::new();
    for (id, (kind, text)) in s.truths.iter().enumerate() {
        let mut need = Vec::new();
        for (l, b) in s.lines.iter().zip(&boxes) {
            let chars: Vec<char> = l.text.chars().collect();
            for &(a, e, _) in l.spans.iter().filter(|p| p.2 == id) {
                need.extend((a..e).filter(|&i| chars[i] != ' ').map(|i| b[i]));
            }
        }
        let hit = |only: Option<Confidence>, k: Option<Kind>| {
            need.iter()
                .filter(|r| {
                    found.iter().any(|f| {
                        only.is_none_or(|c| f.confidence == c)
                            && k.is_none_or(|k| f.kind == k)
                            && f.rects.iter().any(|b| b.contains(r.center()))
                    })
                })
                .count()
        };
        let (all, strict, same) = (hit(None, None), hit(Some(Confidence::Confirmed), None), hit(None, Some(*kind)));
        for c in [
            score.kind.entry(kind.label_ko()).or_default(),
            score.size.entry(size_group(s.size)).or_default(),
            score.layout.entry(s.layout).or_default(),
        ] {
            c.total += 1;
            c.full += (all == need.len()) as usize;
            c.part += (all > 0 && all < need.len()) as usize;
            c.kind_ok += (same == need.len()) as usize;
            c.confirmed += (strict == need.len()) as usize;
        }
        if all < need.len() {
            score.notes.push(format!("장면 {n} 놓침 {} {}/{} [{}] {}px {}", kind.id(), all, need.len(), text, s.size, s.layout));
        }
        truth_chars.extend(need);
    }
    score.decoys += s.decoys;
    for f in found {
        if !f.rects.iter().any(|b| truth_chars.iter().any(|t| b.contains(t.center()))) {
            score.false_all += 1;
            score.false_confirmed += (f.confidence == Confidence::Confirmed) as usize;
            *score.false_kind.entry(f.kind.label_ko()).or_default() += 1;
            let t: Vec<String> = f.sources.iter()
                .map(|p| seen[p.box_index].text.chars().skip(p.chars.start).take(p.chars.len()).collect()).collect();
            score.notes.push(format!("장면 {n} 오탐 {} {:?} [{}] {}", f.kind.id(), f.confidence, t.join("|"), s.layout));
        }
    }
}

fn pct(a: usize, b: usize) -> String {
    if b == 0 { "-".into() } else { format!("{:.1}%", 100.0 * a as f64 / b as f64) }
}

fn report(s: &Score, title: &str) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "### {title}\n");
    let table = |o: &mut String, head: &str, rows: Vec<(String, Count)>| {
        let _ = writeln!(o, "| {head} | 개수 | 누락률 | 전혀 못 가림 | 일부만 가림 | 누락률(확실한 것만 가릴 때) | 종류까지 맞음 |\n|---|---:|---:|---:|---:|---:|---:|");
        for (n, c) in rows {
            let miss = c.total - c.full;
            let _ = writeln!(o, "| {n} | {} | {} | {} | {} | {} | {} |", c.total, pct(miss, c.total), miss - c.part, c.part,
                pct(c.total - c.confirmed, c.total), pct(c.kind_ok, c.total));
        }
        o.push('\n');
    };
    let mut all = Count::default();
    for c in s.kind.values() {
        all.total += c.total;
        all.full += c.full;
        all.part += c.part;
        all.kind_ok += c.kind_ok;
        all.confirmed += c.confirmed;
    }
    let mut rows: Vec<_> = s.kind.iter().map(|(k, c)| (k.to_string(), c.clone())).collect();
    rows.push(("**전체**".into(), all));
    table(&mut o, "종류", rows);
    table(&mut o, "글자 크기", s.size.iter().map(|(k, c)| (k.clone(), c.clone())).collect());
    table(&mut o, "배치", s.layout.iter().map(|(k, c)| (k.to_string(), c.clone())).collect());
    let _ = writeln!(o, "- 오탐: 비슷한 값 {}개 중 {}건({}), 확실로 표시한 것 {}건. 종류별 {:?}", s.decoys, s.false_all,
        pct(s.false_all, s.decoys), s.false_confirmed, s.false_kind);
    if !s.ms.is_empty() {
        let c: Vec<String> = s.chars.iter().map(|(k, (n, e))| format!("{k} {}", pct(n - e, *n))).collect();
        let (n, e) = s.chars.values().fold((0, 0), |m, v| (m.0 + v.0, m.1 + v.1));
        let _ = writeln!(o, "- OCR 글자 정확도(띄어쓰기 제외): 전체 {} ({n}자), {}", pct(n - e, n), c.join(", "));
        let mut t = s.ms.clone();
        t.sort_by(f64::total_cmp);
        let _ = writeln!(o, "- OCR 시간: 중앙값 {:.0}ms, 최대 {:.0}ms (그림 {}장)", t[t.len() / 2], t[t.len() - 1], t.len());
    }
    o
}

// ------------------------------------------------------------ 실행

fn default_fonts() -> Vec<(PathBuf, u32)> {
    let list: &[(&str, u32)] = if cfg!(windows) {
        &[("C:/Windows/Fonts/malgun.ttf", 0), ("C:/Windows/Fonts/malgunbd.ttf", 0), ("C:/Windows/Fonts/gulim.ttc", 0), ("C:/Windows/Fonts/batang.ttc", 0)]
    } else if cfg!(target_os = "macos") {
        &[("/System/Library/Fonts/AppleSDGothicNeo.ttc", 0), ("/System/Library/Fonts/Supplemental/AppleGothic.ttf", 0)]
    } else {
        &[
            ("/usr/share/fonts/truetype/nanum/NanumGothic.ttf", 0),
            ("/usr/share/fonts/truetype/nanum/NanumBarunGothicBold.ttf", 0),
            ("/usr/share/fonts/truetype/nanum/NanumSquareR.ttf", 0),
            ("/usr/share/fonts/truetype/nanum/NanumMyeongjo.ttf", 0),
            ("/usr/share/fonts/truetype/nanum/D2Coding-Ver1.3.2-20180524-ligature.ttf", 0),
            ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 1),
        ]
    };
    list.iter().map(|&(p, i)| (p.into(), i)).collect()
}

fn stop(code: i32, message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(code)
}

fn main() {
    let mut opt: BTreeMap<String, String> = BTreeMap::new();
    let mut fonts: Vec<(PathBuf, u32)> = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--show" | "--check" => {
                opt.insert(a, String::new());
            }
            "--mode" | "--scenes" | "--seed" | "--scale" | "--lang" | "--font" | "--paddle" | "--dump" | "--out" => {
                let v = args.next().unwrap_or_else(|| stop(2, USAGE));
                if a == "--font" {
                    fonts.push((v.into(), 0));
                } else {
                    opt.insert(a, v);
                }
            }
            _ => stop(2, USAGE),
        }
    }
    fn number<T: std::str::FromStr>(o: &BTreeMap<String, String>, k: &str, d: T) -> T {
        o.get(k).map_or(d, |v| v.parse().unwrap_or_else(|_| stop(2, USAGE)))
    }
    let text_mode = match opt.get("--mode").map(String::as_str) {
        None | Some("image") => false,
        Some("text") => true,
        _ => stop(2, USAGE),
    };
    let seed: u64 = number(&opt, "--seed", 1000);
    let scenes: usize = number(&opt, "--scenes", if text_mode { 1500 } else { 60 });
    let mut options = OcrOptions { scale: number(&opt, "--scale", 1.0), ..Default::default() };
    if let Some(l) = opt.get("--lang") {
        options.languages[0] = l.clone();
    }
    if cfg!(target_os = "linux") {
        let dir = opt.get("--paddle").map(PathBuf::from).unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cache/modu-capture-ocr")
        });
        options.paddle = Some(PaddleFiles {
            runtime: dir.join("libonnxruntime.so"),
            det_model: dir.join("det.onnx"),
            rec_model: dir.join("rec.onnx"),
            rec_config: dir.join("rec.yml"),
        });
    }

    let engine = (!text_mode).then(|| {
        ocr::open(&options).unwrap_or_else(|e| {
            let mut m = e.to_string();
            if let Some(c) = e.install_command() {
                let _ = write!(m, "\n관리자 PowerShell에서 설치:\n{c}");
            }
            stop(if matches!(e, OcrError::LanguageMissing { .. }) { 3 } else { 4 }, &m)
        })
    });
    let name = engine.as_ref().map_or("OCR 없이 규칙만", |e| e.name());
    if opt.contains_key("--check") {
        println!("OCR 준비됨: {name}");
        return;
    }

    let custom = !fonts.is_empty();
    let fonts: Vec<FontVec> = if custom { fonts } else { default_fonts() }
        .into_iter()
        .filter_map(|(p, i)| FontVec::try_from_vec_and_index(std::fs::read(p).ok()?, i).ok())
        .filter(|f| f.glyph_id('가').0 != 0)
        .collect();
    if fonts.is_empty() {
        stop(2, "한글 글꼴을 찾지 못함. --font 로 지정하세요.");
    }

    let dump = opt.get("--dump").map(PathBuf::from);
    if let Some(d) = &dump {
        std::fs::create_dir_all(d).unwrap_or_else(|e| stop(2, &format!("폴더를 만들 수 없음: {e}")));
    }
    let mut rng = Rng(seed);
    let mut score = Score::default();
    for n in 0..scenes {
        let s = scene(&mut rng, &fonts);
        let f = &fonts[s.font];
        let seen: Vec<TextBox> = match &engine {
            None => s
                .lines
                .iter()
                .map(|l| {
                    let chars = char_boxes(l, f, s.size);
                    let rect = chars.iter().copied().reduce(|a, b| a.union(&b)).unwrap();
                    TextBox { text: l.text.clone(), rect, chars, score: 1.0 }
                })
                .collect(),
            Some(e) => {
                let img = render(&s, f);
                let t = Instant::now();
                let seen = e.recognize(&img).unwrap_or_else(|e| stop(4, &e.to_string()));
                score.ms.push(t.elapsed().as_secs_f64() * 1000.0);
                if let Some(d) = &dump {
                    let mut out = img.clone();
                    for r in detect(&seen).iter().flat_map(|f| f.rects.clone()) {
                        for y in r.y as u32..(r.bottom().ceil() as u32).min(s.h) {
                            for x in r.x as u32..(r.right().ceil() as u32).min(s.w) {
                                out.put_pixel(x, y, Rgb([200, 40, 40]));
                            }
                        }
                    }
                    let save = |i: &RgbImage, k: &str| i.save(d.join(format!("{n:03}-{k}.png")));
                    if let Err(e) = save(&img, "a").and_then(|_| save(&out, "b")) {
                        stop(2, &format!("그림을 저장할 수 없음: {e}"));
                    }
                }
                seen
            }
        };
        let found = detect(&seen);
        grade(&mut score, &s, f, &seen, &found, n);
    }
    let title = format!("{name} · {} · 장면 {scenes} · 씨앗 {seed} · 배율 {} · 글꼴 {}종", std::env::consts::OS, options.scale, fonts.len());
    let text = report(&score, &title);
    println!("{text}");
    if opt.contains_key("--show") {
        score.notes.iter().for_each(|n| println!("{n}"));
    }
    if let Some(p) = opt.get("--out") {
        std::fs::write(p, &text).unwrap_or_else(|e| stop(2, &format!("저장할 수 없음: {e}")));
    }
}
