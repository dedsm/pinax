use std::time::Duration;

use crate::date::{Date, LocalDateTime, UtcOffset};

pub trait Clock {
    fn now(&self) -> LocalDateTime;

    fn utc_offset(&self, at: LocalDateTime) -> UtcOffset {
        let _ = at;
        UtcOffset::UTC
    }

    fn local_of(&self, seconds: i64) -> Option<LocalDateTime> {
        let day = Date::new(1970, 1, 1).ok()?.add_days(seconds.div_euclid(86_400))?;
        let second = seconds.rem_euclid(86_400);
        let part = |n: i64| u8::try_from(n).ok();
        LocalDateTime::new(day, part(second / 3600)?, part(second / 60 % 60)?, part(second % 60)?).ok()
    }

    fn today(&self) -> Date {
        self.now().date()
    }

    fn elapsed(&self) -> Duration {
        Duration::ZERO
    }
}

#[cfg(any(test, feature = "testing"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoppedClock(pub LocalDateTime);

#[cfg(any(test, feature = "testing"))]
impl StoppedClock {
    pub fn on(date: &str, hour: u8) -> StoppedClock {
        let date = date.parse().expect("a test's date");
        StoppedClock(LocalDateTime::new(date, hour, 0, 0).expect("a test's hour"))
    }
}

#[cfg(any(test, feature = "testing"))]
impl Clock for StoppedClock {
    fn now(&self) -> LocalDateTime {
        self.0
    }
}
