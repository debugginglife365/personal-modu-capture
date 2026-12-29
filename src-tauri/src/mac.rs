//! macOS 전용: 선택과 촬영은 시스템 도구(screencapture)에 맡긴다. 십자선·창 선택·Retina·여러 모니터를 OS가 처리한다.
use std::process::Command;

use image::RgbaImage;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGPreflightScreenCaptureAccess() -> bool;
    fn CGRequestScreenCaptureAccess() -> bool;
}

pub fn ensure_permission() -> Result<(), String> {
    // SAFETY: 인자 없는 시스템 조회·요청
    if unsafe { CGPreflightScreenCaptureAccess() || CGRequestScreenCaptureAccess() } {
        return Ok(());
    }
    Err("화면 기록 권한이 필요합니다. 시스템 설정 → 개인정보 보호 및 보안 → 화면 및 시스템 오디오 녹음에서 '모두의 캡쳐'를 켠 뒤 앱을 다시 켜세요.".into())
}

/// 사용자가 Esc로 취소하면 None.
pub fn shoot(args: &[&str]) -> Result<Option<RgbaImage>, String> {
    let path = std::env::temp_dir().join(format!("modu-capture-{}.png", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let status = Command::new("/usr/sbin/screencapture")
        .args(["-x", "-tpng"])
        .args(args)
        .arg(&path)
        .status()
        .map_err(|e| e.to_string())?;
    if !path.exists() {
        return if args.contains(&"-i") || status.success() { Ok(None) } else { Err("캡처 실패".into()) };
    }
    let img = image::open(&path).map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&path);
    Ok(Some(img?.to_rgba8()))
}
