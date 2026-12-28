use std::time::{Duration, Instant};

use device_query::{DeviceQuery, DeviceState};
use enigo::{Axis, Enigo, Mouse, Settings};
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager,
    hotkey::{Code, HotKey, Modifiers},
};
use tao::{
    event_loop::{ControlFlow, EventLoop},
    platform::run_return::EventLoopExtRunReturn,
};
use xcap::Monitor;

type R = Result<String, Box<dyn std::error::Error>>;

pub fn run(cmd: &str) -> R {
    match cmd {
        "info" => info(),
        "capture" => capture(),
        "hotkey" => hotkey(),
        "record" => record(),
        "click" => click(),
        _ => scroll(),
    }
}

fn info() -> R {
    let mut list = Vec::new();
    for m in Monitor::all()? {
        list.push(format!("{}x{} 배율 {}", m.width()?, m.height()?, m.scale_factor()?));
    }
    Ok(format!("{} 모니터 {}", std::env::consts::OS, list.join(", ")))
}

fn capture() -> R {
    let monitor = Monitor::all()?.into_iter().next().ok_or("모니터 없음")?;
    let start = Instant::now();
    let image = monitor.capture_image()?;
    // 권한이 없으면 검은 화면이 올 수 있어 색이 하나뿐인지 본다
    let first = *image.get_pixel(0, 0);
    if image.pixels().all(|p| *p == first) {
        return Err("화면이 한 가지 색뿐임(권한 확인)".into());
    }
    Ok(format!("{}x{} {}ms", image.width(), image.height(), start.elapsed().as_millis()))
}

fn hotkey() -> R {
    let mut event_loop = EventLoop::new();
    let manager = GlobalHotKeyManager::new()?;
    manager.register(HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyX))?;
    println!("다른 창을 누른 뒤 30초 안에 Ctrl+Shift+X를 눌러 주세요.");
    let start = Instant::now();
    let mut pressed = false;
    event_loop.run_return(|_, _, flow| {
        *flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(50));
        pressed |= GlobalHotKeyEvent::receiver().try_recv().is_ok();
        if pressed || start.elapsed() > Duration::from_secs(30) {
            *flow = ControlFlow::Exit;
        }
    });
    if !pressed {
        return Err("30초 동안 입력 없음".into());
    }
    Ok("Ctrl+Shift+X".into())
}

fn record() -> R {
    let monitor = Monitor::all()?.into_iter().next().ok_or("모니터 없음")?;
    let (recorder, frames) = monitor.video_recorder()?;
    recorder.start()?;
    println!("5초 녹화 중입니다. 화면을 조금 움직여 주세요.");
    let start = Instant::now();
    let mut count = 0u32;
    while start.elapsed() < Duration::from_secs(5) {
        if frames.recv_timeout(Duration::from_millis(200)).is_ok() {
            count += 1;
        }
    }
    recorder.stop()?;
    if count == 0 {
        return Err("받은 프레임 없음".into());
    }
    Ok(format!("5초에 {count}프레임"))
}

fn click() -> R {
    let device = DeviceState::new();
    println!("15초 안에 아무 곳이나 클릭해 주세요.");
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(15) {
        let mouse = device.get_mouse();
        if mouse.button_pressed.iter().any(|b| *b) {
            return Ok(format!("클릭 위치 {:?}", mouse.coords));
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Err("15초 동안 클릭을 못 받음".into())
}

fn scroll() -> R {
    let mut enigo = Enigo::new(&Settings::default())?;
    println!("5초 안에 긴 문서 위에 마우스를 올려 두세요.");
    std::thread::sleep(Duration::from_secs(5));
    for _ in 0..10 {
        enigo.scroll(1, Axis::Vertical)?;
        std::thread::sleep(Duration::from_millis(200));
    }
    Ok("스크롤 10번 보냄. 문서가 내려갔는지 눈으로 확인해 주세요".into())
}
