use std::ffi::OsString;

use pinax_encryption::ports::{GpgError, Keyring};
use pinax_exec::run::{Command, RunOutcome};
use pinax_exec::tool::Tool;

pub struct GpgCli {
    tool: Tool,
    path: Option<OsString>,
}

impl GpgCli {
    pub fn new(tool: Tool, path: Option<OsString>) -> GpgCli {
        GpgCli { tool, path }
    }
}

impl Keyring for GpgCli {
    fn decrypt(&self, ciphertext: &[u8], batch: bool) -> Result<Vec<u8>, GpgError> {
        let mut args: Vec<OsString> = vec!["--quiet".into()];
        if batch {
            args.push("--batch".into());
        }
        args.push("--decrypt".into());
        match Command::new(self.tool.program()).args(args).stdin(ciphertext.to_vec()).run() {
            RunOutcome::Ok(out) => Ok(out.stdout),
            other => Err(match self.tool.missing(self.path.as_deref()) {
                Some(missing) if other.did_not_run() => GpgError::NotHere(missing.to_string()),
                _ => GpgError::Failed(other.detail().unwrap_or("gpg failed").to_owned()),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gpg_that_is_not_there_is_named() {
        let tool = Tool::find("gpg", "PINAX_GPG", Some(std::ffi::OsStr::new("/nonexistent/gpg")), None);
        let why = GpgCli::new(tool, None).decrypt(b"x", true).expect_err("no gpg");
        assert_eq!(why, GpgError::Failed("/nonexistent/gpg: not found".to_owned()));
    }
}
