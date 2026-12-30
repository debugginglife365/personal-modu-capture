//! GNOME Wayland 전역 단축키. 설정 변경은 아직 지원하지 않는다.
use std::{io::Write, path::PathBuf, time::Duration};

use ashpd::desktop::global_shortcuts::{BindShortcutsOptions, GlobalShortcuts, NewShortcut};
use futures_util::StreamExt;
use tauri::{AppHandle, Emitter, Manager};

use crate::{capture, folders, s, Shot, R};

const APP_ID: &str = "io.github.debugginglife365.ModuCapture";

pub fn active() -> bool {
    std::env::var("XDG_SESSION_TYPE").is_ok_and(|s| s.eq_ignore_ascii_case("wayland"))
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let result = tokio::runtime::Runtime::new().map_err(s).and_then(|rt| rt.block_on(run(&app)));
        *app.state::<Shot>().hotkey_ok.lock().unwrap() = false;
        let _ = app.emit("hotkeys-changed", ());
        if let Err(error) = result {
            eprintln!("Wayland 전역 단축키: {error}");
        }
    });
}

async fn run(app: &AppHandle) -> R<()> {
    let Some(combo) = folders::hotkeys(app).remove("region").filter(|s| !s.is_empty()) else { return Ok(()) };
    // 설치된 항목이 있으면 사용자의 파일을 덮어쓰지 않는다.
    let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share"))).ok_or("데이터 폴더 없음")?;
    let dir = data.join("applications");
    std::fs::create_dir_all(&dir).map_err(s)?;
    let entry = dir.join(format!("{APP_ID}.desktop"));
    match std::fs::OpenOptions::new().write(true).create_new(true).open(entry) {
        Ok(mut file) => {
            let exe = std::env::current_exe().map_err(s)?;
            let exe = exe.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"").replace('%', "%%");
            write!(file, "[Desktop Entry]\nType=Application\nName=모두의 캡쳐\nExec=\"{exe}\"\nNoDisplay=true\n").map_err(s)?;
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(s(e)),
    }
    ashpd::register_host_app(APP_ID.parse().map_err(s)?).await.map_err(s)?;
    let portal = GlobalShortcuts::new().await.map_err(s)?;
    let session = portal.create_session(Default::default()).await.map_err(s)?;
    let mut pressed = portal.receive_activated().await.map_err(s)?;
    let preferred = combo.replace("Ctrl", "CTRL").replace("Shift", "SHIFT").replace("Alt", "ALT");
    let preferred = if let Some((mods, key)) = preferred.rsplit_once('+') {
        if key.len() == 1 { format!("{mods}+{}", key.to_ascii_lowercase()) } else { preferred }
    } else { preferred };
    let shortcut = NewShortcut::new("region", "영역 캡처").preferred_trigger(preferred.as_str());
    let bound = portal.bind_shortcuts(&session, &[shortcut], None, BindShortcutsOptions::default()).await.map_err(s)?.response().map_err(s)?;
    if !bound.shortcuts().iter().any(|k| k.id() == "region") { return Err("영역 캡처 단축키 등록 실패".into()); }
    *app.state::<Shot>().hotkey_ok.lock().unwrap() = true;
    let _ = app.emit("hotkeys-changed", ());
    while let Some(event) = pressed.next().await {
        if event.shortcut_id() == "region" {
            capture(app, "region", 0);
        }
    }
    Ok(())
}
