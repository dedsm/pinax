use std::collections::BTreeSet;

use pinax_kernel::relpath::RelPath;
use pinax_links::resolved::Files;
use pinax_views::task_text::TaskWords;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::body::{Piece, Templates, laid_out_without};
use crate::shared::curtain::{Shareable, shareable};

/// A task's screen: what is said of it, and its notes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TaskScreen {
    #[serde(flatten)]
    pub words: TaskWords,
    pub notes: Vec<Piece>,
}

shareable! {
    TaskScreen => false,
}

impl TaskScreen {
    pub fn new(words: TaskWords, notes: Option<&str>, private: &BTreeSet<RelPath>, files: &Files) -> TaskScreen {
        let notes = laid_out_without(private, notes.unwrap_or_default(), files, &Templates::default());
        TaskScreen { words, notes }
    }
}
