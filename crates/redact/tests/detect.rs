//! 인식 규칙 시험. 번호는 모두 지어낸 것이고, 열쇠 모양 글자는 실행 중에 만든다.

use modu_redact::{detect, Confidence, Finding, Kind, Rect, TextBox};

const H: f32 = 20.0;

/// 글자 폭 10, 높이 20인 상자
fn tb(text: &str, x: f32, y: f32) -> TextBox {
    let w = text.chars().map(|c| if (c as u32) >= 0x1100 { 18.0 } else { 10.0 }).sum();
    TextBox::new(text, Rect::new(x, y, w, H))
}
fn one(text: &str) -> Vec<Finding> {
    detect(&[tb(text, 0.0, 0.0)])
}
fn found(boxes: &[TextBox]) -> Vec<(Kind, String)> {
    detect(boxes)
        .iter()
        .map(|f| {
            let t = f.sources.iter().map(|s| {
                boxes[s.box_index].text.chars().skip(s.chars.start).take(s.chars.len()).collect::<String>()
            });
            (f.kind, t.collect::<Vec<_>>().join("|"))
        })
        .collect()
}
#[track_caller]
fn check(text: &str, kind: Kind, value: &str) {
    assert_eq!(found(&[tb(text, 0.0, 0.0)]), [(kind, value.to_string())], "입력: {text}");
}
#[track_caller]
fn clean(text: &str) {
    assert_eq!(found(&[tb(text, 0.0, 0.0)]), [], "입력: {text}");
}

#[test]
fn resident_id() {
    check("주민번호: 900101-1234567 입니다", Kind::ResidentId, "900101-1234567");
    check("900101 - 1234567", Kind::ResidentId, "900101 - 1234567");
    check("9OO1O1-l234567", Kind::ResidentId, "9OO1O1-l234567");
    check("９００１０１－１２３４５６７", Kind::ResidentId, "９００１０１－１２３４５６７");
    check("외국인등록번호 900101-5234567", Kind::ResidentId, "900101-5234567");
    check("900101-1******", Kind::ResidentId, "900101-1******");
    check("주민등록번호 9001011234567", Kind::ResidentId, "9001011234567");
    clean("법인등록번호 110111-1234567");
    clean("991399-1234567");
}

#[test]
fn phone() {
    for p in [
        "010-1234-5678", "010 1234 5678", "010.1234.5678", "01012345678", "011-234-5678", "+82 10-1234-5678",
        "+82-10-1234-5678", "+82 (0)10-1234-5678", "(02) 123-4567", "02-1234-5678", "031-123-4567", "070-1234-5678",
        "0507-1234-5678", "1588-1234", "+1 415-555-0134", "+82.10.1234.1234", "+82,10,1234,1234", "010,1234,5678",
    ] {
        check(&format!("연락처 {p}"), Kind::Phone, p);
        check(p, Kind::Phone, p);
    }
    check("010-1234-5678로 전화 주세요", Kind::Phone, "010-1234-5678");
}

#[test]
fn account() {
    check("국민은행 123456-78-901234 홍길동", Kind::Account, "123456-78-901234");
    check("입금계좌: 1002-123-456789", Kind::Account, "1002-123-456789");
    check("신한 110123456789", Kind::Account, "110123456789");
    assert_eq!(one("신한은행 110-123-456789")[0].confidence, Confidence::Confirmed);
    assert_eq!(one("110-123-456789")[0].confidence, Confidence::Suspected);
    clean("사업자등록번호 123-45-67890");
    clean("주문번호 110-123-456789");
    clean("110123456789");
}

#[test]
fn card() {
    // 결제 업체가 공개한 시험용 번호
    check("4242 4242 4242 4242", Kind::Card, "4242 4242 4242 4242");
    check("카드 5555-5555-5555-4444 결제", Kind::Card, "5555-5555-5555-4444");
    check("3782-822463-10005", Kind::Card, "3782-822463-10005");
    assert_eq!(one("4242-4242-4242-4242")[0].confidence, Confidence::Confirmed);
    assert_eq!(one("4242-4242-4242-4243")[0].confidence, Confidence::Suspected);
    clean("송장번호 4242-4242-4242");
}

#[test]
fn email() {
    check("메일은 hong.gil+a@example.co.kr 입니다", Kind::Email, "hong.gil+a@example.co.kr");
    check("hong@naver.com으로 보내세요", Kind::Email, "hong@naver.com");
    check("a_b@example.com. Thanks", Kind::Email, "a_b@example.com");
    check("hong @ naver. com", Kind::Email, "hong @ naver. com");
    check("hong@navercom", Kind::Email, "hong@navercom");
    clean("icon@2x.png");
    clean("git@github.com:owner/repo.git");
    clean("react@18.2.0");
    clean("@hong 확인 부탁");
}

/// 무작위처럼 보이는 글자
fn junk(n: usize) -> String {
    let set: Vec<char> = "aB3dE5gH7jK9mN2pQ4rS6tU8vW1xY0z".chars().collect();
    (0..n).map(|i| set[(i * 7 + i / 5) % set.len()]).collect()
}

#[test]
fn api_key() {
    for (p, n) in [("sk-proj-", 40), ("sk-ant-api03-", 60), ("ghp_", 36), ("AIza", 35), ("xoxb-", 40), ("hf_", 34), ("sk_live_", 24)] {
        let k = format!("{p}{}", junk(n));
        check(&format!("key {k}"), Kind::ApiKey, &k);
        check(&format!("OPENAI_API_KEY=\"{k}\""), Kind::ApiKey, &k);
    }
    let k = format!("AKIA{}", "Q3R7T5W2Y9P4K6M8");
    check(&k, Kind::ApiKey, &k);
    let k = junk(32);
    check(&format!("API 키: {k}"), Kind::ApiKey, &k);
    clean("3f2504e0-4f89-41d3-9a0c-0305e82c3301");
    clean("commit 9fceb02d0ae598e95dc970b74767f19372d61af8");
    clean("https://example.com/articles/how-to-build-a-screen-capture-app-2026");
    clean("access_token_expiration_seconds");
}

#[test]
fn ordinary_numbers_are_left_alone() {
    for t in [
        "2026-12-29 14:30:55", "합계 1,234,567원", "192.168.100.200", "v1.24.3-beta.2", "ISBN 978-89-1234-567-8",
        "좌표 37.5665, 126.9780", "1735432200123", "20261229-0012345", "운송장 1234-5678-9012", "모델 SM-S931N 256GB",
        "2,026.12", "100-200", "12:30~13:30", "우편번호 14500",
    ] {
        clean(t);
    }
}

#[test]
fn label_in_table_header_and_far_left() {
    let b = [tb("이름", 0.0, 0.0), tb("계좌", 200.0, 0.0), tb("홍길동", 0.0, 40.0), tb("110123456789", 200.0, 40.0),
        tb("김철수", 0.0, 80.0), tb("110987654321", 200.0, 80.0)];
    assert_eq!(found(&b), [(Kind::Account, "110123456789".into()), (Kind::Account, "110987654321".into())]);
    let b = [tb("계좌번호", 0.0, 0.0), tb("110123456789", 300.0, 0.0)];
    assert_eq!(found(&b), [(Kind::Account, "110123456789".into())]);
}

#[test]
fn split_boxes_on_one_row() {
    let b = [tb("010-1234", 0.0, 0.0), tb("-5678", 84.0, 1.0)];
    let f = detect(&b);
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].rects.len(), 1);
    // 멀리 떨어진 숫자는 한 값으로 잇지 않는다
    assert!(detect(&[tb("010-1234", 0.0, 0.0), tb("5678", 400.0, 0.0)]).is_empty());
}

#[test]
fn wrapped_lines() {
    let two = |a: &str, b: &str| found(&[tb(a, 0.0, 0.0), tb(b, 0.0, 28.0)]);
    assert_eq!(two("전화는 010-1234-", "5678 입니다"), [(Kind::Phone, "010-1234-|5678".into())]);
    assert_eq!(two("연락처 010-12", "34-5678"), [(Kind::Phone, "010-12|34-5678".into())]);
    assert_eq!(two("주민번호 900101-12", "34567 확인"), [(Kind::ResidentId, "900101-12|34567".into())]);
    assert_eq!(two("4242-4242-", "4242-4242"), [(Kind::Card, "4242-4242-|4242-4242".into())]);
    assert_eq!(two("입금 계좌 110-123-", "456789"), [(Kind::Account, "110-123-|456789".into())]);
    assert_eq!(two("메일 hong.gildong@", "example.com"), [(Kind::Email, "hong.gildong@|example.com".into())]);
    let k = format!("sk-proj-{}", junk(60));
    assert_eq!(two(&k[..40], &k[40..]), [(Kind::ApiKey, format!("{}|{}", &k[..40], &k[40..]))]);
    let f = detect(&[tb("010-1234-", 0.0, 0.0), tb("5678", 0.0, 28.0)]);
    assert_eq!(f[0].rects.len(), 2);
}

#[test]
fn neighbours_below_are_not_joined() {
    let two = |a: &str, b: &str| found(&[tb(a, 0.0, 0.0), tb(b, 0.0, 28.0)]);
    assert_eq!(two("010-1234-5678", "1234"), [(Kind::Phone, "010-1234-5678".into())]);
    assert_eq!(two("문의", "hong@example.com"), [(Kind::Email, "hong@example.com".into())]);
    assert_eq!(two("hong@example.com", "감사합니다"), [(Kind::Email, "hong@example.com".into())]);
    assert_eq!(two("1234", "5678"), []);
}

#[test]
fn rects_cover_only_the_value() {
    let f = one("전화 010-1234-5678 끝");
    let r = f[0].rects[0];
    assert!(r.x > 25.0 && r.x < 46.0 && r.right() > 176.0 && r.right() < 196.0, "{r:?}");
}

#[test]
fn debug_does_not_leak_text() {
    let b = tb("900101-1234567", 0.0, 0.0);
    assert!(!format!("{b:?} {:?}", detect(std::slice::from_ref(&b))).contains("1234567"));
}
