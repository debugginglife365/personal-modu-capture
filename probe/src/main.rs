//! 0단계 시험판: OS마다 핵심 기능이 되는지만 확인한다.
//! 화면 내용은 남기지 않는다(크기만 출력하고 파일은 지운다).

#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(target_os = "linux"))]
mod desktop;

fn main() {
    let cmd = std::env::args().nth(1).unwrap_or_default();
    if !["info", "capture", "hotkey", "record", "click", "scroll"].contains(&cmd.as_str()) {
        eprintln!("사용법: probe <info|capture|hotkey|record|click|scroll>");
        std::process::exit(2);
    }
    #[cfg(target_os = "linux")]
    let result = linux::run(&cmd);
    #[cfg(not(target_os = "linux"))]
    let result = desktop::run(&cmd);
    match result {
        Ok(msg) => println!("통과 [{cmd}] {msg}"),
        Err(e) => {
            println!("실패 [{cmd}] {e}");
            std::process::exit(1);
        }
    }
}
