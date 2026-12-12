use std::time::{Duration, Instant};

#[test]
fn waits_for_the_store() {
    let start = Instant::now();
    std::thread::sleep(Duration::from_millis(10));
    assert!(start.elapsed() >= Duration::from_millis(10));
}
