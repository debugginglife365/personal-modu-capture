#!/bin/sh
# 0단계 시험판을 빌드해 항목을 차례로 실행한다. 데스크톱 화면의 터미널에서 실행해야 한다.
cd "$(dirname "$0")" || exit 1
PATH="$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"
cargo build --release -q || exit 1
for c in info capture hotkey record click scroll; do
  printf '\n== %s (Enter를 누르면 시작)' "$c"; read -r _
  ./target/release/probe "$c"
done 2>&1 | tee result.txt
