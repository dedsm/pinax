use std::ffi::OsString;
use std::time::{SystemTime, UNIX_EPOCH};

use pinax_encryption::ports::{GpgError, KeyHere, Keyring};
use pinax_exec::run::{Command, Failure, RunOutcome};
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
        let mut args: Vec<OsString> = vec!["--quiet".into(), "--status-fd=2".into()];
        if batch {
            args.push("--batch".into());
        }
        args.push("--decrypt".into());
        match Command::new(self.tool.program()).args(args).stdin(ciphertext.to_vec()).run() {
            RunOutcome::Ok(out) => Ok(out.stdout),
            other => Err(match self.tool.missing(self.path.as_deref()) {
                Some(missing) if other.did_not_run() => GpgError::NotHere(missing.to_string()),
                _ => why_not(&other),
            }),
        }
    }

    // D-042
    fn keys_here(&self) -> Vec<KeyHere> {
        let args = ["--batch", "--dry-run", "--with-colons", "--list-secret-keys"];
        match Command::new(self.tool.program()).args(args).run() {
            RunOutcome::Ok(out) => keys_in(&String::from_utf8_lossy(&out.stdout), now()),
            _ => Vec::new(),
        }
    }
}

const STATUS: &str = "[GNUPG:] ";

const NOT_DECRYPTED: &str = "ERROR pkdecrypt_failed ";

const OF_THE_KEY: [u32; 3] = [7, 17, 54];

// D-042
fn why_not(ran: &RunOutcome) -> GpgError {
    let RunOutcome::Unavailable(Failure { exit: Some(_), stderr, detail, .. }) = ran else {
        return GpgError::Stopped(ran.detail().unwrap_or("gpg failed").to_owned());
    };
    let said = stderr.lines().map(str::trim).find(|line| !line.is_empty() && !line.starts_with(STATUS));
    let why = said.unwrap_or(if detail.starts_with(STATUS) { "gpg failed" } else { detail }).to_owned();
    let codes = stderr.lines().filter_map(|line| line.strip_prefix(STATUS)?.strip_prefix(NOT_DECRYPTED));
    let mut codes = codes.filter_map(|code| code.split(' ').next()?.parse::<u32>().ok());
    let is_the_key = codes.all(|code| OF_THE_KEY.contains(&(code & 0xffff)));
    if is_the_key { GpgError::Failed(why) } else { GpgError::Stopped(why) }
}

const CANNOT_BE_USED: [&str; 4] = ["r", "e", "d", "i"];

const ENCRYPTS: char = 'e';

const SECRET_PART_IS_AWAY: &str = "#";

struct Listed {
    key: KeyHere,
    is_used: bool,
    opens: bool,
    primary: Option<Part>,
    newest: Option<Part>,
}

#[derive(Clone, Copy)]
struct Part {
    made: u64,
    is_here: bool,
}

impl Listed {
    fn new(is_used: bool) -> Listed {
        let key = KeyHere {
            fingerprint: String::new(),
            name: String::new(),
            address: String::new(),
            opens_what_it_locks: false,
        };
        Listed { key, is_used, opens: false, primary: None, newest: None }
    }

    // D-042
    fn takes(&mut self, part: Part, is_primary: bool, now: u64) {
        self.opens |= part.is_here;
        if part.made > now {
            return;
        }
        if is_primary {
            self.primary = Some(part);
        } else if self.newest.is_none_or(|newest| part.made > newest.made) {
            self.newest = Some(part);
        }
    }

    fn here(self) -> Option<KeyHere> {
        let opens_what_it_locks = self.newest.or(self.primary).is_some_and(|part| part.is_here);
        (self.is_used && self.opens).then_some(KeyHere { opens_what_it_locks, ..self.key })
    }
}

// D-042
fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

// D-102
fn keys_in(listing: &str, now: u64) -> Vec<KeyHere> {
    let mut keys: Vec<Listed> = Vec::new();
    for line in listing.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        let field = |at: usize| fields.get(at).copied().unwrap_or_default();
        let is_used = !CANNOT_BE_USED.contains(&field(1));
        if field(0) == "sec" {
            keys.push(Listed::new(is_used));
        }
        let Some(listed) = keys.last_mut() else { continue };
        let key = &mut listed.key;
        match field(0) {
            "sec" | "ssb" if is_used && field(11).contains(ENCRYPTS) => {
                let part =
                    Part { made: field(5).parse().unwrap_or_default(), is_here: field(14) != SECRET_PART_IS_AWAY };
                listed.takes(part, field(0) == "sec", now);
            }
            "fpr" if key.fingerprint.is_empty() => key.fingerprint = field(9).to_owned(),
            "uid" if key.name.is_empty() && key.address.is_empty() => (key.name, key.address) = whose(field(9)),
            _ => {}
        }
    }
    keys.into_iter().filter_map(Listed::here).collect()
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
            opens_what_it_locks: true,
        };
        assert_eq!(keys_in(listing, 1), [robin]);
        assert_eq!(keys_in("", 1), []);
    }

    #[test]
    fn a_key_whose_part_that_decrypts_is_not_here_is_left_out() {
        let of = |primary: &str, encrypts: &str| {
            let listing = format!(
                "sec:u:255:22:AA:1:::u:::scESC:::{primary}::ed25519:::0:\nfpr:::::::::F1:\nuid:u::::1::H::Robin::::::::::0:\n\
                 ssb:u:255:22:CC:1::::::s:::+::ed25519::\nssb:u:255:18:BB:1::::::e:::{encrypts}::cv25519::\n"
            );
            keys_in(&listing, 1).len()
        };
        assert_eq!([of("#", "#"), of("+", "#")], [0, 0]);
        assert_eq!([of("#", "+"), of("+", "+"), of("+", "D2760001240102000006")], [1, 1, 1]);
    }

    #[test]
    fn a_key_opens_what_it_locks_when_its_newest_usable_part_is_here_or_with_none_its_first() {
        let of = |primary: &str, parts: &[(&str, u32, &str)]| {
            let parts: String = parts
                .iter()
                .map(|(is, made, at)| format!("ssb:{is}:255:18:B:{made}::::::e:::{at}::cv25519::\n"))
                .collect();
            let listing = format!("sec:u:2048:1:A:1:::u:::{primary}:::+:::23::0:\nfpr:::::::::F1:\n{parts}");
            keys_in(&listing, 5).first().map(|key| key.opens_what_it_locks)
        };
        let signs = "scESC";
        assert_eq!(of(signs, &[("u", 2, "+"), ("u", 3, "#")]), Some(false), "the newest is away");
        assert_eq!(of(signs, &[("u", 3, "#"), ("u", 2, "+")]), Some(false), "in whichever order");
        assert_eq!(of(signs, &[("u", 2, "#"), ("u", 3, "+")]), Some(true), "the newest is here");
        assert_eq!(of(signs, &[("u", 2, "+"), ("u", 2, "#")]), Some(true), "of two as new, the first");
        assert_eq!(of(signs, &[("u", 2, "#"), ("u", 2, "+")]), Some(false), "of two as new, the first");
        assert_eq!(of(signs, &[("u", 2, "+"), ("e", 3, "#"), ("r", 4, "#")]), Some(true), "none that cannot be used");
        assert_eq!(of(signs, &[("u", 2, "#"), ("e", 3, "+")]), None, "nothing that can be used is here");
        assert_eq!(of(signs, &[("u", 5, "+"), ("u", 6, "#")]), Some(true), "none of a day to come");
        assert_eq!(of(signs, &[("u", 5, "#"), ("u", 6, "+")]), Some(false), "none of a day to come");
        assert_eq!(of("escESC", &[("u", 2, "#")]), Some(false), "the first one is for what has no other");
        assert_eq!(of("escESC", &[("e", 2, "#")]), Some(true), "the first one, with no other to use");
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
        assert_eq!(why, GpgError::Stopped("/nonexistent/gpg: not found".to_owned()));
    }

    #[test]
    fn only_what_gpg_says_of_the_key_is_the_key() {
        let of = |stderr: &str| {
            why_not(&RunOutcome::Unavailable(Failure {
                detail: stderr.lines().next().unwrap_or("gpg: exit 2").to_owned(),
                exit: Some(2),
                stdout: Vec::new(),
                stderr: stderr.to_owned(),
            }))
        };
        let said = |code: u32, why: &str| {
            of(&format!(
                "[GNUPG:] NO_SECKEY 41771C4621626639\ngpg: public key decryption failed: {why}\n\
                 [GNUPG:] ERROR pkdecrypt_failed {code}\n[GNUPG:] DECRYPTION_FAILED\n"
            ))
        };
        let why = |why: &str| format!("gpg: public key decryption failed: {why}");
        assert_eq!(said(33_554_449, "No secret key"), GpgError::Failed(why("No secret key")));
        assert_eq!(said(83_886_179, "Operation cancelled"), GpgError::Stopped(why("Operation cancelled")));
        assert_eq!(said(67_108_949, "No pinentry"), GpgError::Stopped(why("No pinentry")));
        let no_message = "gpg: no valid OpenPGP data found.";
        assert_eq!(of(&format!("{no_message}\n[GNUPG:] NODATA 1\n")), GpgError::Failed(no_message.to_owned()));
        assert_eq!(of("[GNUPG:] NODATA 1\n"), GpgError::Failed("gpg failed".to_owned()));
        assert_eq!(of(""), GpgError::Failed("gpg: exit 2".to_owned()));
    }
}
