//! 글자+상자 목록에서 개인정보를 찾는다.
//!
//! 1. 상자를 줄(row)로 묶고, 가까운 상자끼리 조각(segment)으로 잇는다.
//! 2. 줄 하나, 그리고 위아래로 이어질 수 있는 조각 2~3개를 붙인 글에서 규칙을 찾는다.
//! 3. 겹치는 후보는 근거가 강한 쪽을 남기고, 글자 위치를 상자로 되돌린다.

use crate::types::{Confidence, Finding, Kind, Rect, Source, TextBox};
use regex::Regex;
use std::sync::LazyLock;

/// 이어 붙인 글의 글자 하나가 온 곳. 끼워 넣은 빈칸은 `None`.
type Origin = Option<(usize, usize)>;

struct Segment {
    chars: Vec<char>,
    origin: Vec<Origin>,
    rect: Rect,
    row: usize,
    /// 줄에서 몇 번째 조각인가, 마지막 조각인가
    first: bool,
    last: bool,
}

/// 규칙을 적용할 글
struct Stream {
    chars: Vec<char>,
    origin: Vec<Origin>,
    /// 줄이 바뀐 자리(글자 위치)
    breaks: Vec<usize>,
    /// 이름표를 찾을 때 함께 볼 앞쪽 글(위 줄, 표 머리글). (시작 글자 위치, 글)
    /// 표에서는 칸마다 머리글이 달라 조각별로 둔다.
    above: Vec<(usize, String)>,
}

struct Hit {
    kind: Kind,
    confidence: Confidence,
    origin: Vec<(usize, usize)>,
}

/// 개인정보를 찾는다. 결과는 위에서 아래, 왼쪽에서 오른쪽 순서다.
///
/// 자동 인식은 빠뜨릴 수 있으므로 화면에는 반드시 "보내기 전에 확인" 안내를 함께 둔다.
pub fn detect(boxes: &[TextBox]) -> Vec<Finding> {
    let segments = build_segments(boxes);
    let mut hits = Vec::new();
    for stream in row_streams(&segments) {
        scan_all(&stream, &mut hits);
    }
    // 한 줄 안에서 끝난 후보를 먼저 정하고, 줄이 나뉜 후보는 그것과 부딪히지 않을 때만 넣는다.
    let single = resolve(hits, Vec::new());
    let mut wrapped = Vec::new();
    for stream in wrapped_streams(&segments) {
        scan_wrapped(&stream, &single, &mut wrapped);
    }
    let all = resolve(wrapped, single);
    let mut out: Vec<Finding> = all.into_iter().map(|h| to_finding(h, boxes)).collect();
    out.sort_by(|a, b| {
        let (p, q) = (a.rects[0], b.rects[0]);
        p.y.total_cmp(&q.y).then(p.x.total_cmp(&q.x))
    });
    out
}

// ---------------------------------------------------------------- 줄 묶기

fn build_segments(boxes: &[TextBox]) -> Vec<Segment> {
    let mut order: Vec<usize> = (0..boxes.len()).filter(|&i| !boxes[i].text.trim().is_empty()).collect();
    order.sort_by(|&a, &b| boxes[a].rect.center().1.total_cmp(&boxes[b].rect.center().1));

    let mut rows: Vec<(Rect, Vec<usize>)> = Vec::new();
    for i in order {
        let r = boxes[i].rect;
        let hit = rows.iter_mut().rev().take(4).find(|(row, _)| {
            row.overlap_y(&r) > 0.55 * row.h.min(r.h) && row.h.max(r.h) < 2.5 * row.h.min(r.h).max(1.0)
        });
        match hit {
            // 줄 높이는 첫 상자로 고정한다(기울거나 큰 글자가 줄을 계속 넓히지 않게)
            Some((_, v)) => v.push(i),
            None => rows.push((r, vec![i])),
        }
    }
    rows.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));

    let mut out: Vec<Segment> = Vec::new();
    for (row, (_, mut v)) in rows.into_iter().enumerate() {
        v.sort_by(|&a, &b| boxes[a].rect.x.total_cmp(&boxes[b].rect.x));
        let start = out.len();
        for i in v {
            let b = &boxes[i];
            let chars: Vec<char> = b.text.chars().map(normalize).collect();
            let origin: Vec<Origin> = (0..chars.len()).map(|c| Some((i, c))).collect();
            if out.len() > start {
                let seg = out.last_mut().unwrap();
                let gap = b.rect.x - seg.rect.right();
                let h = seg.rect.h.min(b.rect.h);
                if gap < 1.3 * h {
                    if gap > 0.12 * h {
                        seg.chars.push(' ');
                        seg.origin.push(None);
                    }
                    seg.chars.extend(chars);
                    seg.origin.extend(origin);
                    seg.rect = seg.rect.union(&b.rect);
                    continue;
                }
            }
            out.push(Segment { chars, origin, rect: b.rect, row, first: false, last: false });
        }
        out[start].first = true;
        out.last_mut().unwrap().last = true;
    }
    out
}

fn text_of(s: &Segment) -> String {
    s.chars.iter().collect()
}

fn digits(s: &[char]) -> usize {
    s.iter().filter(|c| c.is_ascii_digit()).count()
}

/// 같은 세로칸에서 위로 올라가며 만나는 첫 이름표(숫자가 거의 없는 조각)
fn header_above(segs: &[Segment], i: usize) -> String {
    let me = &segs[i];
    let mut best: Option<&Segment> = None;
    for s in segs {
        if s.row < me.row
            && s.rect.overlap_x(&me.rect) > 0.3 * s.rect.w.min(me.rect.w)
            && s.chars.len() <= 20
            && digits(&s.chars) < 4
            && !s.chars.contains(&'@')
            && best.is_none_or(|b| s.row > b.row)
        {
            best = Some(s);
        }
    }
    best.map(text_of).unwrap_or_default()
}

fn row_streams(segs: &[Segment]) -> Vec<Stream> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < segs.len() {
        let row = segs[i].row;
        let mut st = Stream { chars: vec![], origin: vec![], breaks: vec![], above: vec![] };
        while i < segs.len() && segs[i].row == row {
            if !st.chars.is_empty() {
                // 멀리 떨어진 조각: 값은 이어지지 않지만 이름표는 이어진다
                st.chars.push('\t');
                st.origin.push(None);
            }
            // 숫자가 없는 칸은 머리글을 비워 앞 칸의 것이 이어지지 않게 한다
            let head = if digits(&segs[i].chars) >= 6 { header_above(segs, i) } else { String::new() };
            st.above.push((st.chars.len(), head));
            st.chars.extend(&segs[i].chars);
            st.origin.extend(&segs[i].origin);
            i += 1;
        }
        out.push(st);
    }
    out
}

/// 위 조각의 끝이 아래 조각의 처음으로 이어질 수 있는가
fn can_wrap(a: &Segment, b: &Segment) -> bool {
    let h = a.rect.h.min(b.rect.h);
    if b.row <= a.row || a.rect.h.max(b.rect.h) > 1.7 * h || b.rect.y - a.rect.bottom() > 1.3 * h {
        return false;
    }
    let same_column = a.rect.overlap_x(&b.rect) > 0.5 * a.rect.w.min(b.rect.w)
        && (a.rect.x - b.rect.x).abs() < 1.5 * h;
    let paragraph = a.last && b.first && b.rect.x < a.rect.right();
    same_column || paragraph
}

fn wrapped_streams(segs: &[Segment]) -> Vec<Stream> {
    let next: Vec<Vec<usize>> = segs
        .iter()
        .map(|a| {
            segs.iter()
                .enumerate()
                .filter(|(_, b)| b.row > a.row && b.row <= a.row + 2 && can_wrap(a, b))
                .map(|(j, _)| j)
                .take(4)
                .collect()
        })
        .collect();
    let mut out = Vec::new();
    for i in 0..segs.len() {
        for &j in &next[i] {
            out.push(join(segs, &[i, j]));
            for &k in &next[j] {
                out.push(join(segs, &[i, j, k]));
            }
        }
    }
    out
}

fn join(segs: &[Segment], ids: &[usize]) -> Stream {
    let first = &segs[ids[0]];
    // 첫 조각 왼쪽에 떨어져 있는 이름표도 근거로 쓴다
    let mut above = header_above(segs, ids[0]);
    for s in segs.iter().filter(|s| s.row == first.row && s.rect.x < first.rect.x) {
        above.push(' ');
        above.push_str(&text_of(s));
    }
    let mut st = Stream { chars: vec![], origin: vec![], breaks: vec![], above: vec![(0, above)] };
    for (n, &i) in ids.iter().enumerate() {
        let s = &segs[i];
        let (mut a, mut b) = (0, s.chars.len());
        while a < b && s.chars[a].is_whitespace() {
            a += 1;
        }
        while b > a && s.chars[b - 1].is_whitespace() {
            b -= 1;
        }
        if n > 0 {
            st.breaks.push(st.chars.len());
        }
        st.chars.extend(&s.chars[a..b]);
        st.origin.extend(&s.origin[a..b]);
    }
    st
}

// ---------------------------------------------------------------- 글자 고르기

/// 전각·여러 가지 줄표를 기본 글자로 바꾼다(글자 수는 그대로)
fn normalize(c: char) -> char {
    match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        '‐' | '‑' | '‒' | '–' | '—' | '―' | '−' | '﹣' | 'ー' | '─' | '\u{ad}' => '-',
        '·' | '•' | '∙' | '・' => '.',
        '©' | '®' => '@',
        '\u{a0}' | '\u{3000}' | '\t' | '\n' | '\r' => ' ',
        '●' | '○' | '※' => '*',
        _ => c,
    }
}

/// 숫자 옆에서 숫자로 잘못 읽히기 쉬운 영문을 숫자로 바꾼 사본
fn digit_view(chars: &[char]) -> Vec<char> {
    let mut v = chars.to_vec();
    let sep = |c: char| matches!(c, '-' | '.' | ' ' | ')' | '(');
    let map = |c: char| match c {
        'O' | 'o' | 'D' | 'Q' => Some('0'),
        'l' | 'I' | '|' | 'i' => Some('1'),
        'Z' | 'z' => Some('2'),
        'S' | 's' => Some('5'),
        'B' => Some('8'),
        _ => None,
    };
    let mut i = 0;
    while i < v.len() {
        if map(chars[i]).is_none() {
            i += 1;
            continue;
        }
        let s = i;
        while i < v.len() && map(chars[i]).is_some() {
            i += 1;
        }
        // 영문 낱말의 일부면 건드리지 않는다. 한쪽은 숫자, 다른 쪽은 숫자·구분자·끝이어야 한다.
        let l = s.checked_sub(1).map(|p| chars[p]);
        let r = chars.get(i).copied();
        let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
        let edge = |c: Option<char>| c.is_none_or(|c| c.is_ascii_digit() || sep(c) || !c.is_ascii_alphanumeric());
        if i - s <= 3 && (digit(l) || digit(r)) && edge(l) && edge(r) {
            for (k, &c) in chars.iter().enumerate().take(i).skip(s) {
                v[k] = map(c).unwrap();
            }
        }
    }
    v
}

// ---------------------------------------------------------------- 규칙

macro_rules! re {
    ($name:ident, $pat:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($pat).unwrap());
    };
}

re!(RRN, r"^([0-9]{2})([0-9]{2})([0-9]{2}) ?[-.~_]? ?([0-9])[0-9*xX]{6}");
re!(RRN_LOOSE, r"^[0-9]{5,7} ?[-.~_: ] ?[0-9][0-9*]{4,7}");
re!(CARD, r"^[0-9]{4}([-. ]{0,3})[0-9]{4}[-. ]{0,3}[0-9]{4}[-. ]{0,3}[0-9]{1,7}");
re!(AMEX, r"^3[47][0-9]{2}[-. ]{0,3}[0-9]{6}[-. ]{0,3}[0-9]{5}");
re!(MOBILE, r"^(?:\+?82[-., ()]{0,3}(?:\(?0\)?)?[-., ]?1[016789]|\(?01[016789]\)?)[-., )]{0,3}[0-9]{3,4}[-., ]{0,3}[0-9]{4}");
re!(LANDLINE, r"^(?:\+?82[-., ()]{0,3}(?:\(?0\)?)?[-., ]?(?:2|[3-6][1-5]|70|50[2-8]|80)|\(?0(?:2|[3-6][1-5]|70|50[2-8]?|80)\)?)[-., )]{0,3}[0-9]{3,4}[-., ]{0,3}[0-9]{4}");
re!(REPRESENTATIVE, r"^1(?:5(?:22|33|44|66|77|88|99)|6(?:00|44|61|66|68|70|88)|8(?:00|11|33|44|55|77|99))[-. ]{1,3}[0-9]{4}");
re!(PHONE_INTL, r"^\+[1-9][0-9]{0,2}[-. ]{0,2}\(?[0-9]{1,4}\)?(?:[-. ]{1,2}[0-9]{2,5}){1,4}");
re!(PHONE_US, r"^\(?[2-9][0-9]{2}\)?[-. ]{1,2}[2-9][0-9]{2}[-.][0-9]{4}");
re!(NUMBER_GROUPS, r"^[0-9]{2,8}(?: ?- ?[0-9]{1,8}){1,4}");
re!(NUMBER_RUN, r"^[0-9]{2,16}(?:[-. ]{1,3}[0-9]{1,9}){0,4}");
re!(EMAIL, r"^[A-Za-z0-9][A-Za-z0-9._%+\-]*(?: ?@ ?| ?\[at\] ?)[A-Za-z0-9][A-Za-z0-9\-]*(?:(?: ?[.,] ?|\.)[A-Za-z0-9\-]+)*");
re!(KEY_KNOWN, concat!(
    r"^(?:sk[-_](?:ant|proj|live|test|or|svcacct)?[-_]?[A-Za-z0-9_\-]{16,}|[prw][khs]{1,2}(?:sec)?_(?:live|test)?_?[A-Za-z0-9]{16,}",
    r"|A[KS]IA ?[0-9A-Za-z]{14,18}|gh[pousr][_ ][A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|glpat-[A-Za-z0-9_\-]{16,}",
    r"|A[Il1]za[A-Za-z0-9_\-]{28,}|xox[a-z]-[A-Za-z0-9\-]{12,}|ya29\.[A-Za-z0-9_\-]{16,}|hf_[A-Za-z0-9]{20,}|npm_[A-Za-z0-9]{24,}",
    r"|r8_[A-Za-z0-9]{24,}|SG\.[A-Za-z0-9_\-]{12,}\.[A-Za-z0-9_\-]{12,}|pypi-[A-Za-z0-9_\-]{24,}",
    r"|eyJ[A-Za-z0-9_\-]{10,}(?:\.[A-Za-z0-9_\-]{6,}){1,2}|AC[0-9a-f]{32})"
));
re!(KEY_RUN, r"^[A-Za-z0-9_\-+/.~]{16,}=*");
re!(KEY_LABEL, concat!(
    r"(?i)(?:api[ _\-]?key|api ?키|secret(?:[ _\-]?(?:access)?[ _\-]?key)?|access[ _\-]?(?:key|token)(?:[ _\-]?id)?|auth[ _\-]?token",
    r"|private[ _\-]?key|client[ _\-]?secret|token|bearer|인증 ?키|비밀 ?키|시크릿|토큰|서비스 ?키)[a-zA-Z_]*[`\x22' ]*[:=\s]*[>]?[`\x22' ]*$"
));
re!(PEM, r"^-{3,5} ?BEGIN[A-Z ]*PRIVATE KEY ?-{3,5}");
re!(DATE_FIRST, r"^(?:19|20)[0-9]{2}(?:0[1-9]|1[0-2])(?:0[1-9]|[12][0-9]|3[01])(?:[^0-9]|$)");

re!(L_RRN, r"(?i)주민|외국인 ?등록|rrn|resident");
re!(L_CARD, r"(?i)카드|card|visa|master|amex");
re!(L_ACCOUNT, r"(?i)계좌|은행|뱅크|입금|송금|이체|예금|환불|농협|신협|수협|새마을|우체국|신한|국민|기업|케이뱅|토스|account|acct|bank");
re!(L_PHONE, r"(?i)전화|연락|휴대|핸드폰|폰|번호 ?:|팩스|tel|phone|mobile|fax|cell|h\.?p\b");
re!(L_EMAIL, r"(?i)메일|e-?mail");
re!(L_NOT_ACCOUNT, r"(?i)사업자|법인|송장|운송|주문|접수|모델|버전|제품|상품|품번|품목|시리얼|serial|order|invoice|tracking|model|version|isbn|우편|관리번호|문서|특허|바코드|등기|승인번호|sku|p/?n\b|s/?n\b|ticket|티켓|예약");
re!(L_NOT_RRN, r"(?i)법인|주문|송장|운송|접수|승인|문서|order|serial|시리얼|timestamp|로그");

/// 앞쪽 이름표. 가장 가까운 이름표가 이긴다.
struct Context {
    near: String,
    above: String,
}

impl Context {
    fn new(st: &Stream, start: usize) -> Self {
        let from = start.saturating_sub(28);
        let near: String = st.chars[from..start].iter().collect();
        let above = st.above.iter().rev().find(|(at, _)| *at <= start).map(|(_, t)| t.clone()).unwrap_or_default();
        Self { near, above }
    }
    /// 이름표가 있는가. 같은 줄에 반대 이름표가 더 가까이 있으면 아니다.
    fn has(&self, want: &Regex, not: Option<&Regex>) -> bool {
        let last = |re: &Regex, s: &str| re.find_iter(s).last().map(|m| m.end());
        let w = last(want, &self.near);
        let n = not.and_then(|r| last(r, &self.near));
        match (w, n) {
            (Some(a), Some(b)) => a >= b,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => want.is_match(&self.above) && !not.is_some_and(|r| r.is_match(&self.above)),
        }
    }
    fn denies(&self, not: &Regex) -> bool {
        not.is_match(&self.near) || not.is_match(&self.above)
    }
}

/// 규칙이 맞춘 글자 범위와 확신
type Match = (usize, usize, Kind, Confidence);

fn scan_all(st: &Stream, hits: &mut Vec<Hit>) {
    for (a, b, kind, confidence) in matches(st) {
        push(st, a, b, kind, confidence, hits);
    }
}

fn push(st: &Stream, a: usize, b: usize, kind: Kind, confidence: Confidence, hits: &mut Vec<Hit>) {
    let origin: Vec<_> = st.origin[a..b].iter().flatten().copied().collect();
    if !origin.is_empty() {
        hits.push(Hit { kind, confidence, origin });
    }
}

/// 줄이 나뉜 글에서는 줄바꿈에 걸친 것만, 그리고 정말 이어진 값이라고 볼 근거가 있을 때만 받는다.
fn scan_wrapped(st: &Stream, single: &[Hit], hits: &mut Vec<Hit>) {
    for (a, b, kind, confidence) in matches(st) {
        // 모든 줄바꿈에 걸쳐야 한다(하나만 걸친 것은 조각 2개짜리 글에서 찾는다)
        if !st.breaks.iter().all(|&k| a < k && k < b) {
            continue;
        }
        let k = st.breaks[0];
        let sep = |c: char| matches!(c, '-' | '.' | '_' | '@' | '+' | '/');
        let split_at_sep = sep(st.chars[k - 1]) || sep(st.chars[k]);
        let ctx = Context::new(st, a);
        let numbers = digits(&st.chars[a..b]);
        let hyphen = st.chars[a..b].contains(&'-');
        let ok = match kind {
            Kind::ResidentId => confidence == Confidence::Confirmed,
            Kind::Card => confidence == Confidence::Confirmed,
            Kind::Phone => {
                split_at_sep || ctx.has(&L_PHONE, None) || (hyphen && matches!(numbers, 10..=12))
            }
            Kind::Account => {
                hyphen && ctx.has(&L_ACCOUNT, Some(&L_NOT_ACCOUNT))
            }
            Kind::Email => split_at_sep || ctx.has(&L_EMAIL, None),
            Kind::ApiKey => {
                // 아래 줄이 보통 낱말이면 열쇠의 이어짐이 아니다
                st.breaks.iter().all(|&k| {
                    let tail: Vec<char> = st.chars[k..b].to_vec();
                    b == st.chars.len() && tail.len() >= 4 && looks_random(&tail, 0)
                })
            }
        };
        if !ok {
            continue;
        }
        // 한 줄에서 이미 온전히 찾은 값을 옆 줄 글자와 붙이지 않는다
        let origin: Vec<_> = st.origin[a..b].iter().flatten().copied().collect();
        let swallowed = single.iter().any(|h| {
            h.confidence == Confidence::Confirmed
                && h.origin.iter().any(|o| origin.contains(o))
                && !(matches!(kind, Kind::ApiKey | Kind::Email) && h.kind == kind && (split_at_sep || kind == Kind::ApiKey))
        });
        if !swallowed {
            hits.push(Hit { kind, confidence, origin });
        }
    }
}

fn matches(st: &Stream) -> Vec<Match> {
    use Confidence::*;
    let raw = &st.chars;
    let num = digit_view(raw);
    let mut out: Vec<Match> = Vec::new();

    // 정규식은 바이트로 답하므로 시작 글자마다 잘라 쓰고 글자 수로 바꾼다
    let at = |re: &Regex, s: &str| re.find(s).map(|m| s[..m.end()].chars().count());
    let num_text: String = num.iter().collect();
    let raw_text: String = raw.iter().collect();
    let offsets = |t: &str| t.char_indices().map(|(i, _)| i).collect::<Vec<_>>();
    let (num_at, raw_at) = (offsets(&num_text), offsets(&raw_text));

    for i in 0..raw.len() {
        let c = num[i];
        // ------------------------------------------------ 숫자로 된 것
        if (c.is_ascii_digit() || c == '+' || c == '(') && number_starts(&num, i) {
            let s = &num_text[num_at[i]..];
            let ctx = Context::new(st, i);
            let free = |n: usize| number_ends(&num, i + n);

            if let Some(n) = at(&RRN, s).filter(|&n| free(n)) {
                let v = &num[i..i + n];
                let d: Vec<u32> = v.iter().filter_map(|c| c.to_digit(10)).collect();
                let (mm, dd) = (d[2] * 10 + d[3], d[4] * 10 + d[5]);
                let date = (1..=12).contains(&mm) && (1..=31).contains(&dd);
                let gender = (1..=8).contains(&d[6]) || d[6] == 9 || d[6] == 0;
                let label = ctx.has(&L_RRN, Some(&L_NOT_RRN));
                let separated = n > 13;
                let sum = d.len() == 13 && rrn_checksum(&d);
                if label {
                    out.push((i, i + n, Kind::ResidentId, Confirmed));
                } else if date && gender && !ctx.denies(&L_NOT_RRN) {
                    if separated || sum {
                        out.push((i, i + n, Kind::ResidentId, Confirmed));
                    } else if (1..=4).contains(&d[6]) {
                        out.push((i, i + n, Kind::ResidentId, Suspected));
                    }
                }
            } else if let Some(n) = at(&RRN_LOOSE, s).filter(|&n| free(n)) {
                // 글자 하나를 빠뜨리거나 더 읽은 경우
                if L_RRN.is_match(&ctx.near) && ctx.has(&L_RRN, Some(&L_NOT_RRN)) {
                    out.push((i, i + n, Kind::ResidentId, Suspected));
                }
            }

            for re in [&*CARD, &*AMEX] {
                if let Some(n) = at(re, s).filter(|&n| free(n)) {
                    let d: Vec<u32> = num[i..i + n].iter().filter_map(|c| c.to_digit(10)).collect();
                    if !(13..=19).contains(&d.len()) || d.iter().all(|&x| x == d[0]) {
                        continue;
                    }
                    let label = ctx.has(&L_CARD, Some(&L_NOT_ACCOUNT));
                    let grouped = n >= d.len() + 2;
                    let issuer = matches!(d[0], 2..=6 | 9);
                    if luhn(&d) && issuer && (grouped || label || !ctx.denies(&L_NOT_ACCOUNT)) {
                        out.push((i, i + n, Kind::Card, Confirmed));
                    } else if label || (grouped && d.len() == 16 && issuer && !ctx.denies(&L_NOT_ACCOUNT)) {
                        // 검증 숫자가 틀림: OCR이 한 글자를 잘못 읽었을 수 있다
                        out.push((i, i + n, Kind::Card, Suspected));
                    }
                }
            }

            let label = ctx.has(&L_PHONE, None);
            if let Some(n) = at(&MOBILE, s).filter(|&n| free(n)) {
                out.push((i, i + n, Kind::Phone, Confirmed));
            } else if let Some(n) = at(&LANDLINE, s).filter(|&n| free(n)) {
                let separated = num[i..i + n].iter().any(|c| !c.is_ascii_digit());
                if separated || label {
                    out.push((i, i + n, Kind::Phone, Confirmed));
                }
            } else if let Some(n) = at(&REPRESENTATIVE, s).filter(|&n| free(n)) {
                out.push((i, i + n, Kind::Phone, if label { Confirmed } else { Suspected }));
            } else if let Some(n) = at(&PHONE_INTL, s).filter(|&n| free(n)) {
                if (8..=15).contains(&digits(&num[i..i + n])) {
                    out.push((i, i + n, Kind::Phone, if label { Confirmed } else { Suspected }));
                }
            } else if let Some(n) = at(&PHONE_US, s).filter(|&n| free(n)) {
                if !ctx.denies(&L_NOT_ACCOUNT) {
                    out.push((i, i + n, Kind::Phone, if label { Confirmed } else { Suspected }));
                }
            }

            if c.is_ascii_digit() {
                account(&num, i, s, &ctx, &at, &mut out);
            }
        }

        // ------------------------------------------------ 이메일
        let c = raw[i];
        let word = |c: char| c.is_ascii_alphanumeric();
        if word(c) && (i == 0 || !(word(raw[i - 1]) || matches!(raw[i - 1], '.' | '_' | '%' | '+' | '-'))) {
            let s = &raw_text[raw_at[i]..];
            if let Some(n) = at(&EMAIL, s) {
                if let Some((n, conf)) = email(&raw[i..i + n]) {
                    // git@host: 는 주소가 아니라 접속 이름이다
                    let git = raw[i..].starts_with(&['g', 'i', 't', '@']);
                    if !git {
                        out.push((i, i + n, Kind::Email, conf));
                    }
                }
            }
        }

        // ------------------------------------------------ API 키
        let key_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-');
        if (word(c) || c == '-') && (i == 0 || !key_char(raw[i - 1])) {
            let s = &raw_text[raw_at[i]..];
            if let Some(n) = at(&PEM, s) {
                out.push((i, i + n, Kind::ApiKey, Confirmed));
            } else if let Some(n) = at(&KEY_KNOWN, s) {
                if looks_random(&raw[i..i + n], 1) {
                    out.push((i, i + n, Kind::ApiKey, Confirmed));
                }
            } else if let Some(n) = at(&KEY_RUN, s) {
                let v = &raw[i..i + n];
                let from = i.saturating_sub(32);
                let near: String = raw[from..i].iter().collect();
                let labelled = KEY_LABEL.is_match(&near);
                if labelled && looks_random(v, 1) && !v.windows(3).any(|w| w == ['/', '/', 'w']) {
                    out.push((i, i + n, Kind::ApiKey, Confirmed));
                } else if n >= 32 && !v.contains(&'/') && !v.contains(&'.') && looks_random(v, 3) {
                    out.push((i, i + n, Kind::ApiKey, Suspected));
                }
            }
        }
    }
    out
}

fn account(
    num: &[char],
    i: usize,
    s: &str,
    ctx: &Context,
    at: &dyn Fn(&Regex, &str) -> Option<usize>,
    out: &mut Vec<Match>,
) {
    let label = ctx.has(&L_ACCOUNT, Some(&L_NOT_ACCOUNT));
    if label {
        if let Some(n) = at(&NUMBER_RUN, s).filter(|&n| number_ends(num, i + n)) {
            let d = digits(&num[i..i + n]);
            if (9..=16).contains(&d) && !DATE_FIRST.is_match(s) {
                out.push((i, i + n, Kind::Account, Confidence::Confirmed));
            }
        }
        return;
    }
    if ctx.denies(&L_NOT_ACCOUNT) || DATE_FIRST.is_match(s) {
        return;
    }
    // 이름표가 없으면 흔한 은행 형식(줄표로 나눈 3~4묶음, 숫자 11~14개)만 의심한다
    if let Some(n) = at(&NUMBER_GROUPS, s).filter(|&n| number_ends(num, i + n)) {
        let v: String = num[i..i + n].iter().filter(|c| **c != ' ').collect();
        let g: Vec<usize> = v.split('-').map(str::len).collect();
        let total: usize = g.iter().sum();
        if (11..=14).contains(&total)
            && (3..=4).contains(&g.len())
            && (3..=6).contains(&g[0])
            && g[1..].iter().any(|&x| x >= 4)
        {
            out.push((i, i + n, Kind::Account, Confidence::Suspected));
        }
    }
}

/// 앞이 숫자로 이어지지 않는 자리인가
fn number_starts(v: &[char], i: usize) -> bool {
    if i == 0 {
        return true;
    }
    let p = v[i - 1];
    if p.is_ascii_alphanumeric() || p == '+' || (p == '(' && v[i] != '+') {
        return false;
    }
    !(matches!(p, '-' | '.' | '/' | '_') && i >= 2 && v[i - 2].is_ascii_alphanumeric())
}

/// 뒤가 숫자로 이어지지 않는 자리인가
fn number_ends(v: &[char], e: usize) -> bool {
    match v.get(e) {
        None => true,
        Some(c) if c.is_ascii_alphanumeric() => false,
        Some('-' | '.' | '/' | '*') => !v.get(e + 1).is_some_and(|c| c.is_ascii_digit() || *c == '*'),
        Some(_) => true,
    }
}

fn rrn_checksum(d: &[u32]) -> bool {
    const W: [u32; 12] = [2, 3, 4, 5, 6, 7, 8, 9, 2, 3, 4, 5];
    let sum: u32 = d.iter().zip(W).map(|(a, b)| a * b).sum();
    let local = (11 - sum % 11) % 10;
    let foreign = (13 - sum % 11) % 10;
    d[12] == local || ((5..=8).contains(&d[6]) && d[12] == foreign)
}

fn luhn(d: &[u32]) -> bool {
    let sum: u32 = d
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &x)| if i % 2 == 1 { (x * 2) / 10 + (x * 2) % 10 } else { x })
        .sum();
    sum.is_multiple_of(10)
}

const MAIL_HOSTS: [&str; 10] =
    ["naver", "gmail", "daum", "hanmail", "kakao", "nate", "outlook", "hotmail", "icloud", "yahoo"];
const FILE_ENDS: [&str; 9] = ["png", "jpg", "jpeg", "webp", "svg", "gif", "js", "ts", "css"];
const TWO_PART: [&str; 6] = ["co", "or", "go", "ac", "ne", "com"];

/// 이메일로 볼 길이와 확신. 뒤에 붙은 다음 문장은 떼어 낸다.
fn email(v: &[char]) -> Option<(usize, Confidence)> {
    let at = v.iter().position(|&c| c == '@' || c == '[')?;
    // 도메인을 [이름, 구분자 뒤 이름, ...]으로 나누며 끝 위치를 기록한다
    let mut parts: Vec<(String, usize, bool)> = Vec::new();
    let mut cur = String::new();
    let mut loose = false; // 이 이름 앞의 점 둘레에 빈칸이나 쉼표가 있었는가
    let skip = if v[at] == '[' { at + 4 } else { at + 1 };
    for (k, &c) in v.iter().enumerate().skip(skip) {
        if c.is_ascii_alphanumeric() || c == '-' {
            cur.push(c.to_ascii_lowercase());
            continue;
        }
        if !cur.is_empty() {
            parts.push((std::mem::take(&mut cur), k, loose));
            loose = false;
        }
        loose |= c == ' ' || c == ',';
    }
    if !cur.is_empty() {
        parts.push((cur, v.len(), loose));
    }
    let known = |s: &str| MAIL_HOSTS.iter().any(|h| s.starts_with(h));
    let tld = |s: &str| (2..=12).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphabetic());
    let mut end = None;
    for (k, (name, e, loose)) in parts.iter().enumerate().skip(1) {
        // 점 둘레가 벌어졌으면 흔한 끝 이름일 때만 잇는다("a@b.com. Thanks" 방지)
        let common = ["com", "net", "org", "kr", "io", "co", "ai", "dev", "me"].contains(&name.as_str());
        if *loose && !(common && (k == 1 || (name == "kr" && TWO_PART.contains(&parts[k - 1].0.as_str())))) {
            break;
        }
        if tld(name) {
            end = Some((*e, k));
        }
    }
    match end {
        Some((_, k)) if FILE_ENDS.contains(&parts[k].0.as_str()) => None,
        Some((e, _)) => Some((e, Confidence::Confirmed)),
        // 점을 빠뜨리고 읽은 경우(navercom)
        None if parts.first().is_some_and(|p| known(&p.0)) => Some((parts[0].1, Confidence::Suspected)),
        None => None,
    }
}

/// 사람이 쓴 낱말이 아니라 무작위 글자처럼 보이는가. `level`이 높을수록 엄격하다.
fn looks_random(v: &[char], level: u8) -> bool {
    let has = |f: fn(&char) -> bool| v.iter().any(f);
    let (up, low, dig) =
        (has(char::is_ascii_uppercase), has(char::is_ascii_lowercase), has(char::is_ascii_digit));
    let mut seen: Vec<char> = v.to_vec();
    seen.sort_unstable();
    seen.dedup();
    let classes = up as u8 + low as u8 + dig as u8;
    match level {
        0 => dig || (up && low),
        1 => classes >= 2 && seen.len() >= 6,
        _ => classes == 3 && seen.len() >= 16 && !v.iter().all(|c| c.is_ascii_hexdigit() || *c == '-'),
    }
}

// ---------------------------------------------------------------- 고르기와 상자

fn resolve(mut new: Vec<Hit>, mut kept: Vec<Hit>) -> Vec<Hit> {
    let rank = |k: Kind| match k {
        Kind::ResidentId => 0,
        Kind::ApiKey => 1,
        Kind::Email => 2,
        Kind::Card => 3,
        Kind::Phone => 4,
        Kind::Account => 5,
    };
    // 확신, 길이(같은 종류), 종류 순서
    new.sort_by(|a, b| {
        b.confidence
            .cmp(&a.confidence)
            .then(rank(a.kind).cmp(&rank(b.kind)))
            .then(b.origin.len().cmp(&a.origin.len()))
    });
    for h in new {
        let clash: Vec<usize> = (0..kept.len())
            .filter(|&k| kept[k].origin.iter().any(|o| h.origin.contains(o)))
            .collect();
        if clash.is_empty() {
            kept.push(h);
        } else if h.origin.len() > clash.iter().map(|&k| kept[k].origin.len()).max().unwrap()
            && clash.iter().all(|&k| kept[k].origin.iter().all(|o| h.origin.contains(o)))
            && clash.iter().all(|&k| h.confidence >= kept[k].confidence)
        {
            // 새 후보가 기존 것을 통째로 품으면 넓은 쪽으로 바꾼다(덜 가리는 일이 없게)
            for &k in clash.iter().rev() {
                kept.remove(k);
            }
            kept.push(h);
        }
    }
    kept
}

fn to_finding(h: Hit, boxes: &[TextBox]) -> Finding {
    let mut sources: Vec<Source> = Vec::new();
    for (b, c) in h.origin {
        match sources.last_mut() {
            Some(s) if s.box_index == b && s.chars.end <= c => s.chars.end = c + 1,
            _ => sources.push(Source { box_index: b, chars: c..c + 1 }),
        }
    }
    let mut rects: Vec<Rect> = Vec::new();
    for s in &sources {
        let b = &boxes[s.box_index];
        let cr = b.char_rects();
        let mut r = cr[s.chars.clone()].iter().skip(1).fold(cr[s.chars.start], |a, r| a.union(r));
        // 글자 위치가 조금 어긋나도 끝 글자가 새지 않게 넓힌다
        let (px, py) = (0.22 * b.rect.h, 0.06 * b.rect.h);
        r = Rect::new((r.x - px).max(0.0), (r.y - py).max(0.0), r.w + 2.0 * px, r.h + 2.0 * py);
        match rects.last_mut() {
            Some(l) if l.overlap_y(&r) > 0.6 * l.h.min(r.h) && r.x - l.right() < b.rect.h => *l = l.union(&r),
            _ => rects.push(r),
        }
    }
    Finding { kind: h.kind, confidence: h.confidence, rects, sources }
}
