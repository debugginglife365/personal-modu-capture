<div align="center">

<img src="assets/capture.png" alt="" width="96">

# 모두의 캡쳐

화면을 캡처하고 한국어 개인정보를 기기 안에서 가려 줍니다. 자동 가림은 빠뜨릴 수 있어 확인이 필요합니다.

<sub>개발 중인 시험판입니다. 지금은 Windows 설치 파일만 있습니다.</sub>

<a href="https://github.com/debugginglife365/personal-modu-capture/releases/latest"><img src="assets/btn-win.svg" alt="Windows 다운로드" height="36"></a> <a href="https://modu.life-debugging.com"><img src="assets/btn-site.svg" alt="다운로드 사이트" height="36"></a>

</div>

## 지금 되는 것
- 스크롤 캡처, 히스토리(자동 보관, 가리기 전 원본 포함), 핀 창, 저장 폴더·파일 이름 설정
- 블러, 지우기, 강조, 반전, 돋보기, 자, 색 추출, 스티커, 보정, 배경 꾸미기, 합치기
- 글 상자 이동·수정, 글자 크기·굵게·기울임·밑줄·취소선, 테두리 조절 자르기
- 자유 캔버스(여러 캡처 배치·크기 조절)
- 사용자 색상, 모든 단축키 변경
- 영역·창·전체 화면 캡처, 지연 캡처, `Ctrl+Shift+X`
- 화살표, 도형, 펜, 형광펜, 글자, 번호, 모자이크, 검정 가림, 자르기
- 자동 가림: 전화, 주민등록번호, 계좌, 카드, 이메일, API 키(빠뜨릴 수 있으니 확인 필요)
- 글자 복사, QR·바코드 읽기, 복사·저장, 한·영, 라이트·다크, 자동 업데이트

앱은 켤 때 GitHub에서 새 버전이 있는지 확인한다. 캡처한 그림은 밖으로 보내지 않는다.

## 개발

`src-tauri/`(Rust), `ui/`(웹 화면), `crates/redact/`(인식 엔진). Windows 설치 파일은 로컬 VM에서 빌드한다.

```sh
buildq run --name "모두의 캡쳐" --kind vm -- tools/local-build.sh --publish
```

MIT. `ui/`의 Pretendard 글꼴은 SIL OFL(`ui/Pretendard-LICENSE.txt`)이다.
