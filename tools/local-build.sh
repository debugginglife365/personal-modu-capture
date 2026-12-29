#!/usr/bin/env bash
# 커밋된 HEAD를 Windows VM에서 빌드해 ~/tmp/modu-capture-build/ 에 설치 파일을 둔다.
# --publish 를 주면 태그를 밀고 GitHub 릴리스(Latest)를 만든다.
# 실행: buildq run --name "모두의 캡쳐" --kind vm -- tools/local-build.sh
set -euo pipefail
REPO=$(cd "$(dirname "$0")/.." && pwd); WINVM=$HOME/projects/personal/windows-vm/winvm
VER=$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["version"])' "$REPO/src-tauri/tauri.conf.json")
OUT=$HOME/tmp/modu-capture-build/v$VER; mkdir -p "$OUT"
GHREPO=debugginglife365/personal-modu-capture; KEY=$HOME/.config/modu-capture/updater.key; EXE=ModuCapture-setup-$VER.exe
[ -s "$KEY" ] || { echo "업데이트 서명 키가 없습니다: $KEY" >&2; exit 1; }
if [ "${1:-}" = --publish ]; then
  ! gh release view "v$VER" --repo "$GHREPO" >/dev/null 2>&1 || { echo "이미 있는 릴리스: v$VER" >&2; exit 1; }
  [ -z "$(git -C "$REPO" status --porcelain --untracked-files=no)" ] || { echo "커밋 안 된 변경이 있습니다" >&2; exit 1; }
fi
SSHOPT=(-i "$HOME/.ssh/id_winvm" -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR -P 22022)
export WINVM_TOKEN=modu-capture
"$WINVM" claim "모두의 캡쳐 빌드" 25
trap '"$WINVM" stop || true' EXIT
"$WINVM" bstart; "$WINVM" wait
git -C "$REPO" archive --format=tar.gz -o "$OUT/src.tgz" HEAD
"$WINVM" ssh 'powershell -NoProfile -Command "Remove-Item C:\build\capture -Recurse -Force -ErrorAction SilentlyContinue; New-Item -ItemType Directory -Force C:\build\capture | Out-Null"'
scp "${SSHOPT[@]}" "$OUT/src.tgz" tester@127.0.0.1:/C:/build/capture-src.tgz
scp "${SSHOPT[@]}" "$KEY" tester@127.0.0.1:/C:/build/capture-updater.key >/dev/null
"$WINVM" ssh 'cd /d C:\build && tar -xzf capture-src.tgz -C capture && del capture-src.tgz'
"$WINVM" ssh 'powershell -NoProfile -ExecutionPolicy Bypass -File C:\build\capture\tools\local-build.ps1' 2>&1 | tee "$OUT/build.log" | tail -n 30
grep -q BUILD-OK "$OUT/build.log"
scp "${SSHOPT[@]}" 'tester@127.0.0.1:C:/build/target-capture/release/bundle/nsis/*-setup.exe' "$OUT/$EXE"
scp "${SSHOPT[@]}" 'tester@127.0.0.1:C:/build/target-capture/release/bundle/nsis/*-setup.exe.sig' "$OUT/$EXE.sig"
NOTES=$(awk -v h="## $VER" '$0==h{f=1;next} /^## /{f=0} f' "$REPO/CHANGELOG.md")
python3 - "$OUT" "$VER" "$GHREPO" "$EXE" "$NOTES" <<'PY'
import json,sys,datetime
out,ver,repo,exe,notes=sys.argv[1:]
json.dump({"version":ver,"notes":notes.strip(),"pub_date":datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
 "platforms":{"windows-x86_64":{"signature":open(f"{out}/{exe}.sig").read(),"url":f"https://github.com/{repo}/releases/download/v{ver}/{exe}"}}},
 open(out+"/latest.json","w"),ensure_ascii=False,indent=2)
PY
"$WINVM" ssh 'type C:\build\capture\src-tauri\Cargo.lock' > "$OUT/Cargo.lock"
ls -l "$OUT"
if [ "${1:-}" = --publish ]; then
  git -C "$REPO" tag "v$VER" && git -C "$REPO" push -q origin HEAD "v$VER"
  gh release create "v$VER" --repo "$GHREPO" --latest --title "모두의 캡쳐 $VER" --notes "$NOTES" "$OUT/$EXE" "$OUT/$EXE.sig" "$OUT/latest.json" "$REPO/THIRD_PARTY_NOTICES.txt"
fi
