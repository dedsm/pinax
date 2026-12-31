use std::io::{self, Write};

use pinax_commits::apart::{Becoming, Kept, NotKept, commit_files};
use pinax_commits::commit::Store;
use pinax_commits::hooks::require;
use pinax_commits::ports::Judged;
use pinax_gate::ports::StagedTree;

use super::Context;
use super::hook::sends_looked_at;

// D-098
pub fn committed(files: Vec<Becoming>, message: &str, cx: &Context<'_>) -> Result<Kept, NotKept> {
    let judge = |_: &dyn StagedTree| Judged { is_right: true, said: String::new() };
    let store = Store { files: cx.whole_files(), writer: cx.writer, generated: &[], judge: &judge };
    commit_files(files, message, &store, cx.git)
}

pub fn goes_out(left: Option<String>, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<()> {
    out.flush()?;
    if let Some(left) = left {
        writeln!(err, "pinax: {left}")?;
    }
    sends_looked_at(cx.git, require(cx.git), cx.hook_push, err);
    Ok(())
}
