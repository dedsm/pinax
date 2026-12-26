use pinax_spec::{RECIPIENTS, Sandbox, not_here};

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
    s.write_bytes(&format!("{RECIPIENTS}/{fpr}.gpg"), &s.foreign_recipient(&fpr));
    let run = s.pinax(&["encrypt", "--verify-key"]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(run.said(), [format!("pinax: {fpr}.gpg: decrypts to a different key than this checkout's")]);
}

#[test]
fn every_recipient_is_compared_not_only_the_first() {
    let s = Sandbox::new();
    let main = gpg_store(&s);
    let second = s.gpg_key("second");
    s.add_recipient_at(&s.store(), &second);
    let (first, last) = if main < second { (main, second) } else { (second, main) };
    s.write_bytes(&format!("{RECIPIENTS}/{last}.gpg"), &s.foreign_recipient(&last));
    let run = s.pinax(&["encrypt", "--verify-key"]).code(1);
    assert_eq!(run.stdout, opens(&first));
    assert_eq!(run.said(), [format!("pinax: {last}.gpg: decrypts to a different key than this checkout's")]);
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
fn a_recipient_that_is_no_regular_file_never_reaches_gpg() {
    let s = Sandbox::new();
    let fpr = gpg_store(&s);
    let rel = format!("{RECIPIENTS}/{fpr}.gpg");
    std::fs::remove_file(s.store().join(&rel)).expect("setting up the test: the recipient file removed");
    std::os::unix::fs::symlink("/dev/zero", s.store().join(&rel)).expect("setting up the test: a link to a device");
    let run = s.pinax(&["encrypt", "--verify-key"]).code(1);
    assert_eq!(
        run.said(),
        [format!("pinax: {fpr}.gpg: gpg could not decrypt it: cannot be read (unreadable: not a regular file)")]
    );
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
    let run = s.pinax_env(&[("PINAX_GPG", "")], &["encrypt", "--verify-key"]).ok();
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

#[test]
fn ac193a_without_gpg_the_key_is_neither_verified_nor_opened_and_its_package_is_named() {
    let want = not_here("gpg", "gnupg");
    let s = Sandbox::new();
    gpg_store(&s);
    let run = s.pinax_env(&[("PATH", &s.path_without("gpg"))], &["encrypt", "--verify-key"]).code(1);
    assert_eq!((run.stdout.as_str(), run.said()), ("", vec![want.as_str()]));

    let s = Sandbox::new();
    s.gpg_locked_clone();
    let run = s.pinax_env(&[("PATH", &s.path_without("gpg"))], &["encrypt", "--unlock"]).code(1);
    assert_eq!((run.stdout.as_str(), run.said()), ("", vec![want.as_str()]));
    assert!(!s.installed_key(&s.store()).exists());
    let key = s.origin_key();
    let key = key.to_str().expect("UTF-8");
    s.pinax_env(&[("PATH", &s.path_without("gpg"))], &["encrypt", "--unlock", "--key-file", key]).ok();
    s.pinax_env(&[("PATH", &s.path_without("gpg"))], &["encrypt", "--lock"]).ok();
}
