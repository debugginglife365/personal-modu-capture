# 모두의 캡쳐

Windows, macOS, Ubuntu를 위한 오픈소스 화면 캡처·녹화 앱. 한국어 개인정보를 기기 안에서 가려 준다.

**Windows:** [최신 릴리스](https://github.com/debugginglife365/personal-modu-capture/releases/latest) · **Mac(Apple Silicon):** [Mac 릴리스](https://github.com/debugginglife365/personal-modu-capture/releases?q=Mac&expanded=true) (Mac 코드는 [mac 브랜치](https://github.com/debugginglife365/personal-modu-capture/tree/mac))

## 지금 되는 것
- 여러 모니터 캡처(어느 모니터에서든 선택, 전체 캡처에 모두 담기)
- [모두의 PDF](https://github.com/debugginglife365/personal-modu-pdf)로 보내기(새 PDF, 열린 PDF에 추가)
- 스크롤 캡처, 히스토리(자동 보관, 가리기 전 원본 포함), 핀 창, 저장 폴더·파일 이름 설정
- 블러, 지우기, 강조, 반전, 돋보기, 자, 색 추출, 스티커, 보정, 배경 꾸미기, 합치기
- 글 상자 이동·수정, 글자 크기·굵게·기울임·밑줄·취소선, 테두리 조절 자르기
- 자유 캔버스(여러 캡처 배치·크기 조절)
- 사용자 색상, 모든 단축키 변경
- 영역·창·전체 화면 캡처, 지연 캡처, `Ctrl+Shift+X`
- 화살표, 도형, 펜, 형광펜, 글자, 번호, 모자이크, 검정 가림, 자르기
- 자동 가림: 전화, 주민등록번호, 계좌, 카드, 이메일, API 키(빠뜨릴 수 있으니 확인 필요)
- 글자 복사, QR·바코드 읽기, 복사·저장(캡처 직후 자동 복사, 설정에서 끄기), 한·영, 라이트·다크, 자동 업데이트

앱은 켤 때 GitHub에서 새 버전이 있는지 확인한다. 캡처한 그림은 밖으로 보내지 않는다.

## 개발

`src-tauri/`(Rust), `ui/`(웹 화면), `crates/redact/`(인식 엔진). Windows 설치 파일은 로컬 VM에서 빌드한다.

```sh
buildq run --name "모두의 캡쳐" --kind vm -- tools/local-build.sh --publish
```

MIT. `ui/`의 Pretendard 글꼴은 SIL OFL(`ui/Pretendard-LICENSE.txt`)이다.
