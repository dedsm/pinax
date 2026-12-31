use std::sync::{Mutex, MutexGuard, PoisonError};

use pinax_lifecycle::bringing::Bringing;

static BRINGING: Mutex<Bringing> = Mutex::new(Bringing::none());

// D-103
pub fn bringing() -> MutexGuard<'static, Bringing> {
    BRINGING.lock().unwrap_or_else(PoisonError::into_inner)
}
