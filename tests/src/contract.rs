//! The contracts' published output. Every `--json` document a test reads that names a contract (its `schema` key) is
//! validated against that contract's schema, derived from its type and printed by the `pinax-schemas` binary, which
//! `scripts/dev` writes at `PINAX_SCHEMAS` (`jsonschema`, D-003). And each is held to its golden, byte for byte, under
//! `tests/fixtures/golden/` (brain's `tests/golden/`, renamed by the glossary's table), as an `insta` snapshot.

use std::collections::BTreeMap;
use std::fs;
use std::sync::OnceLock;

use serde_json::Value;

use crate::fixture;

/// Every contract's schema, by its id, as `pinax-schemas` printed them.
fn schemas() -> &'static BTreeMap<String, Value> {
    static SCHEMAS: OnceLock<BTreeMap<String, Value>> = OnceLock::new();
    SCHEMAS.get_or_init(|| {
        let path = std::env::var_os("PINAX_SCHEMAS")
            .unwrap_or_else(|| panic!("PINAX_SCHEMAS names no file: run the tests through scripts/dev"));
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading PINAX_SCHEMAS: {e}"));
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("PINAX_SCHEMAS is no JSON object of schemas: {e}"))
    })
}

/// When `doc` names a contract in its `schema` key, `doc` is valid against that contract's schema.
#[track_caller]
pub(crate) fn validate(doc: &Value) {
    let Some(id) = doc.get("schema").and_then(Value::as_str) else { return };
    let schema = schemas().get(id).unwrap_or_else(|| panic!("{id} is no contract pinax-schemas prints"));
    let validator = jsonschema::validator_for(schema).unwrap_or_else(|e| panic!("the schema of {id}: {e}"));
    let errors: Vec<String> = validator.iter_errors(doc).map(|e| format!("{} at {}", e, e.instance_path())).collect();
    assert!(errors.is_empty(), "the document is not a valid {id}:\n{}", errors.join("\n"));
}

/// The schema of contract `id` (`pinax.day/1`), as `pinax-schemas` printed it.
#[track_caller]
pub fn schema(id: &str) -> Value {
    schemas().get(id).cloned().unwrap_or_else(|| panic!("{id} is no contract pinax-schemas prints"))
}

/// insta reads switches that make a mismatch pass (`force_pass`) or rewrite the golden and pass (`update: always`,
/// `unseen`, `force`) from a config file at the workspace root and from `INSTA_*` variables, neither of which is a test
/// path the gate lists. A golden is only a judge when none of them is set, so each is refused here, in the harness,
/// which the gate does list. `scripts/dev` pins the variables too.
#[track_caller]
fn insta_judges() {
    let root = crate::checkout();
    for config in [".config/insta.yaml", "insta.yaml", ".insta.yaml"] {
        assert!(
            !root.join(config).exists(),
            "{config} at the workspace root would set how goldens are judged: remove it"
        );
    }
    let var = |name: &str| std::env::var(name).ok();
    assert!(var("INSTA_WORKSPACE_ROOT").is_none(), "INSTA_WORKSPACE_ROOT moves where insta reads its config: unset it");
    assert!(matches!(var("INSTA_FORCE_PASS").as_deref(), None | Some("0")), "INSTA_FORCE_PASS passes every golden");
    for name in ["INSTA_FORCE_UPDATE", "INSTA_FORCE_UPDATE_SNAPSHOTS"] {
        assert!(var(name).as_deref() != Some("1"), "{name} rewrites the goldens");
    }
    let update = var("INSTA_UPDATE");
    assert!(
        matches!(update.as_deref(), None | Some("no" | "new" | "auto")),
        "INSTA_UPDATE={} rewrites a golden and passes: run with INSTA_UPDATE=no",
        update.unwrap_or_default()
    );
}

/// `actual` is the golden `name`, `tests/fixtures/golden/<name>.snap`; a document it holds is valid against its contract.
#[track_caller]
pub fn golden(name: &str, actual: &str) {
    insta_judges();
    if let Ok(doc) = serde_json::from_str::<Value>(actual) {
        validate(&doc);
    }
    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(fixture("golden"));
    settings.set_prepend_module_to_snapshot(false);
    settings.bind(|| insta::assert_snapshot!(name, actual));
}
