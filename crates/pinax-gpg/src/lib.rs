//! The gpg adapter: the one place gpg runs, behind the encryption context's Keyring port. It decrypts a store's GPG
//! recipient file (the store's key, encrypted to one GPG key) and does nothing else: no key is listed, resolved or
//! checked here, since git-crypt checks the key it encrypts to itself (D-018).

pub mod cli;
