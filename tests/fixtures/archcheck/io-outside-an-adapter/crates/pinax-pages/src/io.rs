use std::time::{Duration, Instant, SystemTime};

pub fn read(path: &str) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

pub fn spawn() -> bool {
    std::process::Command::new("git").status().is_ok()
}

pub fn connect() -> bool {
    std::net::TcpStream::connect("127.0.0.1:9").is_ok()
}

pub fn home() -> Option<String> {
    std::env::var("HOME").ok()
}

pub fn wall() -> SystemTime {
    SystemTime::now()
}

pub fn mono() -> Instant {
    Instant::now()
}

pub fn nap() {
    std::thread::sleep(Duration::from_millis(1));
}
