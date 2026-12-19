//! G6: every commit message is a generated one (brain.py 2927–2950: `_message_text`, `_g6_ok`, `_check_commit_msg`).
//! The message is judged as git stores it: its trailing blank lines removed and nothing else (comment lines are kept:
//! git may store them). The forms a generated message takes are the kernel's message language.

use pinax_kernel::message::is_generated;

/// G6's refusal of a message that is not generated.
pub const NOT_GENERATED: &str =
    "commit messages are generated: run `pinax commit` without -m; the narrative goes in --log";

/// Whether `text`, a commit message as git stores it, is a generated one.
pub fn generated(text: &str) -> bool {
    let mut lines: Vec<&str> = text.split('\n').collect();
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    is_generated(&lines.join("\n"))
}

/// G6 on a commit message file, read as `read` says (its text, or why it could not be read): the error that refuses
/// it, or none.
pub fn commit_msg(read: Result<&str, &str>) -> Option<String> {
    match read {
        Ok(text) if generated(text) => None,
        Ok(_) => Some(NOT_GENERATED.to_owned()),
        Err(why) => Some(format!("cannot read the commit message ({why})")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_message_is_judged_as_git_stores_it() {
        for (text, want) in [
            ("store: 3 files\n\n", true),
            ("projects: 1 file", true),
            ("projects: 1 file\n \n\t\n", true),
            ("projects: 1 file\n\n# Conflicts:\n#\tlog.md", false),
            ("brain sync: reindex after rebase", false),
            ("", false),
        ] {
            assert_eq!(generated(text), want, "{text:?}");
        }
        assert_eq!(commit_msg(Ok("projects: 1 file\n")), None);
        assert_eq!(commit_msg(Ok("notes\n")).as_deref(), Some(NOT_GENERATED));
        assert_eq!(commit_msg(Err("gone")).as_deref(), Some("cannot read the commit message (gone)"));
    }
}
