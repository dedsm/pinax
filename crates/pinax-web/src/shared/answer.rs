use std::borrow::Cow;

use form_urlencoded::parse;
use pinax_views::contract::{NonAscii, dumps};
use serde::Serialize;

use crate::shared::curtain::Shareable;
use crate::shared::stream::Opening;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub query: Option<String>,
    pub host: Option<String>,
    pub origin: Option<String>,
    pub fetched_from: Option<String>,
    pub authorization: Option<String>,
    pub opens: Option<String>,
    pub body: Vec<u8>,
}

impl Request {
    pub(crate) fn given(&self, name: &str) -> Option<String> {
        let query = self.query.as_deref()?;
        parse(query.as_bytes()).find(|(given, _)| given == name).map(|(_, value)| value.into_owned())
    }

    pub(crate) fn is_given(&self, name: &str) -> bool {
        self.given(name).as_deref() == Some("true")
    }
}

pub enum Reply {
    Answer(Answer),
    Held,
    Later(Box<dyn FnOnce() -> Reply + Send>),
    Stream(Opening),
}

pub trait App {
    fn takes_a_body(&self, head: &Request) -> bool;
    fn answer(&mut self, request: &Request) -> Reply;
    fn changed(&mut self);
    fn rang(&mut self) {}
    fn is_over(&self) -> bool {
        false
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ok,
    Nothing,
    Unreadable,
    Refused,
    NotFound,
    WrongMethod,
}

impl Status {
    pub fn code(self) -> u16 {
        match self {
            Status::Ok => 200,
            Status::Nothing => 204,
            Status::Unreadable => 400,
            Status::Refused => 403,
            Status::NotFound => 404,
            Status::WrongMethod => 405,
        }
    }
}

pub struct File {
    pub kind: String,
    pub bytes: &'static [u8],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub status: Status,
    pub kind: Cow<'static, str>,
    pub body: Cow<'static, [u8]>,
    pub(crate) is_named_by_its_bytes: bool,
}

const NAMED_BY_THEIR_BYTES: &str = "assets/";

const KEPT_FOR_GOOD: (&str, &str) = ("cache-control", "max-age=31536000, immutable");

const HEADERS: [(&str, &str); 6] = [
    (
        "content-security-policy",
        "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src \
         'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
    ),
    ("cache-control", "no-store"),
    ("cross-origin-opener-policy", "same-origin"),
    ("cross-origin-resource-policy", "same-origin"),
    ("referrer-policy", "no-referrer"),
    ("x-content-type-options", "nosniff"),
];

pub fn headers(reply: Option<&Reply>) -> [(&'static str, &'static str); 6] {
    let is_kept = matches!(reply, Some(Reply::Answer(answer)) if answer.is_named_by_its_bytes);
    HEADERS.map(|header| if is_kept && header.0 == KEPT_FOR_GOOD.0 { KEPT_FOR_GOOD } else { header })
}

impl Answer {
    pub(crate) fn file(file: File, path: &str) -> Answer {
        let is_named_by_its_bytes = path.starts_with(NAMED_BY_THEIR_BYTES);
        Answer { status: Status::Ok, kind: file.kind.into(), body: file.bytes.into(), is_named_by_its_bytes }
    }

    pub(crate) fn json<T: Serialize + Shareable>(value: &T, is_hidden: bool) -> Answer {
        if is_hidden && !value.may_be_shown() {
            return Answer::no(Status::NotFound);
        }
        let body = dumps(value, NonAscii::Keep).into_bytes().into();
        Answer { status: Status::Ok, kind: "application/json".into(), body, is_named_by_its_bytes: false }
    }

    pub fn nothing_yet() -> Answer {
        Answer::no(Status::Nothing)
    }

    pub(crate) fn no(status: Status) -> Answer {
        let said: &'static [u8] = match status {
            Status::Ok | Status::Nothing => b"",
            Status::Unreadable => b"not understood\n",
            Status::Refused => b"refused\n",
            Status::NotFound => b"nothing here\n",
            Status::WrongMethod => b"not asked that way\n",
        };
        Answer { status, kind: "text/plain; charset=utf-8".into(), body: said.into(), is_named_by_its_bytes: false }
    }
}
