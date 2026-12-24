use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_views::day_text::PageWords;
use schemars::JsonSchema;
use serde::Serialize;

use crate::page::PageScreen;

/// What `/api/day` and `/api/page` answer: the day or a page, or what cannot be read, the store or the page, as the
/// command line says it, the remedy included.
#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Screen {
    Day(Box<PageWords>),
    Page(Box<PageScreen>),
    Locked(String),
    Absent(String),
    Unreadable(String),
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
    pub fn day(words: PageWords) -> Screen {
        Screen::Day(Box::new(words))
    }

    pub fn page(page: PageScreen) -> Screen {
        Screen::Page(Box::new(page))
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
