# Windows VM 안에서 도는 빌드. tools/local-build.sh 가 보내고 실행한다.
$ErrorActionPreference = "Stop"
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$env:CARGO_TARGET_DIR = "C:\build\target-capture"
Set-Location C:\build\capture\src-tauri
Remove-Item C:\build\target-capture\release\bundle -Recurse -Force -ErrorAction SilentlyContinue
$key = "C:\build\capture-updater.key"
# 압축에서 푼 파일은 커밋 시각을 갖는다. 직전 빌드보다 옛 시각이면 cargo가 건너뛰어 옛 실행 파일이 설치 파일에 담긴다
Get-ChildItem C:\build\capture -Recurse -File | ForEach-Object { $_.LastWriteTime = Get-Date }
try {
  $env:TAURI_SIGNING_PRIVATE_KEY = (Get-Content $key -Raw).Trim()
  $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ""
  cargo tauri build
  if ($LASTEXITCODE) { throw "build failed" }
} finally {
  Remove-Item $key -ErrorAction SilentlyContinue
}
$want = (Get-Content tauri.conf.json -Raw -Encoding UTF8 | ConvertFrom-Json).version
$got = (Get-Item C:\build\target-capture\release\modu-capture.exe).VersionInfo.ProductVersion
if ($got -ne $want) { throw "exe version $got != $want" }
Write-Host "exe version $got"
Write-Host "BUILD-OK"
