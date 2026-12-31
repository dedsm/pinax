use std::io::Read;

use age::armor::ArmoredReader;
use age::scrypt::{Identity, Recipient};
use age::secrecy::SecretString;
use age::{DecryptError, Decryptor};
use pinax_encryption::ports::{NotOpened, Passwords};
use rand::rand_core::UnwrapErr;
use rand::rngs::SysRng;
use rand::seq::IndexedRandom;
use zxcvbn::zxcvbn;

// D-099
const LONG_LIST: &str = include_str!("../data/eff-long.txt");

const WORDS: usize = 6;

const WORK_OF_AGE_S_OWN_PROGRAM: u8 = 18;

const MOST_WORK_AGE_S_OWN_PROGRAM_TAKES: u8 = 22;

pub struct Age;

impl Passwords for Age {
    fn lock(&self, key: &[u8], password: &str) -> Result<Vec<u8>, String> {
        let mut recipient = Recipient::new(SecretString::from(password));
        recipient.set_work_factor(WORK_OF_AGE_S_OWN_PROGRAM);
        age::encrypt_and_armor(&recipient, key).map(String::into_bytes).map_err(|why| why.to_string())
    }

    fn open(&self, locked: &[u8], password: &str) -> Result<Vec<u8>, NotOpened> {
        let mut identity = Identity::new(SecretString::from(password));
        identity.set_max_work_factor(MOST_WORK_AGE_S_OWN_PROGRAM_TAKES);
        age::decrypt(&identity, locked).map_err(|why| match why {
            DecryptError::DecryptionFailed | DecryptError::KeyDecryptionFailed => NotOpened::WrongPassword,
            why => NotOpened::Failed(why.to_string()),
        })
    }

    fn is_locked(&self, bytes: &[u8]) -> bool {
        let mut file = Vec::new();
        bytes.starts_with(b"-----BEGIN")
            && ArmoredReader::new(bytes).read_to_end(&mut file).is_ok()
            && Decryptor::new(file.as_slice()).is_ok_and(|age| age.is_scrypt())
    }

    fn words(&self) -> String {
        let list: Vec<&str> = LONG_LIST.lines().collect();
        let mut system = UnwrapErr(SysRng);
        let chosen: Vec<&str> = (0..WORDS).filter_map(|_| list.choose(&mut system).copied()).collect();
        chosen.join(" ")
    }

    fn guesses_log10(&self, password: &str) -> f64 {
        zxcvbn(password, &[]).guesses_log10()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &[u8] = b"\0GITCRYPTKEY\0\0\0\x02rest";

    #[test]
    fn a_key_locked_with_a_password_is_opened_by_it_alone() {
        let locked = Age.lock(KEY, "nine herons").expect("locked");
        assert!(Age.is_locked(&locked));
        assert_eq!(Age.open(&locked, "nine herons").as_deref(), Ok(KEY));
        assert_eq!(Age.open(&locked, "ten herons"), Err(NotOpened::WrongPassword));
        assert!(matches!(Age.open(KEY, "nine herons"), Err(NotOpened::Failed(_))));
    }

    #[test]
    fn six_words_take_more_guesses_than_what_people_choose() {
        let words = Age.words();
        assert_eq!(words.split(' ').count(), WORDS, "{words}");
        assert!(Age.guesses_log10("password") < Age.guesses_log10("sunshine1"));
        assert!(Age.guesses_log10("sunshine1") < 10.0 && Age.guesses_log10(&words) > 10.0, "{words}");
    }
}
