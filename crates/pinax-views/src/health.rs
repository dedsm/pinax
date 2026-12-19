//! pinax.health/1 (brain.py 9673–9694 `_health`'s document; brain's `schemas/brain.health.v1.json`): the document
//! `pinax health --json` prints. Its tokens (those of the class asked for) and sources are the day's, from the same
//! briefing; `issues` names each token's key and detail; `hook` is the session hook's text of those tokens, without
//! the `store:` line; `ok` is whether there is no token. A machine with no store has none, and its sources are off.

use pinax_attention::briefing::Sources;
use pinax_attention::token::Token;
use schemars::JsonSchema;
use serde::Serialize;

use crate::contract::{Contract, SchemaName};
use crate::day::{SourcesJson, TokenJson};
use crate::head::Made;

/// A token's key and its detail.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct IssueJson {
    pub key: String,
    pub detail: String,
}

/// pinax.health/1: the store's vitals and the workload's tokens.
#[derive(Serialize, JsonSchema)]
pub struct HealthDoc {
    pub schema: SchemaName<HealthDoc>,
    pub date: String,
    pub ok: bool,
    pub tokens: Vec<TokenJson>,
    pub issues: Vec<IssueJson>,
    pub sources: SourcesJson,
    pub hook: String,
}

impl Contract for HealthDoc {
    const NAME: &'static str = "pinax.health";
    const MAJOR: u32 = 1;
}

impl HealthDoc {
    /// The document of `tokens` and `sources`, made at `made`, the hook saying `hook`.
    pub fn new(made: Made, tokens: &[Token], sources: &Sources, hook: String) -> HealthDoc {
        HealthDoc {
            schema: SchemaName::default(),
            date: made.date,
            ok: tokens.is_empty(),
            tokens: tokens.iter().map(TokenJson::of).collect(),
            issues: tokens
                .iter()
                .map(|t| IssueJson { key: t.key.name().to_owned(), detail: t.detail.clone() })
                .collect(),
            sources: SourcesJson::of(sources),
            hook,
        }
    }
}
