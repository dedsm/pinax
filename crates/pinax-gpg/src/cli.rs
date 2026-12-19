//! gpg, found as its tool says (PINAX_GPG > the path the build baked in > PATH), run on a recipient file's bytes:
//! `gpg --quiet [--batch] --decrypt`, the file on its stdin and the store's key on its stdout. gpg runs with the
//! caller's environment (GNUPGHOME, GPG_TTY, the agent's socket), so the person's own keys and pinentry answer.

use std::ffi::OsString;

use pinax_encryption::ports::Keyring;
use pinax_exec::run::{Command, RunOutcome};
use pinax_exec::tool::Tool;

/// gpg as a recipient file is decrypted with.
pub struct GpgCli {
    tool: Tool,
}

impl GpgCli {
    /// gpg as `tool` finds it.
    pub fn new(tool: Tool) -> GpgCli {
        GpgCli { tool }
    }
}

impl Keyring for GpgCli {
    fn decrypt(&self, ciphertext: &[u8], batch: bool) -> Result<Vec<u8>, String> {
        let mut args: Vec<OsString> = vec!["--quiet".into()];
        if batch {
            args.push("--batch".into());
        }
        args.push("--decrypt".into());
        match Command::new(self.tool.program()).args(args).stdin(ciphertext.to_vec()).run() {
            RunOutcome::Ok(out) => Ok(out.stdout),
            other => Err(other.detail().unwrap_or("gpg failed").to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gpg_that_is_not_there_is_named() {
        let tool = Tool::find("gpg", "PINAX_GPG", Some(std::ffi::OsStr::new("/nonexistent/gpg")), None);
        let why = GpgCli::new(tool).decrypt(b"x", true).expect_err("no gpg");
        assert!(why.contains("/nonexistent/gpg"), "{why}");
    }
}
