//! The gpg adapter: the one place gpg runs, behind the encryption context's Keyring port; it only decrypts a store's GPG
//! recipient file, since git-crypt checks the key it encrypts to itself (D-018).

pub mod cli;
