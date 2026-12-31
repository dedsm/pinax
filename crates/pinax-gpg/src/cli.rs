use std::ffi::OsString;

use pinax_encryption::ports::{GpgError, KeyHere, Keyring};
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

    // D-042
    fn keys_here(&self) -> Vec<KeyHere> {
        let args = ["--batch", "--dry-run", "--with-colons", "--list-secret-keys"];
        match Command::new(self.tool.program()).args(args).run() {
            RunOutcome::Ok(out) => keys_in(&String::from_utf8_lossy(&out.stdout)),
            _ => Vec::new(),
        }
    }
}

const CANNOT_BE_USED: [&str; 4] = ["r", "e", "d", "i"];

const ENCRYPTS: char = 'e';

const SECRET_PART_IS_AWAY: &str = "#";

struct Listed {
    key: KeyHere,
    is_used: bool,
    opens: bool,
}

// D-102
fn keys_in(listing: &str) -> Vec<KeyHere> {
    let mut keys: Vec<Listed> = Vec::new();
    for line in listing.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        let field = |at: usize| fields.get(at).copied().unwrap_or_default();
        let is_used = !CANNOT_BE_USED.contains(&field(1));
        if field(0) == "sec" {
            let key = KeyHere { fingerprint: String::new(), name: String::new(), address: String::new() };
            keys.push(Listed { key, is_used, opens: false });
        }
        let Some(Listed { key, opens, .. }) = keys.last_mut() else { continue };
        match field(0) {
            "sec" | "ssb" => *opens |= is_used && field(11).contains(ENCRYPTS) && field(14) != SECRET_PART_IS_AWAY,
            "fpr" if key.fingerprint.is_empty() => key.fingerprint = field(9).to_owned(),
            "uid" if key.name.is_empty() && key.address.is_empty() => (key.name, key.address) = whose(field(9)),
            _ => {}
        }
    }
    keys.into_iter().filter(|listed| listed.is_used && listed.opens).map(|listed| listed.key).collect()
}

fn whose(person: &str) -> (String, String) {
    let person = person.replace("\\x3a", ":").replace("\\x5c", "\\");
    match person.strip_suffix('>').and_then(|person| person.rsplit_once('<')) {
        Some((name, address)) => (name.trim().to_owned(), address.to_owned()),
        None => (person, String::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_that_can_encrypt_is_named_by_its_first_person_and_one_that_cannot_is_left_out() {
        let listing = "sec:u:255:22:AA:1:::u:::scESC:::+::ed25519:::0:\nfpr:::::::::F1:\ngrp:::::::::G:\n\
                       uid:u::::1::H::Robin Vale <robin@example.org>::::::::::0:\nuid:u::::1::H::Another::::::::::0:\n\
                       ssb:u:255:18:BB:1::::::e:::+::cv25519::\nfpr:::::::::F2:\n\
                       sec:e:255:22:CC:1:::u:::scESC:::+:::::0:\nfpr:::::::::F3:\nuid:e::::1::H::Old::::::::::0:\n\
                       sec:u:255:22:DD:1:::u:::scSC:::+:::::0:\nfpr:::::::::F4:\nuid:u::::1::H::Signs::::::::::0:\n";
        let robin = KeyHere {
            fingerprint: "F1".to_owned(),
            name: "Robin Vale".to_owned(),
            address: "robin@example.org".to_owned(),
        };
        assert_eq!(keys_in(listing), [robin]);
        assert_eq!(keys_in(""), []);
    }

    #[test]
    fn a_key_whose_part_that_decrypts_is_not_here_is_left_out() {
        let of = |primary: &str, encrypts: &str| {
            let listing = format!(
                "sec:u:255:22:AA:1:::u:::scESC:::{primary}::ed25519:::0:\nfpr:::::::::F1:\nuid:u::::1::H::Robin::::::::::0:\n\
                 ssb:u:255:22:CC:1::::::s:::+::ed25519::\nssb:u:255:18:BB:1::::::e:::{encrypts}::cv25519::\n"
            );
            keys_in(&listing).len()
        };
        assert_eq!([of("#", "#"), of("+", "#")], [0, 0]);
        assert_eq!([of("#", "+"), of("+", "+"), of("+", "D2760001240102000006")], [1, 1, 1]);
    }

    #[test]
    fn who_a_key_is_of_is_told_as_a_name_and_an_address() {
        let of = |name: &str, address: &str| (name.to_owned(), address.to_owned());
        assert_eq!(whose("Robin Vale (work) <robin@example.org>"), of("Robin Vale (work)", "robin@example.org"));
        assert_eq!(whose("<robin@example.org>"), of("", "robin@example.org"));
        assert_eq!(whose("Robin\\x3a Vale"), of("Robin: Vale", ""));
    }

    #[test]
    fn a_gpg_that_is_not_there_is_named() {
        let tool = Tool::find("gpg", "PINAX_GPG", Some(std::ffi::OsStr::new("/nonexistent/gpg")), None);
        let why = GpgCli::new(tool, None).decrypt(b"x", true).expect_err("no gpg");
        assert_eq!(why, GpgError::Failed("/nonexistent/gpg: not found".to_owned()));
    }
}
