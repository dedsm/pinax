use std::fmt;
use std::io::Write;

use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::store::{StoreFiles, StoreWriter};

use crate::fixed::PASSWORD_FILE;
use crate::keys::key_path;
use crate::ports::{Ask, GitCrypt, NotOpened, Passwords, RepoProbe};
use crate::state::{CryptState, UNLOCK_COMMAND};
use crate::unlock::Said;

const TRIES: usize = 3;

const EASY_BELOW_THESE_GUESSES_LOG10: f64 = 10.0;

const LOCKED_MAX: usize = 64 * 1024;

const OFFERED: &str = "Press Enter to take them, or type a password of your own: ";

const EASY_TO_GUESS: &str = "That password is easy to guess, and who gets a copy of the store can try passwords for as \
                             long as they like.";

#[derive(Clone, Copy)]
pub struct StorePassword<'a> {
    pub repo: &'a dyn RepoProbe,
    pub files: &'a dyn StoreFiles,
    pub writer: &'a dyn StoreWriter,
    pub gitcrypt: &'a dyn GitCrypt,
    pub passwords: &'a dyn Passwords,
    pub ask: Option<Ask<'a>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Given {
    in_place_of_another: bool,
}

impl fmt::Display for Given {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the store has a password now, and its key locked with it is in {PASSWORD_FILE}: commit that file\n  \
             pinax commit {PASSWORD_FILE}"
        )?;
        if self.in_place_of_another {
            f.write_str(
                "\nA copy of the store from before, its history here among them, still opens with the old password.",
            )?;
        }
        Ok(())
    }
}

fn unavailable(message: String) -> Refusal {
    Refusal::new(RefusalCode::KeyUnavailable, message)
}

fn not_typed(why: String) -> Refusal {
    unavailable(format!("no password was typed ({why}): nothing was changed"))
}

fn offer(words: &str) -> String {
    format!(
        "Six words chosen at random make a strong password:\n\n    {words}\n\nWrite them down, or keep them in a \
         password manager: nobody can set the password again if it is lost.\n{OFFERED}"
    )
}

pub fn is_easy(passwords: &dyn Passwords, password: &str) -> bool {
    passwords.guesses_log10(password) < EASY_BELOW_THESE_GUESSES_LOG10
}

impl<'a> StorePassword<'a> {
    fn terminal(&self, command: &str) -> Result<Ask<'a>, Refusal> {
        self.ask.ok_or_else(|| {
            unavailable(format!(
                "a password is typed by a person, at a terminal, and there is none here: run `{command}` in one"
            ))
        })
    }

    pub fn choose(&self, command: &str, notes: &mut dyn Write) -> Result<String, Refusal> {
        let ask = self.terminal(command)?;
        let words = self.passwords.words();
        let mut question = offer(&words);
        for _ in 0..TRIES {
            let typed = ask(&question).map_err(not_typed)?;
            if typed.is_empty() {
                return Ok(words);
            }
            if ask("Type it again: ").map_err(not_typed)? == typed {
                if is_easy(self.passwords, &typed) {
                    let _ = writeln!(notes, "{EASY_TO_GUESS}");
                }
                return Ok(typed);
            }
            let _ = writeln!(notes, "The two are not the same.");
            OFFERED.clone_into(&mut question);
        }
        Err(unavailable("the two passwords typed differ, three times over: nothing was changed".to_owned()))
    }

    pub fn keep(&self, password: &str) -> Result<(), Refusal> {
        let here = self.repo.git_dir().ok_or_else(|| "git cannot say where the repository is".to_owned());
        let key = here
            .and_then(|dir| self.gitcrypt.read_key(&key_path(&dir)))
            .map_err(|why| unavailable(format!("this checkout's key cannot be read ({why})")))?;
        let locked = self
            .passwords
            .lock(&key, password)
            .map_err(|why| unavailable(format!("the key could not be locked with the password ({why})")))?;
        if self.passwords.open(&locked, password).as_ref() != Ok(&key) {
            return Err(unavailable("the key locked with the password does not open with it: it was not kept".into()));
        }
        self.writer
            .write(&PASSWORD_FILE, &locked)
            .map_err(|why| Refusal::new(RefusalCode::BadValue, format!("{PASSWORD_FILE}: cannot be written ({why})")))
    }

    pub fn give(&self, state: &CryptState, command: &str, notes: &mut dyn Write) -> Result<Given, Refusal> {
        let code = match state {
            CryptState::Unlocked => None,
            CryptState::Locked(_) => Some(RefusalCode::StoreLocked),
            CryptState::Plain => Some(RefusalCode::StorePlain),
            CryptState::Off => Some(RefusalCode::NotARepository),
        };
        if let Some(code) = code {
            return Err(Refusal::new(code, state.message().unwrap_or_else(|| state.detail())));
        }
        let password = self.choose(command, notes)?;
        let in_place_of_another = self.files.read_prefix(&PASSWORD_FILE, 0).is_ok();
        self.keep(&password)?;
        Ok(Given { in_place_of_another })
    }

    pub fn opened_with(&self, password: &str) -> Result<Vec<u8>, NotOpened> {
        self.passwords.open(&self.locked_key(), password)
    }

    fn locked_key(&self) -> Vec<u8> {
        self.files.read_prefix(&PASSWORD_FILE, LOCKED_MAX).unwrap_or_default()
    }

    pub(crate) fn key(&self, no_gpg_key: Option<&Refusal>, said: &mut dyn FnMut(Said)) -> Result<Vec<u8>, Refusal> {
        let locked = self.locked_key();
        if !self.passwords.is_locked(&locked) {
            return Err(unavailable(format!(
                "{PASSWORD_FILE} is not a key locked with a password: nothing was changed"
            )));
        }
        let ask = self.terminal(UNLOCK_COMMAND).map_err(|refused| match no_gpg_key {
            Some(why) => {
                unavailable(format!("{why}\nIts password opens this store too: run `{UNLOCK_COMMAND}` in a terminal"))
            }
            None => refused,
        })?;
        if let Some(why) = no_gpg_key {
            said(Said::NoGpgKey(why.to_string()));
        }
        for _ in 0..TRIES {
            match self.passwords.open(&locked, &ask("The store's password: ").map_err(not_typed)?) {
                Ok(key) => return Ok(key),
                Err(NotOpened::WrongPassword) => said(Said::NotThePassword),
                Err(NotOpened::Failed(why)) => {
                    return Err(unavailable(format!("{PASSWORD_FILE} cannot be opened ({why}): nothing was changed")));
                }
            }
        }
        Err(unavailable("the password typed is not this store's, three times over: nothing was changed".to_owned()))
    }
}
