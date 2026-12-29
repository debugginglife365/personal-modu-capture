use std::fmt;
use std::ops::Range;

/// 화면 픽셀 좌표의 네모. 왼쪽 위가 원점이다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn contains(&self, (x, y): (f32, f32)) -> bool {
        x >= self.x && x <= self.right() && y >= self.y && y <= self.bottom()
    }
    pub fn union(&self, o: &Rect) -> Rect {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Rect::new(x, y, self.right().max(o.right()) - x, self.bottom().max(o.bottom()) - y)
    }
    /// 두 구간이 겹치는 길이(가로)
    pub(crate) fn overlap_x(&self, o: &Rect) -> f32 {
        (self.right().min(o.right()) - self.x.max(o.x)).max(0.0)
    }
    /// 두 구간이 겹치는 길이(세로)
    pub(crate) fn overlap_y(&self, o: &Rect) -> f32 {
        (self.bottom().min(o.bottom()) - self.y.max(o.y)).max(0.0)
    }
}

/// OCR이 찾은 글자 묶음 하나(한 줄이거나 줄의 일부).
///
/// `Debug`는 글자를 찍지 않는다(로그에 개인정보가 남지 않게).
#[derive(Clone, Default, PartialEq)]
pub struct TextBox {
    pub text: String,
    pub rect: Rect,
    /// `text`의 글자(`char`) 하나마다의 상자. 모르면 비워 둔다(글자 폭으로 어림한다).
    pub chars: Vec<Rect>,
    /// 인식 신뢰도 0~1. 모르면 1.
    pub score: f32,
}

impl TextBox {
    pub fn new(text: impl Into<String>, rect: Rect) -> Self {
        Self { text: text.into(), rect, chars: Vec::new(), score: 1.0 }
    }

    /// 글자마다의 상자. `chars`가 글자 수와 다르면 한글 2, 영문·숫자 1의 폭으로 어림한다.
    pub fn char_rects(&self) -> Vec<Rect> {
        let n = self.text.chars().count();
        if self.chars.len() == n {
            return self.chars.clone();
        }
        let width = |c: char| if (c as u32) >= 0x1100 { 1.8 } else { 1.0 };
        let total: f32 = self.text.chars().map(width).sum::<f32>().max(1.0);
        let mut x = self.rect.x;
        self.text
            .chars()
            .map(|c| {
                let w = self.rect.w * width(c) / total;
                let r = Rect::new(x, self.rect.y, w, self.rect.h);
                x += w;
                r
            })
            .collect()
    }
}

impl fmt::Debug for TextBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TextBox")
            .field("char_count", &self.text.chars().count())
            .field("rect", &self.rect)
            .field("score", &self.score)
            .finish()
    }
}

/// 개인정보 종류
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    /// 주민등록번호, 외국인등록번호
    ResidentId,
    Phone,
    Account,
    Card,
    Email,
    ApiKey,
}

impl Kind {
    pub const ALL: [Kind; 6] =
        [Kind::ResidentId, Kind::Phone, Kind::Account, Kind::Card, Kind::Email, Kind::ApiKey];

    /// 화면이나 설정에 저장할 때 쓰는 고정 이름
    pub fn id(self) -> &'static str {
        match self {
            Kind::ResidentId => "resident_id",
            Kind::Phone => "phone",
            Kind::Account => "account",
            Kind::Card => "card",
            Kind::Email => "email",
            Kind::ApiKey => "api_key",
        }
    }
    pub fn label_ko(self) -> &'static str {
        match self {
            Kind::ResidentId => "주민등록번호",
            Kind::Phone => "전화번호",
            Kind::Account => "계좌번호",
            Kind::Card => "카드번호",
            Kind::Email => "이메일",
            Kind::ApiKey => "API 키",
        }
    }
    pub fn label_en(self) -> &'static str {
        match self {
            Kind::ResidentId => "Resident ID",
            Kind::Phone => "Phone",
            Kind::Account => "Bank account",
            Kind::Card => "Card",
            Kind::Email => "Email",
            Kind::ApiKey => "API key",
        }
    }
}

/// 얼마나 분명한가
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Confidence {
    /// 모양은 맞지만 이름표나 검증 숫자로 확인되지 않음
    Suspected,
    /// 형식·검증 숫자·이름표 중 충분한 근거가 있음
    Confirmed,
}

/// 찾은 글자가 입력의 어디에 있는지
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// 입력 목록에서의 순서
    pub box_index: usize,
    /// 그 `text`에서의 글자(`char`) 범위
    pub chars: Range<usize>,
}

/// 가릴 것 하나. 줄이 나뉘었으면 상자가 여러 개다. 원문은 담지 않는다.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub kind: Kind,
    pub confidence: Confidence,
    pub rects: Vec<Rect>,
    pub sources: Vec<Source>,
}
