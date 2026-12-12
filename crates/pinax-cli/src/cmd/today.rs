//! `pinax today`: today's date on the run's clock (brain.py's `cmd_today`), so a caller never infers the date from
//! the store's content. It reads no store.

use std::io::{self, Write};

use pinax_kernel::clock::Clock;

/// Prints today's date, `YYYY-MM-DD`, on a line of its own.
pub fn run(clock: &dyn Clock, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "{}", clock.today())
}

#[cfg(test)]
mod tests {
    use pinax_kernel::clock::StoppedClock;
    use pinax_kernel::date::{Date, LocalDateTime};

    use super::*;

    #[test]
    fn prints_the_date_of_the_clock() {
        let date = Date::new(2030, 1, 2).expect("a date");
        let clock = StoppedClock(LocalDateTime::new(date, 23, 59, 59).expect("a time"));
        let mut out = Vec::new();
        run(&clock, &mut out).expect("written");
        assert_eq!(out, b"2030-01-02\n");
    }
}
