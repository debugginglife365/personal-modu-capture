use std::os::fd::AsRawFd;
use std::time::Duration;

use ashpd::desktop::{
    global_shortcuts::{BindShortcutsOptions, GlobalShortcuts, NewShortcut},
    remote_desktop::{Axis, DeviceType, NotifyPointerAxisDiscreteOptions, RemoteDesktop, SelectDevicesOptions},
    screencast::{CursorMode, Screencast, SelectSourcesOptions, SourceType},
    screenshot::Screenshot,
};
use futures_util::StreamExt;

type R = Result<String, Box<dyn std::error::Error>>;
const APP_ID: &str = "io.github.debugginglife365.ModuCapture.Probe";

pub fn run(cmd: &str) -> R {
    tokio::runtime::Runtime::new()?.block_on(async {
        match cmd {
            "info" => info(),
            "capture" => capture().await,
            "hotkey" => hotkey().await,
            "record" => record().await,
            "click" => click(),
            _ => scroll().await,
        }
    })
}

fn info() -> R {
    Ok(format!(
        "session={} desktop={}",
        std::env::var("XDG_SESSION_TYPE").unwrap_or_default(),
        std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default()
    ))
}

async fn capture() -> R {
    // GNOME의 화면 캡처 포털에서 사용자가 캡처 대상을 선택할 수 있도록 한다.
    let shot = Screenshot::request().interactive(true).send().await?.response()?;
    let uri = shot.uri().to_string();
    let path = uri.strip_prefix("file://").ok_or("파일 주소가 아님")?;
    // portal이 주는 경로의 %XX를 푼다
    let mut bytes = Vec::new();
    let mut it = path.bytes();
    while let Some(b) = it.next() {
        if b == b'%' {
            let h = [it.next().unwrap_or(b'0'), it.next().unwrap_or(b'0')];
            bytes.push(u8::from_str_radix(std::str::from_utf8(&h)?, 16)?);
        } else {
            bytes.push(b);
        }
    }
    let file = std::path::PathBuf::from(String::from_utf8(bytes)?);
    let data = std::fs::read(&file)?;
    std::fs::remove_file(&file)?;
    if data.len() < 24 || &data[1..4] != b"PNG" {
        return Err("PNG가 아님".into());
    }
    let w = u32::from_be_bytes(data[16..20].try_into()?);
    let h = u32::from_be_bytes(data[20..24].try_into()?);
    Ok(format!("{w}x{h}"))
}

async fn hotkey() -> R {
    // 샌드박스 밖 앱은 .desktop 파일과 앱 ID 등록이 있어야 전역 단축키를 쓸 수 있다.
    let dir = std::path::PathBuf::from(std::env::var("HOME")?).join(".local/share/applications");
    std::fs::create_dir_all(&dir)?;
    let entry = dir.join(format!("{APP_ID}.desktop"));
    let exe = std::env::current_exe()?;
    std::fs::write(&entry, format!("[Desktop Entry]\nType=Application\nName=모두의 캡쳐 시험판\nExec={}\nNoDisplay=true\n", exe.display()))?;
    tokio::time::sleep(Duration::from_secs(1)).await;
    let result = hotkey_inner().await;
    let _ = std::fs::remove_file(&entry);
    result
}

async fn hotkey_inner() -> R {
    ashpd::register_host_app(APP_ID.parse()?).await?;
    let portal = GlobalShortcuts::new().await?;
    let session = portal.create_session(Default::default()).await?;
    let mut pressed = portal.receive_activated().await?;
    let shortcut = NewShortcut::new("capture", "영역 캡처").preferred_trigger("CTRL+SHIFT+x");
    let bound = portal
        .bind_shortcuts(&session, &[shortcut], None, BindShortcutsOptions::default())
        .await?
        .response()?;
    let trigger = bound.shortcuts().first().map(|s| s.trigger_description().to_string()).ok_or("단축키가 등록되지 않음")?;
    println!("다른 창을 누른 뒤 30초 안에 단축키를 눌러 주세요: {trigger}");
    tokio::time::timeout(Duration::from_secs(30), pressed.next()).await.map_err(|_| "30초 동안 입력 없음")?;
    Ok(trigger)
}

async fn record() -> R {
    let portal = Screencast::new().await?;
    let session = portal.create_session(Default::default()).await?;
    let options = SelectSourcesOptions::default()
        .set_sources(Some(SourceType::MONITOR.into()))
        .set_cursor_mode(CursorMode::EMBEDDED);
    portal.select_sources(&session, options).await?.response()?;
    let streams = portal.start(&session, None, Default::default()).await?.response()?;
    let stream = streams.streams().first().ok_or("스트림이 없음")?;
    let node = stream.pipe_wire_node_id();
    let size = stream.size();
    let fd = portal.open_pipe_wire_remote(&session, Default::default()).await?;
    // 자식 프로세스(gst)가 fd를 물려받게 한다
    if unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, 0) } != 0 {
        return Err("fd 설정 실패".into());
    }
    let out = std::env::temp_dir().join(format!("modu-capture-probe-{}.webm", std::process::id()));
    let mut child = tokio::process::Command::new("gst-launch-1.0")
        .args(["-q", "-e", "pipewiresrc", &format!("fd={}", fd.as_raw_fd()), &format!("path={node}")])
        .args(["do-timestamp=true", "keepalive-time=100", "!", "videoconvert", "!", "vp8enc", "deadline=1", "!", "webmmux", "!"])
        .args(["filesink", &format!("location={}", out.display())])
        .spawn()?;
    println!("5초 녹화 중입니다.");
    tokio::time::sleep(Duration::from_secs(5)).await;
    if let Some(pid) = child.id() {
        unsafe { libc::kill(pid as i32, libc::SIGINT) };
    }
    let status = tokio::time::timeout(Duration::from_secs(10), child.wait()).await.map_err(|_| "gst가 끝나지 않음")??;
    let len = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
    let _ = std::fs::remove_file(&out);
    session.close().await?;
    if !status.success() || len == 0 {
        return Err(format!("녹화 실패: {status}, {len}바이트").into());
    }
    Ok(format!("화면 {size:?}, {len}바이트"))
}

/// 클릭 위치를 알려면 입력 장치를 직접 읽을 수 있어야 한다. 권한만 확인한다.
fn click() -> R {
    let mut total = 0;
    let mut readable = 0;
    for entry in std::fs::read_dir("/dev/input")? {
        let path = entry?.path();
        if path.file_name().is_some_and(|n| n.to_string_lossy().starts_with("event")) {
            total += 1;
            readable += usize::from(std::fs::File::open(&path).is_ok());
        }
    }
    if readable == 0 {
        return Err(format!("입력 장치 {total}개 모두 읽기 권한 없음").into());
    }
    Ok(format!("입력 장치 {total}개 중 {readable}개 읽기 가능"))
}

async fn scroll() -> R {
    let portal = RemoteDesktop::new().await?;
    let session = portal.create_session(Default::default()).await?;
    let options = SelectDevicesOptions::default().set_devices(Some(DeviceType::POINTER.into()));
    portal.select_devices(&session, options).await?.response()?;
    portal.start(&session, None, Default::default()).await?.response()?;
    println!("5초 안에 긴 문서 위에 마우스를 올려 두세요.");
    tokio::time::sleep(Duration::from_secs(5)).await;
    for _ in 0..10 {
        portal
            .notify_pointer_axis_discrete(&session, Axis::Vertical, 1, NotifyPointerAxisDiscreteOptions::default())
            .await?;
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    session.close().await?;
    Ok("스크롤 10번 보냄. 문서가 내려갔는지 눈으로 확인해 주세요".into())
}
