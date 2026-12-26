use schemars::JsonSchema;
use serde::Serialize;

use super::screen::{Laid, PageScreen};
use crate::meetings::Shows;
use crate::shared::curtain::Shareable;

/// A meeting's page shown alone, in the one window that asked for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(rename = "AloneShown")]
#[serde(transparent)]
pub struct AloneShown<S>(pub(crate) S);

impl<S> Shareable for AloneShown<S> {
    fn may_be_shown(&self) -> bool {
        true
    }
}

impl PageScreen {
    pub(crate) fn alone(self, asked: Shows) -> Option<PageScreen> {
        let PageScreen { title, laid, .. } = self;
        let Laid::Sheet(sheet) = laid else { return None };
        Some(PageScreen {
            picked: title.clone(),
            title,
            retitled: None,
            tab: None,
            list: None,
            is_page: true,
            takes_notes: false,
            version: None,
            laid: Laid::Sheet(Box::new(sheet.alone(asked)?)),
        })
    }
}
