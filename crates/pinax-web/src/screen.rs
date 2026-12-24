use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_views::day::DayDoc;
use pinax_views::day_text::DayWords;
use schemars::JsonSchema;
use serde::Serialize;

/// What `/api/day` answers: the day, or a store that cannot be read, as the command line says it, the remedy included.
#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Screen {
    Day(Box<Day>),
    Locked(String),
    Absent(String),
}

/// The day's contract, and the words `pinax day` puts it in: `words.picks` in the order of `day.pick`.
#[derive(Serialize, JsonSchema)]
pub struct Day {
    pub day: DayDoc,
    pub words: DayWords,
}

/// What a key is exchanged for.
#[derive(Serialize, JsonSchema)]
pub struct Token<'a> {
    pub token: &'a str,
}

/// Every answer the app reads.
#[derive(Serialize, JsonSchema)]
pub struct Answers<'a> {
    pub screen: Screen,
    pub token: Token<'a>,
}

impl Screen {
    pub fn day(day: DayDoc, words: DayWords) -> Screen {
        Screen::Day(Box::new(Day { day, words }))
    }

    pub fn locked(refusal: &Refusal) -> Screen {
        Screen::Locked(refusal.message().to_owned())
    }
}

pub fn port_taken(port: u16) -> Refusal {
    Refusal::new(
        RefusalCode::PortTaken,
        format!("port {port} is taken: give another with --port, or none for a free one"),
    )
}
