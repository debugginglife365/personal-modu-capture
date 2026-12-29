#!/usr/bin/env bash
# Linux 후보 OCR 파일을 공식 출처에서 받아 해시를 확인한다. Windows와 macOS에는 필요 없다.
# 사용: scripts/fetch-linux-ocr.sh [받을 폴더]   (기본 ~/.cache/modu-capture-ocr)
set -euo pipefail
OUT=${1:-$HOME/.cache/modu-capture-ocr}
HF=https://huggingface.co/PaddlePaddle
DET=PP-OCRv5_mobile_det_onnx/resolve/e6f4fa85f00e168c862bc462aebca69eef9b3d3d
REC=korean_PP-OCRv5_mobile_rec_onnx/resolve/5c6f574b8e2230adf4287b33e736d71b9fabd28e
ORT=1.32.0
mkdir -p "$OUT"; cd "$OUT"
get() { # 이름 해시 주소
  if [ -f "$1" ] && echo "$2  $1" | sha256sum -c --status; then echo "있음: $1"; return; fi
  curl -fL --retry 3 --no-progress-meter -o "$1.part" "$3"
  echo "$2  $1.part" | sha256sum -c --status || { rm -f "$1.part"; echo "해시가 다름: $1" >&2; exit 1; }
  mv "$1.part" "$1"; echo "받음: $1"
}
get det.onnx a431985659dc921974177a95adcfbb90fd9e51989a5e04d70d0b75f597b6e61d "$HF/$DET/inference.onnx"
get rec.onnx 92f0b7785e64fc9090106a241cf4c1eb97472824558272751b88a2a4476d3a08 "$HF/$REC/inference.onnx"
get rec.yml f757fa1c40e99edcf27e9cce879b93eb2a51fa46f5ef39095689b8c37dd75998 "$HF/$REC/inference.yml"
get ort.tgz bb169b7e374731730d2ae406fb39de7be4b315f413a9132efe896261c31bb503 \
  "https://github.com/microsoft/onnxruntime/releases/download/v$ORT/onnxruntime-linux-x64-$ORT.tgz"
tar xzf ort.tgz --strip-components=2 "onnxruntime-linux-x64-$ORT/lib/libonnxruntime.so.$ORT"
mv "libonnxruntime.so.$ORT" libonnxruntime.so
