#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod folders;
mod history;
#[cfg(target_os = "macos")]
mod mac;
mod netproxy;
mod pin;

use std::{borrow::Cow, io::Cursor, path::PathBuf, sync::Mutex, time::Duration};

use image::{codecs::png, ImageEncoder, RgbaImage};
use modu_redact::{code, detect, ocr, Confidence, TextBox};
use serde::Serialize;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, PhysicalPosition, State, WindowEvent,
};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tauri_plugin_updater::UpdaterExt;

const ACTIONS: [&str; 4] = ["region", "window", "full", "scroll"];

#[derive(Default)]
struct Shot {
    png: Mutex<Vec<u8>>,
    busy: Mutex<bool>,
    hotkey_ok: Mutex<bool>,
    /// 등록한 전역 단축키와 하는 일
    shortcuts: Mutex<Vec<(Shortcut, &'static str)>>,
    /// 마지막 캡처 때 보이던 창(모니터 기준 좌표, 앞에서 뒤 순서)
    windows: Mutex<Vec<WinRect>>,
    /// 마지막 캡처 모니터의 왼쪽 위 좌표
    origin: Mutex<(i32, i32)>,
}

#[derive(Clone, Serialize)]
struct WinRect {
    x: i32,
    y: i32,
    w: u32,
    h: u32,
}

type R<T> = Result<T, String>;
fn s<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn encode_png(img: &RgbaImage) -> R<Vec<u8>> {
    let mut out = Vec::new();
    png::PngEncoder::new_with_quality(&mut out, png::CompressionType::Fast, png::FilterType::Sub)
        .write_image(img, img.width(), img.height(), image::ExtendedColorType::Rgba8)
        .map_err(s)?;
    Ok(out)
}

/// 커서가 있는 모니터를 찍고 창을 그 모니터에 전체 화면으로 띄운다.
/// mode: "region"·"window"면 화면에서 고르고, "full"이면 바로 편집기로 간다.
fn capture(app: &AppHandle, mode: &'static str, delay: u64) {
    let app = app.clone();
    std::thread::spawn(move || {
        let state = app.state::<Shot>();
        {
            let mut busy = state.busy.lock().unwrap();
            if *busy {
                return;
            }
            *busy = true;
        }
        if let Err(e) = capture_inner(&app, mode, delay) {
            show(&app);
            let _ = app.emit("capture-error", e);
        }
        *state.busy.lock().unwrap() = false;
    });
}

fn capture_inner(app: &AppHandle, mode: &str, delay: u64) -> R<()> {
    let win = app.get_webview_window("main").ok_or("no window")?;
    if win.is_visible().map_err(s)? {
        win.hide().map_err(s)?;
        // 창이 사라지는 효과가 끝나야 캡처에 남지 않는다
        std::thread::sleep(Duration::from_millis(300));
    }
    std::thread::sleep(Duration::from_secs(delay));
    #[cfg(target_os = "macos")]
    if mode != "scroll" {
        return capture_native(app, mode);
    }
    #[cfg(target_os = "macos")]
    mac::ensure_permission()?;
    let (img, origin) = grab(app)?;
    *app.state::<Shot>().origin.lock().unwrap() = (origin.x, origin.y);
    *app.state::<Shot>().windows.lock().unwrap() = list_windows(origin);
    *app.state::<Shot>().png.lock().unwrap() = encode_png(&img)?;
    if mode != "full" {
        // Mac의 좌표는 논리 좌표이고, 일반 전체 화면은 새 Space로 넘어가서 쓰지 않는다
        #[cfg(target_os = "macos")]
        {
            win.set_position(tauri::LogicalPosition::new(origin.x, origin.y)).map_err(s)?;
            win.set_simple_fullscreen(true).map_err(s)?;
        }
        #[cfg(not(target_os = "macos"))]
        {
            win.set_position(origin).map_err(s)?;
            win.set_fullscreen(true).map_err(s)?;
        }
    } else {
        win.set_fullscreen(false).map_err(s)?;
    }
    // 화면이 새 그림을 그린 뒤 show_ready를 부른다
    app.emit("captured", mode).map_err(s)
}

#[cfg(target_os = "macos")]
fn capture_native(app: &AppHandle, mode: &str) -> R<()> {
    mac::ensure_permission()?;
    let img = match mode {
        "window" => mac::shoot(&["-i", "-W", "-o"])?,
        "full" => {
            let (monitor, _) = monitor_at_cursor(app)?;
            let rect = format!(
                "-R{},{},{},{}",
                monitor.x().map_err(s)?,
                monitor.y().map_err(s)?,
                monitor.width().map_err(s)?,
                monitor.height().map_err(s)?
            );
            mac::shoot(&[&rect])?
        }
        _ => mac::shoot(&["-i"])?,
    };
    let Some(img) = img else { return Ok(()) };
    *app.state::<Shot>().png.lock().unwrap() = encode_png(&img)?;
    app.emit("captured", "full").map_err(s)
}

#[cfg(not(target_os = "linux"))]
fn monitor_at_cursor(app: &AppHandle) -> R<(xcap::Monitor, PhysicalPosition<i32>)> {
    use xcap::Monitor;
    let cursor = app.cursor_position().map_err(s)?;
    // xcap은 Mac에서 논리 좌표를 쓴다
    #[cfg(target_os = "macos")]
    let cursor = {
        let scale = app.primary_monitor().map_err(s)?.map_or(1.0, |m| m.scale_factor());
        PhysicalPosition::new(cursor.x / scale, cursor.y / scale)
    };
    let monitor = match Monitor::from_point(cursor.x as i32, cursor.y as i32) {
        Ok(m) => m,
        Err(_) => Monitor::all().map_err(s)?.into_iter().next().ok_or("no monitor")?,
    };
    let origin = PhysicalPosition::new(monitor.x().map_err(s)?, monitor.y().map_err(s)?);
    Ok((monitor, origin))
}

/// 커서가 있는 모니터의 그림과 왼쪽 위 좌표.
#[cfg(not(target_os = "linux"))]
fn grab(app: &AppHandle) -> R<(RgbaImage, PhysicalPosition<i32>)> {
    let (monitor, origin) = monitor_at_cursor(app)?;
    Ok((monitor.capture_image().map_err(s)?, origin))
}

#[cfg(not(target_os = "linux"))]
fn list_windows(origin: PhysicalPosition<i32>) -> Vec<WinRect> {
    let me = std::process::id();
    xcap::Window::all()
        .unwrap_or_default()
        .into_iter()
        .filter(|w| w.pid().is_ok_and(|p| p != me) && !w.is_minimized().unwrap_or(true))
        .filter_map(|w| {
            let r = WinRect { x: w.x().ok()? - origin.x, y: w.y().ok()? - origin.y, w: w.width().ok()?, h: w.height().ok()? };
            (r.w > 40 && r.h > 40).then_some(r)
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn list_windows(_: PhysicalPosition<i32>) -> Vec<WinRect> {
    Vec::new()
}

#[cfg(target_os = "linux")]
fn grab(_: &AppHandle) -> R<(RgbaImage, PhysicalPosition<i32>)> {
    Err("Ubuntu 캡처는 아직 만들지 않았습니다".into())
}

fn show(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

#[tauri::command]
fn start_capture(app: AppHandle, mode: String, delay: u64) {
    let mode = match mode.as_str() {
        "full" => "full",
        "window" => "window",
        "scroll" => "scroll",
        _ => "region",
    };
    capture(&app, mode, delay.min(30));
}

/// 선택한 영역을 아래로 스크롤하며 찍어 하나로 잇는다. 좌표는 직전 캡처(모니터) 기준.
#[cfg(not(target_os = "linux"))]
fn scroll_stitch(app: &AppHandle, x: u32, y: u32, w: u32, h: u32) -> R<RgbaImage> {
    use enigo::{Axis, Coordinate, Enigo, Mouse, Settings};
    use xcap::Monitor;
    let origin = *app.state::<Shot>().origin.lock().unwrap();
    // 선택 좌표는 픽셀, Mac의 화면·마우스 좌표는 논리 좌표
    #[cfg(target_os = "macos")]
    let scale = app.get_webview_window("main").ok_or("no window")?.scale_factor().map_err(s)?;
    #[cfg(not(target_os = "macos"))]
    let scale = 1.0;
    let (cx, cy) = (origin.0 + ((x + w / 2) as f64 / scale) as i32, origin.1 + ((y + h / 2) as f64 / scale) as i32);
    let monitor = Monitor::from_point(cx, cy).map_err(s)?;
    let grab = || -> R<RgbaImage> {
        let img = monitor.capture_image().map_err(s)?;
        if x + w > img.width() || y + h > img.height() {
            return Err("영역이 화면을 벗어남".into());
        }
        Ok(image::imageops::crop_imm(&img, x, y, w, h).to_image())
    };
    let mut mouse = Enigo::new(&Settings::default()).map_err(s)?;
    mouse.move_mouse(cx, cy, Coordinate::Abs).map_err(s)?;
    std::thread::sleep(Duration::from_millis(400));
    let mut stitcher = modu_stitch::Stitcher::new(grab()?);
    // 끝에 닿으면 멈춘다. 끝없는 화면을 위해 횟수와 높이를 제한한다
    for _ in 0..60 {
        mouse.scroll(2, Axis::Vertical).map_err(s)?;
        std::thread::sleep(Duration::from_millis(450));
        if !stitcher.push(grab()?) || stitcher.height() > 20_000 {
            break;
        }
    }
    Ok(stitcher.finish())
}

#[cfg(target_os = "linux")]
fn scroll_stitch(_: &AppHandle, _: u32, _: u32, _: u32, _: u32) -> R<RgbaImage> {
    Err("Ubuntu 스크롤 캡처는 아직 만들지 않았습니다".into())
}

#[tauri::command]
async fn scroll_capture(app: AppHandle, x: u32, y: u32, w: u32, h: u32) -> R<()> {
    if w < 40 || h < 80 {
        return Err("영역을 더 크게 선택하세요".into());
    }
    app.get_webview_window("main").ok_or("no window")?.hide().map_err(s)?;
    let worker = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        std::thread::sleep(Duration::from_millis(400));
        encode_png(&scroll_stitch(&worker, x, y, w, h)?)
    })
    .await
    .map_err(s)?;
    match result {
        Ok(png) => {
            *app.state::<Shot>().png.lock().unwrap() = png;
            app.emit("captured", "full").map_err(s)
        }
        Err(e) => {
            show(&app);
            Err(e)
        }
    }
}

#[tauri::command]
fn shot_windows(state: State<Shot>) -> Vec<WinRect> {
    state.windows.lock().unwrap().clone()
}

#[tauri::command]
fn show_ready(app: AppHandle) {
    show(&app);
}

#[tauri::command]
fn shot_png(state: State<Shot>) -> tauri::ipc::Response {
    tauri::ipc::Response::new(state.png.lock().unwrap().clone())
}

#[derive(Serialize)]
struct Hotkeys {
    keys: std::collections::HashMap<String, String>,
    /// 영역 캡처 키를 등록했는가(다른 프로그램이 쓰면 false)
    ok: bool,
}

#[tauri::command]
fn get_hotkeys(app: AppHandle) -> Hotkeys {
    Hotkeys { keys: folders::hotkeys(&app), ok: *app.state::<Shot>().hotkey_ok.lock().unwrap() }
}

fn register(app: &AppHandle, action: &'static str, combo: &str) -> R<()> {
    // 화면은 Ctrl로 저장한다. Mac에서는 ⌘ 키로 등록한다
    #[cfg(target_os = "macos")]
    let combo = &combo.replace("Ctrl", "Cmd");
    let shortcut: Shortcut = combo.parse().map_err(s)?;
    app.global_shortcut().register(shortcut).map_err(s)?;
    app.state::<Shot>().shortcuts.lock().unwrap().push((shortcut, action));
    Ok(())
}

/// combo가 비면 끈다. 등록에 실패하면 이전 키를 그대로 둔다.
#[tauri::command]
fn set_hotkey(app: AppHandle, action: String, combo: String) -> R<()> {
    let action = ACTIONS.iter().copied().find(|a| *a == action).ok_or("모르는 동작")?;
    let mut keys = folders::hotkeys(&app);
    let old = app.state::<Shot>().shortcuts.lock().unwrap().iter().find(|(_, a)| *a == action).map(|(k, _)| *k);
    if let Some(k) = old {
        app.global_shortcut().unregister(k).map_err(s)?;
        app.state::<Shot>().shortcuts.lock().unwrap().retain(|(_, a)| *a != action);
    }
    if !combo.is_empty() {
        if let Err(e) = register(&app, action, &combo) {
            if let Some(prev) = keys.get(action).filter(|v| !v.is_empty()) {
                let _ = register(&app, action, prev);
            }
            return Err(e);
        }
    }
    if action == "region" {
        *app.state::<Shot>().hotkey_ok.lock().unwrap() = !combo.is_empty();
    }
    keys.insert(action.into(), combo);
    folders::save_hotkeys(&app, keys)
}

/// 영역 선택을 끝냈거나 취소했을 때 전체 화면을 푼다.
#[tauri::command]
fn leave_overlay(app: AppHandle, hide: bool) -> R<()> {
    let win = app.get_webview_window("main").ok_or("no window")?;
    // 전체 화면을 푸는 동작이 숨긴 창을 다시 띄우므로, 먼저 풀고 숨긴다
    #[cfg(target_os = "macos")]
    win.set_simple_fullscreen(false).map_err(s)?;
    #[cfg(not(target_os = "macos"))]
    win.set_fullscreen(false).map_err(s)?;
    // 숨길 때도 자리를 잡아 둔다. 다시 띄울 때 작업 표시줄에 가리지 않는다
    fit_to_work_area(&win).map_err(s)?;
    if hide {
        win.hide().map_err(s)?;
    }
    Ok(())
}

/// 작업 표시줄을 뺀 영역 안에 창을 가운데 둔다. 작은 화면에서는 크기를 줄인다.
fn fit_to_work_area(win: &tauri::WebviewWindow) -> tauri::Result<()> {
    let Some(monitor) = win.current_monitor()? else { return win.center() };
    let area = monitor.work_area();
    let (inner, outer) = (win.inner_size()?, win.outer_size()?);
    // 제목 표시줄과 테두리를 뺀 만큼이 내용 크기의 상한이다
    let max_w = area.size.width.saturating_sub(outer.width - inner.width);
    let max_h = area.size.height.saturating_sub(outer.height - inner.height);
    let size = tauri::PhysicalSize::new(inner.width.min(max_w), inner.height.min(max_h));
    win.set_size(size)?;
    let w = size.width + outer.width - inner.width;
    let h = size.height + outer.height - inner.height;
    win.set_position(PhysicalPosition::new(
        area.position.x + (area.size.width.saturating_sub(w) / 2) as i32,
        area.position.y + (area.size.height.saturating_sub(h) / 2) as i32,
    ))
}

fn body(req: &tauri::ipc::Request) -> R<Vec<u8>> {
    match req.body() {
        tauri::ipc::InvokeBody::Raw(b) => Ok(b.clone()),
        _ => Err("no image".into()),
    }
}

#[tauri::command]
async fn copy_image(request: tauri::ipc::Request<'_>) -> R<()> {
    let img = image::load_from_memory(&body(&request)?).map_err(s)?.to_rgba8();
    let data = arboard::ImageData {
        width: img.width() as usize,
        height: img.height() as usize,
        bytes: Cow::Borrowed(img.as_raw()),
    };
    arboard::Clipboard::new().map_err(s)?.set_image(data).map_err(s)
}

#[derive(Serialize)]
struct Found {
    kind: &'static str,
    label_ko: &'static str,
    label_en: &'static str,
    sure: bool,
    /// 화면에 보여 줄 가린 형태
    preview: String,
    rects: Vec<[f32; 4]>,
}

#[derive(Serialize)]
struct Line {
    text: String,
    rect: [f32; 4],
}

#[derive(Serialize)]
struct Analysis {
    lines: Vec<Line>,
    found: Vec<Found>,
    codes: Vec<String>,
    /// OCR을 못 했을 때의 설명. QR은 그래도 읽는다.
    ocr_error: Option<String>,
    install_command: Option<String>,
}

/// 앞 3글자와 뒤 2글자만 남긴다.
fn mask(text: &str) -> String {
    let n = text.chars().count();
    text.chars()
        .enumerate()
        .map(|(i, c)| if i < 3 || i + 2 >= n || !c.is_alphanumeric() { c } else { '*' })
        .collect()
}

fn analyze_png(bytes: &[u8]) -> R<Analysis> {
    let img = image::load_from_memory(bytes).map_err(s)?.to_rgb8();
    let codes = code::read_codes(&img).into_iter().map(|c| c.text).collect();
    let mut out = Analysis { lines: vec![], found: vec![], codes, ocr_error: None, install_command: None };
    let boxes: Vec<TextBox> = match ocr::open(&ocr::OcrOptions::default()).and_then(|e| e.recognize(&img)) {
        Ok(b) => b,
        Err(e) => {
            out.install_command = e.install_command();
            out.ocr_error = Some(e.to_string());
            return Ok(out);
        }
    };
    for f in detect(&boxes) {
        let value: String = f
            .sources
            .iter()
            .filter_map(|src| boxes.get(src.box_index).map(|b| b.text.chars().skip(src.chars.start).take(src.chars.len()).collect::<String>()))
            .collect();
        out.found.push(Found {
            kind: f.kind.id(),
            label_ko: f.kind.label_ko(),
            label_en: f.kind.label_en(),
            sure: f.confidence == Confidence::Confirmed,
            preview: mask(&value),
            rects: f.rects.iter().map(|r| [r.x, r.y, r.w, r.h]).collect(),
        });
    }
    out.lines = boxes.into_iter().map(|b| Line { rect: [b.rect.x, b.rect.y, b.rect.w, b.rect.h], text: b.text }).collect();
    Ok(out)
}

/// 글자·개인정보·QR 읽기. 오래 걸려 별도 스레드에서 돈다.
#[tauri::command]
async fn analyze(request: tauri::ipc::Request<'_>) -> R<Analysis> {
    let bytes = body(&request)?;
    tauri::async_runtime::spawn_blocking(move || analyze_png(&bytes)).await.map_err(s)?
}

#[tauri::command]
fn app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

const RELEASES: &str = "https://github.com/debugginglife365/personal-modu-capture/releases/latest/download/latest.json";

/// 오류의 원인까지 이어서 보여 준다.
fn chain(e: &dyn std::error::Error) -> String {
    let mut text = e.to_string();
    let mut cur = e.source();
    while let Some(c) = cur {
        let t = c.to_string();
        if !text.contains(&t) {
            text = format!("{text} ← {t}");
        }
        cur = c.source();
    }
    text
}

async fn find_update(app: &AppHandle) -> R<Option<tauri_plugin_updater::Update>> {
    // 회사망의 프록시(PAC·자동 감지)는 Windows에게 물어서 따른다. 없으면 시스템 설정을 그대로 쓴다.
    let plan = tauri::async_runtime::spawn_blocking(|| netproxy::proxy_for_url(RELEASES)).await.unwrap_or_default();
    let fail = |e: tauri_plugin_updater::Error| format!("새 버전을 확인할 수 없습니다: {}\n({})", chain(&e), plan.note);
    let mut builder = app.updater_builder().timeout(Duration::from_secs(20));
    if let Some(proxy) = plan.proxy.as_deref().and_then(|p| p.parse::<tauri::Url>().ok()) {
        builder = builder.proxy(proxy);
    }
    builder.build().map_err(fail)?.check().await.map_err(fail)
}

/// 새 버전이 있으면 그 번호.
#[tauri::command]
async fn update_check(app: AppHandle) -> R<Option<String>> {
    if cfg!(target_os = "macos") {
        return Err("Mac 시험판에는 아직 자동 업데이트가 없습니다".into());
    }
    Ok(find_update(&app).await?.map(|u| u.version))
}

/// 서명을 확인해 설치하고 다시 켠다.
#[tauri::command]
async fn update_install(app: AppHandle) -> R<()> {
    let update = find_update(&app).await?.ok_or("새 버전이 없습니다")?;
    let (mut got, mut shown) = (0u64, None);
    update
        .download_and_install(
            |chunk, total| {
                got += chunk as u64;
                let pct = total.filter(|t| *t > 0).map(|t| (got * 100 / t).min(100));
                if pct != shown {
                    shown = pct;
                    let _ = app.emit("update-progress", pct);
                }
            },
            || {},
        )
        .await
        .map_err(|e| chain(&e))?;
    app.restart()
}

#[tauri::command]
fn copy_text(text: String) -> R<()> {
    arboard::Clipboard::new().map_err(s)?.set_text(text).map_err(s)
}

/// 사진 폴더/모두의 캡쳐/날짜/캡쳐_시각.png. 같은 이름이 있으면 번호를 붙인다.
fn default_path(app: &AppHandle) -> R<PathBuf> {
    let now = chrono::Local::now();
    let dir = folders::save_dir(app)?.join(now.format("%Y-%m-%d").to_string());
    std::fs::create_dir_all(&dir).map_err(s)?;
    let stem = folders::file_stem(app, &now);
    let mut path = dir.join(format!("{stem}.png"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{stem}_{n}.png"));
        n += 1;
    }
    Ok(path)
}

/// 바로 저장하고 저장한 경로를 돌려준다.
#[tauri::command]
async fn save_image(app: AppHandle, request: tauri::ipc::Request<'_>) -> R<String> {
    let path = default_path(&app)?;
    std::fs::write(&path, body(&request)?).map_err(s)?;
    Ok(path.display().to_string())
}

/// 위치를 골라 저장한다. 취소하면 None.
#[tauri::command]
async fn save_image_as(app: AppHandle, request: tauri::ipc::Request<'_>) -> R<Option<String>> {
    let bytes = body(&request)?;
    let suggested = default_path(&app)?;
    let picked = app
        .dialog()
        .file()
        .add_filter("PNG", &["png"])
        .add_filter("JPEG", &["jpg", "jpeg"])
        .set_directory(suggested.parent().unwrap())
        .set_file_name(suggested.file_name().unwrap().to_string_lossy())
        .blocking_save_file();
    let Some(picked) = picked else { return Ok(None) };
    let path = picked.into_path().map_err(s)?;
    let jpeg = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg"));
    if jpeg {
        let rgb = image::load_from_memory(&bytes).map_err(s)?.to_rgb8();
        let mut out = Cursor::new(Vec::new());
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92)
            .encode_image(&rgb)
            .map_err(s)?;
        std::fs::write(&path, out.into_inner()).map_err(s)?;
    } else {
        std::fs::write(&path, bytes).map_err(s)?;
    }
    Ok(Some(path.display().to_string()))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        let action = app.state::<Shot>().shortcuts.lock().unwrap().iter().find(|(k, _)| k == shortcut).map(|(_, a)| *a);
                        if let Some(action) = action {
                            capture(app, action, 0);
                        }
                    }
                })
                .build(),
        )
        .manage(Shot::default())
        .manage(pin::Pins::default())
        .invoke_handler(tauri::generate_handler![
            start_capture,
            show_ready,
            shot_windows,
            scroll_capture,
            folders::name_rule,
            folders::set_name_rule,
            analyze,
            copy_text,
            folders::folders,
            folders::folder_open,
            folders::folder_pick,
            app_version,
            history::history_put,
            history::history_get,
            history::history_list,
            history::history_delete,
            history::history_restore,
            history::history_prune,
            pin::pin_open,
            pin::pin_image,
            pin::pin_close,
            update_check,
            update_install,
            shot_png,
            get_hotkeys,
            set_hotkey,
            leave_overlay,
            copy_image,
            save_image,
            save_image_as
        ])
        .setup(|app| {
            // 다른 프로그램이 이미 쓰는 키면 앱은 그대로 켜고 화면에 알린다
            let keys = folders::hotkeys(app.handle());
            for action in ACTIONS {
                if let Some(combo) = keys.get(action).filter(|v| !v.is_empty()) {
                    let ok = register(app.handle(), action, combo).is_ok();
                    if action == "region" {
                        *app.state::<Shot>().hotkey_ok.lock().unwrap() = ok;
                    }
                }
            }

            let region = MenuItem::with_id(app, "region", "영역 캡처 / Region", true, None::<&str>)?;
            let full = MenuItem::with_id(app, "full", "전체 화면 / Full screen", true, None::<&str>)?;
            let open = MenuItem::with_id(app, "open", "열기 / Open", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "끝내기 / Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&region, &full, &open, &quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("모두의 캡쳐")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "region" => capture(app, "region", 0),
                    "full" => capture(app, "full", 0),
                    "open" => show(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        show(tray.app_handle());
                    }
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            // 창을 닫아도 트레이에 남아 단축키를 받는다
            if let (WindowEvent::CloseRequested { api, .. }, "main") = (event, window.label()) {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("build")
        .run(|_app, _event| {
            // Dock 아이콘을 누르면 창을 다시 연다
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                show(_app);
            }
        });
}
