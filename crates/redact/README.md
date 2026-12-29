# modu-redact

모두의 캡쳐 엔진. 개인정보 인식, 한·영 OCR, QR·바코드 읽기. 모두 기기 안에서만 돈다.

## 앱에서 부르기

```rust
use modu_redact::{detect, ocr};

let engine = ocr::open(&ocr::OcrOptions::default())?; // 한 번 열어 두고 쓴다
let boxes = engine.recognize(&rgb_image)?;            // 화면 스레드에서 부르지 않는다
let findings = detect(&boxes);                        // 가릴 상자, 종류, 확신
```

QR·바코드는 `modu_redact::code` 모듈을 쓴다.

## OCR

| OS | 엔진 | 필요한 것 |
|---|---|---|
| Windows | Windows.Media.Ocr | 한국어 OCR 언어 기능. 없으면 `OcrError::LanguageMissing`, `install_command()`가 설치 명령을 준다 |
| macOS | Vision | 없음 |
| Ubuntu | PaddleOCR + ONNX Runtime (후보) | `scripts/fetch-linux-ocr.sh`로 파일 받기 |

모델 파일은 git에 넣지 않는다. Ubuntu 후보 엔진의 모델·런타임 라이선스는 배포에 넣기 전에 공식 출처에서 다시 확인한다.

## 측정

```sh
cargo build --release --example redact_eval
./target/release/examples/redact_eval --mode image --out result.md
./target/release/examples/redact_eval --mode text
```

Windows VM에서는 `--check`로 OCR을 열 수 있는지 먼저 본다(종료 코드 3 = 언어 없음).
글꼴은 `--font C:\Windows\Fonts\malgun.ttf`처럼 지정한다. 시험 값은 모두 지어낸 것이다.
