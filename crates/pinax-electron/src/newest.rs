use std::ffi::OsString;

use pinax_exec::tool::Tool;
use pinax_lifecycle::newest::{Release, address};
use pinax_lifecycle::ports::Newest;
use serde::Deserialize;

use crate::curl::Curl;

const FOR_HALF_A_MINUTE: [&str; 2] = ["--max-time", "30"];

pub struct OnGitHub {
    curl: Curl,
}

#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    body: Option<String>,
}

impl OnGitHub {
    pub fn new(curl: Tool, path: Option<OsString>) -> OnGitHub {
        OnGitHub { curl: Curl::new(curl, path) }
    }
}

impl Newest for OnGitHub {
    fn asked(&self) -> Option<Release> {
        let address = address();
        let args = FOR_HALF_A_MINUTE.into_iter().chain([address.as_str()]);
        let answer: Answer = serde_json::from_slice(&self.curl.asks(args.map(str::as_ref)).ok()?.ok()?).ok()?;
        Release::parse(&answer.tag_name, &answer.body.unwrap_or_default())
    }
}
