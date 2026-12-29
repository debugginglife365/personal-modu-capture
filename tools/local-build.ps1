# Windows VM 안에서 도는 빌드. tools/local-build.sh 가 보내고 실행한다.
$ErrorActionPreference = "Stop"
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$env:CARGO_TARGET_DIR = "C:\build\target-capture"
Set-Location C:\build\capture\src-tauri
Remove-Item C:\build\target-capture\release\bundle -Recurse -Force -ErrorAction SilentlyContinue
$key = "C:\build\capture-updater.key"
try {
  $env:TAURI_SIGNING_PRIVATE_KEY = (Get-Content $key -Raw).Trim()
  $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ""
  cargo tauri build
  if ($LASTEXITCODE) { throw "build failed" }
} finally {
  Remove-Item $key -ErrorAction SilentlyContinue
}
Write-Host "BUILD-OK"
