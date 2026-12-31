use std::ffi::{OsStr, OsString};

use pinax_exec::run::{Command, RunOutcome};
use pinax_exec::tool::Tool;

const BY_HTTPS_ALONE: [&str; 7] =
    ["--fail", "--silent", "--show-error", "--location", "--proto", "=https", "--tlsv1.2"];

pub(crate) const UNLESS_IT_STALLS: [&str; 6] =
    ["--connect-timeout", "30", "--speed-limit", "1000", "--speed-time", "60"];

#[derive(Clone)]
pub(crate) struct Curl {
    tool: Tool,
    path: Option<OsString>,
}

impl Curl {
    pub(crate) fn new(tool: Tool, path: Option<OsString>) -> Curl {
        Curl { tool, path }
    }

    pub(crate) fn asks<'a>(&self, args: impl IntoIterator<Item = &'a OsStr>) -> Result<RunOutcome, String> {
        if let Some(missing) = self.tool.missing(self.path.as_deref()) {
            return Err(missing.to_string());
        }
        Ok(Command::new(self.tool.program()).args(BY_HTTPS_ALONE).args(args).run())
    }
}
