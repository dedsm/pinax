use pinax_views::change::a_line;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Words the browser asks to capture, and the page they are about, if any.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CaptureAsked {
    pub text: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub about: Option<String>,
}

/// What the browser asks to do with a capture of the Inbox, named by its file and by the `mark` it was shown with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NoteAsked {
    pub path: String,
    pub mark: String,
    pub filed: Filed,
}

/// Where a capture goes: into the history of a page, into a project started from it, or `off` the Inbox alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Filed {
    History(String),
    Project(ProjectAsked),
    Off,
}

/// A project started from a capture: its title, the page it stands under and its first step, if any.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectAsked {
    pub title: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub under: Option<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub step: Option<String>,
}

impl Filed {
    fn read(self) -> Option<Filed> {
        Some(match self {
            Filed::Project(ProjectAsked { title, under, step }) => {
                let step = a_line(step.as_deref().unwrap_or_default())?;
                Filed::Project(ProjectAsked { title: a_line(&title)??, under, step })
            }
            filed => filed,
        })
    }
}

impl CaptureAsked {
    pub(crate) fn read(body: &[u8]) -> Option<CaptureAsked> {
        serde_json::from_slice(body).ok().filter(|asked: &CaptureAsked| !asked.text.trim().is_empty())
    }
}

impl NoteAsked {
    pub(crate) fn read(body: &[u8]) -> Option<NoteAsked> {
        let asked: NoteAsked = serde_json::from_slice(body).ok()?;
        Some(NoteAsked { filed: asked.filed.read()?, ..asked })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_done_with_a_capture_is_read_whole_or_not_at_all() {
        let read = |filed: &str| {
            let body = format!(r#"{{"path":"raw/inbox/a.md","mark":"m","filed":{filed}}}"#);
            NoteAsked::read(body.as_bytes()).map(|asked| asked.filed)
        };
        let project = |title: &str, step: Option<&str>| {
            let step = step.map(str::to_owned);
            Some(Filed::Project(ProjectAsked { title: title.to_owned(), under: None, step }))
        };
        assert_eq!(read(r#"{"project":{"title":" A ","under":null,"step":" b "}}"#), project("A", Some("b")));
        assert_eq!(read(r#"{"project":{"title":"A","under":null,"step":"  "}}"#), project("A", None));
        assert_eq!(read(r#""off""#), Some(Filed::Off));
        for bad in [
            r#"{"project":{"title":" ","under":null,"step":null}}"#,
            r#"{"project":{"title":"A\nB","under":null,"step":null}}"#,
            r#"{"project":{"title":"A","under":null,"step":"b\nc"}}"#,
            r#"{"project":{"title":"A","under":null}}"#,
            r#"{"history":"a.md","off":null}"#,
        ] {
            assert_eq!(read(bad), None, "{bad}");
        }
        assert_eq!(CaptureAsked::read(br#"{"text":" \n","about":null}"#), None);
        assert!(CaptureAsked::read(br#"{"text":"a\nb","about":null}"#).is_some());
    }
}
