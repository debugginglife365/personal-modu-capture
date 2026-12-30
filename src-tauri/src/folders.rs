//! 저장 폴더와 히스토리 폴더. 바꾼 값은 설정 폴더의 folders.json에 둔다.

use std::{fs, path::{Path, PathBuf}};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::{s, R};

/// 고른 폴더 바로 아래에 두지 않는다. 정리할 때 사용자의 다른 파일을 건드리지 않기 위해서다.
const HISTORY_DIR: &str = "모두의 캡쳐 히스토리";

#[derive(Default, Serialize, Deserialize)]
struct Config {
    save: Option<PathBuf>,
    history: Option<PathBuf>,
    name: Option<String>,
    hotkeys: Option<std::collections::HashMap<String, String>>,
    full_all: Option<bool>,
    pick_all: Option<bool>,
}

fn config_path(app: &AppHandle) -> R<PathBuf> {
    let dir = app.path().app_config_dir().map_err(s)?;
    fs::create_dir_all(&dir).map_err(s)?;
    Ok(dir.join("folders.json"))
}

fn load(app: &AppHandle) -> Config {
    config_path(app).ok().and_then(|p| fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn save_dir(app: &AppHandle) -> R<PathBuf> {
    match load(app).save {
        Some(p) => Ok(p),
        None => Ok(app.path().picture_dir().map_err(s)?.join("모두의 캡쳐")),
    }
}

pub fn history_dir(app: &AppHandle) -> R<PathBuf> {
    match load(app).history {
        Some(p) => Ok(p),
        None => Ok(app.path().app_local_data_dir().map_err(s)?.join("history")),
    }
}

const DEFAULT_NAME: &str = "캡쳐_{time}";

/// 파일 이름 규칙: {date}는 2026-12-29, {time}은 101500으로 바꾼다.
pub fn file_stem(app: &AppHandle, now: &chrono::DateTime<chrono::Local>) -> String {
    let rule = load(app).name.unwrap_or_else(|| DEFAULT_NAME.into());
    let name = rule.replace("{date}", &now.format("%Y-%m-%d").to_string()).replace("{time}", &now.format("%H%M%S").to_string());
    // 파일 이름에 쓸 수 없는 글자를 바꾼다
    let clean: String = name.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c }).take(120).collect();
    let clean = clean.trim_matches(|c: char| c == '.' || c == ' ').to_string();
    if clean.is_empty() { "capture".into() } else { clean }
}

#[tauri::command]
pub fn name_rule(app: AppHandle) -> String {
    load(&app).name.unwrap_or_else(|| DEFAULT_NAME.into())
}

#[tauri::command]
pub fn set_name_rule(app: AppHandle, rule: String) -> R<()> {
    let mut config = load(&app);
    config.name = (!rule.trim().is_empty()).then_some(rule);
    fs::write(config_path(&app)?, serde_json::to_vec_pretty(&config).map_err(s)?).map_err(s)
}

/// 전역 단축키. 정한 적이 없으면 영역 캡처만 켠다.
pub fn hotkeys(app: &AppHandle) -> std::collections::HashMap<String, String> {
    load(app).hotkeys.unwrap_or_else(|| [("region".to_string(), "Ctrl+Shift+X".to_string())].into())
}

pub fn save_hotkeys(app: &AppHandle, keys: std::collections::HashMap<String, String>) -> R<()> {
    let mut config = load(app);
    config.hotkeys = Some(keys);
    fs::write(config_path(app)?, serde_json::to_vec_pretty(&config).map_err(s)?).map_err(s)
}

/// 모니터가 여러 대일 때 찍는 범위
#[derive(Serialize)]
pub struct Screens {
    /// 전체 캡처에 모든 모니터를 담는다(기본: 마우스가 있는 모니터)
    pub full_all: bool,
    /// 영역·창·스크롤 선택을 모든 모니터에서 한다(기본)
    pub pick_all: bool,
}

#[tauri::command]
pub fn screens(app: AppHandle) -> Screens {
    let c = load(&app);
    Screens { full_all: c.full_all.unwrap_or(false), pick_all: c.pick_all.unwrap_or(true) }
}

#[tauri::command]
pub fn set_screens(app: AppHandle, full_all: bool, pick_all: bool) -> R<()> {
    let mut config = load(&app);
    config.full_all = Some(full_all);
    config.pick_all = Some(pick_all);
    fs::write(config_path(&app)?, serde_json::to_vec_pretty(&config).map_err(s)?).map_err(s)
}

#[derive(Serialize)]
pub struct Folders {
    save: String,
    history: String,
}

#[tauri::command]
pub fn folders(app: AppHandle) -> R<Folders> {
    Ok(Folders { save: save_dir(&app)?.display().to_string(), history: history_dir(&app)?.display().to_string() })
}

#[tauri::command]
pub async fn folder_open(app: AppHandle, kind: String) -> R<()> {
    let dir = if kind == "history" { history_dir(&app)? } else { save_dir(&app)? };
    fs::create_dir_all(&dir).map_err(s)?;
    let program = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    std::process::Command::new(program).arg(dir).spawn().map_err(s)?;
    Ok(())
}

/// 다른 드라이브로도 옮길 수 있게, 이름 바꾸기가 안 되면 복사한 뒤 지운다.
fn move_file(from: &Path, to: &Path) -> R<()> {
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    fs::copy(from, to).map_err(s)?;
    fs::remove_file(from).map_err(s)
}

/// 취소하면 false. 히스토리 폴더를 바꾸면 보관한 캡처도 옮긴다.
#[tauri::command]
pub async fn folder_pick(app: AppHandle, kind: String) -> R<bool> {
    let Some(picked) = app.dialog().file().blocking_pick_folder() else { return Ok(false) };
    let picked = picked.into_path().map_err(s)?;
    let mut config = load(&app);
    if kind == "history" {
        let old = history_dir(&app)?;
        let new = if picked.file_name().is_some_and(|n| n == HISTORY_DIR) { picked } else { picked.join(HISTORY_DIR) };
        if new != old {
            fs::create_dir_all(&new).map_err(s)?;
            for entry in fs::read_dir(&old).into_iter().flatten().flatten() {
                let name = entry.file_name();
                if crate::history::is_item_file(&name.to_string_lossy()) {
                    move_file(&entry.path(), &new.join(&name))?;
                }
            }
        }
        config.history = Some(new);
    } else {
        config.save = Some(picked);
    }
    fs::write(config_path(&app)?, serde_json::to_vec_pretty(&config).map_err(s)?).map_err(s)?;
    Ok(true)
}
