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

/// pinax.health/2: the store's vitals and the workload's tokens.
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
    const MAJOR: u32 = 2;
}

impl HealthDoc {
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
