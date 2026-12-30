//! 모두의 PDF로 보내기. 켜져 있으면 그 창의 수신함에 요청을 두고, 아니면 실행하면서 넘긴다.
//! 받는 쪽은 모두의 PDF `src-tauri/src/bridge.rs`.

use tauri::AppHandle;

use crate::{body, R};

/// 캡쳐를 받을 수 있는 첫 버전
#[cfg(windows)]
const MIN: (u32, u32, u32) = (0, 2, 14);

/// 실패하면 화면이 번역할 수 있는 "nopdf"·"oldpdf"를 돌려준다. 켜져 있던 창에 보냈으면 "sent", 새로 실행했으면 "launched".
#[tauri::command]
pub async fn send_pdf(app: AppHandle, request: tauri::ipc::Request<'_>) -> R<&'static str> {
    let add = request.headers().get("mode").is_some_and(|m| m.as_bytes() == b"add");
    send(&app, &body(&request)?, add)
}

#[cfg(not(windows))]
fn send(_: &AppHandle, _: &[u8], _: bool) -> R<&'static str> {
    Err("nopdf".into())
}

#[cfg(windows)]
fn send(app: &AppHandle, png: &[u8], add: bool) -> R<&'static str> {
    use std::{fs, path::PathBuf, time::{Duration, SystemTime, UNIX_EPOCH}};
    use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;

    use crate::s;

    let installed = |name: &str| registry(name).ok_or_else(|| "nopdf".to_string());
    let exe = PathBuf::from(installed("InstallLocation")?.trim_matches('"')).join("modupdf.exe");
    if !exe.is_file() {
        return Err("nopdf".into());
    }
    let version = installed("DisplayVersion")?;
    let mut parts = version.split('.').map(|n| n.parse::<u32>().unwrap_or(0));
    let mut next = || parts.next().unwrap_or(0);
    if (next(), next(), next()) < MIN {
        return Err("oldpdf".into());
    }

    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("no LOCALAPPDATA")?).join("ModuBridge").join("pdf");
    let files = root.join("files");
    fs::create_dir_all(&files).map_err(s)?;
    // 받는 쪽이 읽고 지우지만, 실패해 남은 것은 하루 뒤에 지운다
    for e in fs::read_dir(&files).into_iter().flatten().flatten() {
        let old = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| SystemTime::now().duration_since(t).ok());
        if old.is_some_and(|d| d > Duration::from_secs(86_400)) {
            let _ = fs::remove_file(e.path());
        }
    }
    let stem = crate::folders::file_stem(app, &chrono::Local::now());
    let mut file = files.join(format!("{stem}.png"));
    let mut n = 2;
    while file.exists() {
        file = files.join(format!("{stem}_{n}.png"));
        n += 1;
    }
    fs::write(&file, png).map_err(s)?;

    let running = fs::read_to_string(root.join("active")).ok().and_then(|t| t.trim().parse::<u32>().ok()).filter(|&pid| is_modupdf(pid));
    if let Some(pid) = running {
        let inbox = root.join("inbox").join(pid.to_string());
        if inbox.is_dir() {
            let id = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
            let tmp = inbox.join(format!("{id}.tmp"));
            let request = serde_json::json!({ "path": file, "mode": if add { "add" } else { "new" } });
            fs::write(&tmp, request.to_string()).map_err(s)?;
            // 받는 창이 앞으로 나올 수 있게 한다
            let _ = unsafe { AllowSetForegroundWindow(pid) };
            fs::rename(&tmp, inbox.join(format!("{id}.json"))).map_err(s)?;
            return Ok("sent");
        }
    }
    std::process::Command::new(exe).arg("--capture").arg(&file).spawn().map_err(s)?;
    Ok("launched")
}

#[cfg(windows)]
fn registry(name: &str) -> Option<String> {
    use windows::core::HSTRING;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
    let key = HSTRING::from(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\모두의 PDF");
    let mut buf = [0u16; 1024];
    let mut size = std::mem::size_of_val(&buf) as u32;
    let status = unsafe { RegGetValueW(HKEY_CURRENT_USER, &key, &HSTRING::from(name), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut size)) };
    status.is_ok().then(|| String::from_utf16_lossy(&buf[..(size as usize / 2).saturating_sub(1)]))
}

#[cfg(windows)]
fn is_modupdf(pid: u32) -> bool {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};
    let Ok(process) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else { return false };
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    let ok = unsafe { QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len) }.is_ok();
    let _ = unsafe { CloseHandle(process) };
    ok && String::from_utf16_lossy(&buf[..len as usize]).to_lowercase().ends_with("\\modupdf.exe")
}
