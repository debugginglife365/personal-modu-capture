//! 핀: 그림을 항상 위에 떠 있는 작은 창으로 띄운다.

use std::{collections::HashMap, sync::Mutex};

use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::{body, s, R};

#[derive(Default)]
pub struct Pins {
    images: Mutex<HashMap<String, Vec<u8>>>,
    next: Mutex<u32>,
}

#[tauri::command]
pub async fn pin_open(app: AppHandle, request: tauri::ipc::Request<'_>) -> R<()> {
    let bytes = body(&request)?;
    let reader = image::ImageReader::new(std::io::Cursor::new(&bytes)).with_guessed_format().map_err(s)?;
    let (w, h) = reader.into_dimensions().map_err(s)?;
    let pins = app.state::<Pins>();
    let label = {
        let mut n = pins.next.lock().unwrap();
        *n += 1;
        format!("pin-{n}")
    };
    pins.images.lock().unwrap().insert(label.clone(), bytes);
    // 그림 픽셀을 화면 배율로 나눈 크기로 띄우되, 화면의 2/3를 넘지 않게 한다
    let (mut max_w, mut max_h, mut scale) = (1200.0, 800.0, 1.0);
    if let Some(m) = app.primary_monitor().map_err(s)? {
        scale = m.scale_factor();
        max_w = f64::from(m.size().width) / scale * 0.66;
        max_h = f64::from(m.size().height) / scale * 0.66;
    }
    let (w, h) = (f64::from(w) / scale, f64::from(h) / scale);
    let k = (max_w / w).min(max_h / h).min(1.0);
    WebviewWindowBuilder::new(&app, &label, WebviewUrl::App("pin.html".into()))
        .title("모두의 캡쳐 핀")
        .inner_size((w * k).max(80.0), (h * k).max(60.0))
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .build()
        .map_err(s)?;
    Ok(())
}

#[tauri::command]
pub fn pin_image(window: WebviewWindow, pins: State<Pins>) -> R<tauri::ipc::Response> {
    let images = pins.images.lock().unwrap();
    Ok(tauri::ipc::Response::new(images.get(window.label()).ok_or("없음")?.clone()))
}

#[tauri::command]
pub fn pin_close(window: WebviewWindow, pins: State<Pins>) -> R<()> {
    if !window.label().starts_with("pin-") {
        return Err("핀 창이 아님".into());
    }
    pins.images.lock().unwrap().remove(window.label());
    window.destroy().map_err(s)
}
