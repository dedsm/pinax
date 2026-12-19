//! `pinax encrypt --verify-key`: each GPG recipient of the store (`.git-crypt/keys/default/0/*.gpg`), decrypted by gpg,
//! must give the key this checkout holds; gpg is found as PINAX_GPG > the path the build baked in > PATH (brain.py's
//! `_encrypt_verify_key`; brain's test_slow_encryption InitWithGpg case, whose store `pinax init --gpg-key` makes in
//! ST24: here git-crypt's `add-gpg-user` makes it).

use pinax_spec::{RECIPIENTS, Sandbox, on_path};

/// Makes the store an unlocked one whose key is encrypted to a new GnuPG key: that key's fingerprint.
fn gpg_store(s: &Sandbox) -> String {
    s.gpg_store_at(&s.store())
}

fn opens(fpr: &str) -> String {
    format!("{fpr}.gpg: decrypts to this checkout's key\n")
}

#[test]
fn each_recipient_that_gives_this_checkouts_key_is_named() {
    let s = Sandbox::new();
    let main = gpg_store(&s);
    let second = s.gpg_key("second");
    s.add_recipient_at(&s.store(), &second);
    let run = s.pinax(&["encrypt", "--verify-key"]).ok();
    let mut want = [main, second];
    want.sort();
    assert_eq!(run.stdout, want.iter().map(|f| opens(f)).collect::<String>());
}

#[test]
fn a_recipient_that_holds_another_stores_key_is_named() {
    let s = Sandbox::new();
    let fpr = gpg_store(&s);
    // Another store's key, encrypted to the same GnuPG key, in this store's recipient file.
    let other = s.root().join("other");
    s.crypt_store_at(&other);
    let rel = s.add_recipient_at(&other, &fpr);
    let bytes = std::fs::read(other.join(&rel)).expect("setting up the test: the other recipient file");
    s.write_bytes(&rel, &bytes);
    let run = s.pinax(&["encrypt", "--verify-key"]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(run.said(), [format!("pinax: {fpr}.gpg: decrypts to a different key than this checkout's")]);
}

#[test]
fn a_recipient_gpg_cannot_decrypt_is_named_with_gpgs_reason() {
    let s = Sandbox::new();
    let fpr = gpg_store(&s);
    s.write_bytes(&format!("{RECIPIENTS}/{fpr}.gpg"), b"not an OpenPGP message\n");
    let run = s.pinax(&["encrypt", "--verify-key"]).code(1);
    assert_eq!(run.stdout, "");
    let said = run.said();
    let prefix = format!("pinax: {fpr}.gpg: gpg could not decrypt it: ");
    assert!(said.len() == 1 && said[0].starts_with(&prefix) && said[0].len() > prefix.len(), "{said:?}");
}

#[test]
fn the_gpg_pinax_gpg_names_is_the_one_that_runs() {
    let s = Sandbox::new();
    let fpr = gpg_store(&s);
    let nowhere = s.root().join("nowhere").join("gpg");
    let run = s.pinax_env(&[("PINAX_GPG", nowhere.to_str().expect("UTF-8"))], &["encrypt", "--verify-key"]).code(1);
    let said = run.said();
    let prefix = format!("pinax: {fpr}.gpg: gpg could not decrypt it: ");
    assert!(
        said.len() == 1 && said[0].starts_with(&prefix) && said[0].contains(&nowhere.display().to_string()),
        "{said:?}"
    );
    let gpg = on_path("gpg");
    let bin = s.root().join("bin");
    std::fs::create_dir_all(&bin).expect("setting up the test: a directory");
    std::os::unix::fs::symlink(&gpg, bin.join("gpg")).expect("setting up the test: a link to gpg");
    let named = bin.join("gpg");
    let run = s.pinax_env(&[("PINAX_GPG", named.to_str().expect("UTF-8"))], &["encrypt", "--verify-key"]).ok();
    assert_eq!(run.stdout, opens(&fpr));
}

#[test]
fn a_store_without_a_recipient_says_it_was_made_without_gpg() {
    let s = Sandbox::new();
    s.crypt_store();
    let run = s.pinax(&["encrypt", "--verify-key"]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: no GPG recipient in this store (.git-crypt/keys/default/0/ is empty) — it was made with --no-gpg"]
    );
}

#[test]
fn a_checkout_without_its_key_has_nothing_to_compare_with() {
    let s = Sandbox::new();
    s.gpg_locked_clone();
    let run = s.pinax(&["encrypt", "--verify-key"]).code(1);
    assert_eq!(run.said(), ["pinax: no local key to compare with: run `pinax encrypt --unlock` first"]);
}
