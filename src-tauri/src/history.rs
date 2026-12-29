//! 캡처 히스토리. 항목 하나는 원본(.base.png), 주석(.json), 내보낸 모습(.png) 세 파일이다.
//! 지우면 trash/로 옮겨 Ctrl+Z로 되살릴 수 있고, 앱을 켤 때 비운다.

use std::{fs, path::PathBuf, time::SystemTime};

use serde::Serialize;
use tauri::AppHandle;

use crate::{body, s, R};

const PARTS: [(&str, &str); 3] = [("base", "base.png"), ("shapes", "json"), ("image", "png")];

fn root(app: &AppHandle) -> R<PathBuf> {
    let dir = crate::folders::history_dir(app)?;
    fs::create_dir_all(dir.join("trash")).map_err(s)?;
    Ok(dir)
}

/// 파일 이름에 쓰므로 숫자만 받는다.
fn check(id: &str) -> R<()> {
    if id.is_empty() || id.len() > 20 || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err("잘못된 항목".into());
    }
    Ok(())
}

/// 우리가 만든 파일인가. 폴더를 사용자가 고를 수 있어, 이 모양이 아니면 옮기거나 지우지 않는다.
pub fn is_item_file(name: &str) -> bool {
    name.split_once('.').is_some_and(|(id, ext)| {
        id.len() == 13 && check(id).is_ok() && (PARTS.iter().any(|p| p.1 == ext) || ext == "tmp" || ext.ends_with(".tmp"))
    })
}

fn ext(part: &str) -> R<&'static str> {
    PARTS.iter().find(|p| p.0 == part).map(|p| p.1).ok_or_else(|| "잘못된 항목".into())
}

fn header<'a>(req: &'a tauri::ipc::Request, name: &str) -> R<&'a str> {
    req.headers().get(name).and_then(|v| v.to_str().ok()).ok_or_else(|| "잘못된 요청".into())
}

#[tauri::command]
pub async fn history_put(app: AppHandle, request: tauri::ipc::Request<'_>) -> R<()> {
    let id = header(&request, "id")?.to_string();
    check(&id)?;
    let path = root(&app)?.join(format!("{id}.{}", ext(header(&request, "part")?)?));
    // 쓰다가 꺼져도 깨진 파일이 남지 않게 임시 파일에 쓰고 바꾼다
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, body(&request)?).map_err(s)?;
    fs::rename(tmp, path).map_err(s)
}

#[tauri::command]
pub async fn history_get(app: AppHandle, id: String, part: String) -> R<tauri::ipc::Response> {
    check(&id)?;
    let path = root(&app)?.join(format!("{id}.{}", ext(&part)?));
    Ok(tauri::ipc::Response::new(fs::read(path).map_err(s)?))
}

#[derive(Serialize)]
pub struct Item {
    id: String,
}

/// 최신 것부터.
#[tauri::command]
pub async fn history_list(app: AppHandle) -> R<Vec<Item>> {
    let mut ids: Vec<String> = fs::read_dir(root(&app)?)
        .map_err(s)?
        .filter_map(|e| e.ok()?.file_name().into_string().ok()?.strip_suffix(".base.png").map(String::from))
        .filter(|id| check(id).is_ok())
        .collect();
    ids.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| b.cmp(a)));
    Ok(ids.into_iter().map(|id| Item { id }).collect())
}

fn move_items(from: PathBuf, to: PathBuf, ids: &[String]) -> R<()> {
    for id in ids {
        check(id)?;
        for (_, ext) in PARTS {
            let name = format!("{id}.{ext}");
            if from.join(&name).exists() {
                fs::rename(from.join(&name), to.join(&name)).map_err(s)?;
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn history_delete(app: AppHandle, ids: Vec<String>) -> R<()> {
    let dir = root(&app)?;
    move_items(dir.clone(), dir.join("trash"), &ids)
}

#[tauri::command]
pub async fn history_restore(app: AppHandle, ids: Vec<String>) -> R<()> {
    let dir = root(&app)?;
    move_items(dir.join("trash"), dir, &ids)
}

/// days일보다 오래된 것을 완전히 지운다. 0이면 전부.
#[tauri::command]
pub async fn history_prune(app: AppHandle, days: u64) -> R<()> {
    let dir = root(&app)?;
    let _ = fs::remove_dir_all(dir.join("trash"));
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_err(s)?.as_millis();
    for entry in fs::read_dir(&dir).map_err(s)?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !is_item_file(&name) {
            continue;
        }
        let Some(id) = name.split('.').next().and_then(|v| v.parse::<u128>().ok()) else { continue };
        if days == 0 || now.saturating_sub(id) > u128::from(days) * 86_400_000 {
            fs::remove_file(entry.path()).map_err(s)?;
        }
    }
    Ok(())
}
