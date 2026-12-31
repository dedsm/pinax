use data_encoding::BASE64URL_NOPAD;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use schemars::JsonSchema;
use serde::Serialize;
use subtle::ConstantTimeEq;

use crate::shared::answer::Request;
use crate::shared::curtain::{Shareable, shareable};
use crate::shared::ports::Secrets;

struct Secret(String);

impl Secret {
    fn drawn(secrets: &dyn Secrets) -> Result<Secret, String> {
        secrets.unguessable().map(|bytes| Secret(BASE64URL_NOPAD.encode(&bytes)))
    }

    fn is(&self, given: &str) -> bool {
        self.0.as_bytes().ct_eq(given.as_bytes()).into()
    }
}

pub const STREAM: &str = "pinax";

const HTTP_PORT: u16 = 80;

const KEY: usize = 43;

pub(crate) struct Next {
    pub(crate) address: String,
    pub(crate) key: String,
}

pub struct Door {
    port: u16,
    host: String,
    key: Option<Secret>,
    token: Secret,
}

impl Door {
    pub fn at(port: u16, secrets: &dyn Secrets) -> Result<Door, String> {
        let (key, token) = (Secret::drawn(secrets)?, Secret::drawn(secrets)?);
        let host = if port == HTTP_PORT { "127.0.0.1".to_owned() } else { format!("127.0.0.1:{port}") };
        Ok(Door { port, host, key: Some(key), token })
    }

    // D-108
    pub fn that_goes_on(port: u16, key: &str, secrets: &dyn Secrets) -> Result<Door, String> {
        if key.len() != KEY {
            return Err("no key was told on the standard input".to_owned());
        }
        Ok(Door { key: Some(Secret(key.to_owned())), ..Door::at(port, secrets)? })
    }

    pub(crate) fn of_the_next(&self, secrets: &dyn Secrets) -> Result<Next, String> {
        let Secret(key) = Secret::drawn(secrets)?;
        Ok(Next { address: format!("http://127.0.0.1:{}/computer#{key}", self.port), key })
    }

    pub fn address(&self) -> String {
        let key = self.key.as_ref().map_or("", |key| &key.0);
        format!("http://127.0.0.1:{}/#{key}", self.port)
    }

    pub(crate) fn is_ours(&self, request: &Request) -> bool {
        let here = format!("http://{}", self.host);
        let is_from_here =
            request.method == "GET" || request.fetched_from.as_ref().is_none_or(|site| site == "same-origin");
        let is_our_origin = request.origin.as_ref().is_none_or(|origin| *origin == here);
        request.host.as_ref() == Some(&self.host) && is_our_origin && is_from_here
    }

    pub(crate) fn admits_stream(&self, protocols: &str) -> bool {
        let mut offered = protocols.split(',').map(str::trim);
        offered.next() == Some(STREAM) && offered.next().is_some_and(|given| self.token.is(given))
    }

    pub(crate) fn exchange(&mut self, request: &Request) -> Option<&str> {
        self.key.take_if(|key| bearer(request).is_some_and(|given| key.is(given)))?;
        Some(&self.token.0)
    }

    pub(crate) fn admits(&self, request: &Request) -> bool {
        bearer(request).is_some_and(|given| self.token.is(given))
    }
}

fn bearer(request: &Request) -> Option<&str> {
    request.authorization.as_deref()?.strip_prefix("Bearer ")
}

/// What a key is exchanged for.
#[derive(Serialize, JsonSchema)]
pub struct Token<'a> {
    pub token: &'a str,
}

pub fn port_taken(port: u16) -> Refusal {
    Refusal::new(
        RefusalCode::PortTaken,
        format!("port {port} is taken: give another with --port, or none for a free one"),
    )
}

shareable! {
    Token<'_> => true,
}
