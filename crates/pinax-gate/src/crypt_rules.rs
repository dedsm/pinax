//! The encryption rules (brain.py 2729–2924: `_gate_encryption`, `_decrypt_problems`, `_fixed_problems`,
//! `_attribute_sources`, `_marker_findings`, `_staged_marker_errors`, `_worktree_marker_errors`).
//!
//! On the index a commit records, from the raw bytes git stores (G1, the store's state, is the caller's): G2, every
//! entry is a regular file, and every one but the fixed plaintext files holds ciphertext; G3, each encrypted entry the
//! commit changes decrypts, to something neither ciphertext nor empty; G4, the fixed files hold the bytes Pinax writes
//! today (a released older form is history's, never a commit's), and `.git-crypt/` holds only git-crypt's
//! `.gitattributes` and OpenPGP key files; G5, no attribute source but the root `.gitattributes` and git-crypt's
//! (another `.gitattributes` in the index or the working tree, its name compared case-folded, an attribute line in
//! `info/attributes`, `attr.tree`, `GIT_ATTR_SOURCE`). Every finding is reported, each naming its path or its source.
//! G7: no line starts a conflict marker, among the lines a commit adds to a markdown file, or anywhere in a page of
//! the working tree.

use std::collections::{BTreeMap, BTreeSet};

use pinax_encryption::fixed::{CRYPT_DIR, GITATTRIBUTES, GITCRYPT_ATTRIBUTES, GITIGNORE, is_plaintext_path};
use pinax_kernel::finding::{Finding, Rule, Severity};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{StoreFiles, is_ciphertext};

use crate::ports::{AttributeSources, Entry, ObjectId, StagedTree, Undecryptable};

/// G2: a staged file that is not a regular file holding ciphertext.
pub const PLAINTEXT: Rule = Rule::new("gate.plaintext");

/// G3: an encrypted entry that does not decrypt to text.
pub const DECRYPT: Rule = Rule::new("gate.decrypt");

/// G4: a fixed file whose bytes are not the ones Pinax writes, or a stray file under `.git-crypt/`.
pub const FIXED_BYTES: Rule = Rule::new("gate.fixed-bytes");

/// G5: an attribute source that could switch encryption off.
pub const ATTRIBUTE_SOURCES: Rule = Rule::new("gate.attribute-sources");

/// G7: an unresolved conflict marker.
pub const CONFLICT_MARKERS: Rule = Rule::new("gate.conflict-markers");

const G2_PLAINTEXT: &str =
    "staged in plaintext — every file but .gitattributes, .gitignore and .git-crypt/ is encrypted";
const G2_MODE: &str = "not a regular file (symlinks and submodules are not stored)";
const G3_FAILS: &str = "does not decrypt (tampered, or written by a locked checkout)";
const G3_TWICE: &str = "encrypted twice — run `pinax encrypt --unlock`, then add it again";
// git takes a zero-byte working file whose blob is not the empty blob (an encrypted empty file is 22 bytes) as
// changed on every look: `git stash create`, and with it every true `git merge`, then fails.
const G3_EMPTY: &str = "empty — an encrypted empty file looks changed to git forever (and breaks `git merge`): give it \
                        a line (`pinax normalize` fills an empty `.gitkeep`)";
const G4_FIXED: &str = "must equal the bytes pinax writes — run `pinax sync`";
const G7_MARKERS: &str = "unresolved conflict markers";

/// The starts of the lines git writes around a conflict.
const MARKERS: [&str; 2] = ["<<<<<<< ", ">>>>>>> "];

/// The name of an attribute file, compared case-folded.
const ATTRIBUTES_FILE: &str = ".gitattributes";

/// G3's reason, in full.
fn g3(why: Undecryptable) -> &'static str {
    match why {
        Undecryptable::Fails => G3_FAILS,
        Undecryptable::Twice => G3_TWICE,
        Undecryptable::Empty => G3_EMPTY,
    }
}

/// G3's reason, short, as the pre-push check names it.
pub(crate) fn g3_short(why: Undecryptable) -> &'static str {
    match why {
        Undecryptable::Fails => "does not decrypt",
        Undecryptable::Twice => "encrypted twice",
        Undecryptable::Empty => "empty",
    }
}

/// Whether `path` is a key file git-crypt writes: `.git-crypt/keys/default/0/<40 hex>.gpg`. A literal prefix, 40
/// hexadecimal digits and a suffix: no pattern crate is worth it for that (D-003).
pub(crate) fn is_key_file(path: &str) -> bool {
    path.strip_prefix(".git-crypt/keys/default/0/")
        .and_then(|rest| rest.strip_suffix(".gpg"))
        .is_some_and(|hex| hex.len() == 40 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Whether `data` starts with an OpenPGP packet, as a key file git-crypt writes does.
pub(crate) fn is_openpgp(data: &[u8]) -> bool {
    data.first().is_some_and(|b| *b >= 0x80)
}

/// G2–G5 on the index `tree` reads, with the repository's attribute sources and whether GIT_ATTR_SOURCE is set: every
/// finding, in brain's order (an empty list: every rule holds). A read that fails is a finding of its own.
pub fn encryption(tree: &dyn StagedTree, sources: &AttributeSources, attr_source_set: bool) -> Vec<Finding> {
    let error = |message: String| Finding::bare(Severity::Error, PLAINTEXT, message);
    let entries = match tree.entries() {
        Ok(entries) => entries,
        Err(e) => return vec![error(format!("cannot read the index: {e}"))],
    };
    let regular: Vec<ObjectId> =
        entries.values().filter(|e| e.regular).map(|e| e.id.clone()).collect::<BTreeSet<_>>().into_iter().collect();
    let raw = match tree.blob_bytes(&regular) {
        Ok(raw) => raw,
        Err(e) => return vec![error(format!("cannot read the staged blobs: {e}"))],
    };
    let bytes = |entry: &Entry| raw.get(&entry.id).map(Vec::as_slice).unwrap_or_default();
    let mut found = Vec::new();
    for (path, entry) in &entries {
        if !entry.regular {
            found.push(Finding::error(PLAINTEXT, path, G2_MODE));
        } else if !is_plaintext_path(path) && !is_ciphertext(bytes(entry)) {
            found.push(Finding::error(PLAINTEXT, path, G2_PLAINTEXT));
        }
    }
    let head = match tree.head_ids() {
        Ok(head) => head,
        Err(e) => {
            found.push(error(format!("cannot read HEAD: {e}")));
            return found;
        }
    };
    let changed: Vec<(&RelPath, &Entry)> = entries
        .iter()
        .filter(|(path, entry)| {
            entry.regular
                && !is_plaintext_path(path)
                && head.get(*path) != Some(&entry.id)
                && is_ciphertext(bytes(entry))
        })
        .collect();
    let blobs: Vec<(ObjectId, String)> = changed.iter().map(|(p, e)| (e.id.clone(), p.to_string())).collect();
    for ((path, _), why) in changed.iter().zip(tree.undecryptable(&blobs)) {
        if let Some(why) = why {
            found.push(Finding::error(DECRYPT, path, g3(why)));
        }
    }
    found.extend(fixed(&entries, &raw));
    found.extend(attribute_sources(sources, attr_source_set));
    found
}

/// G4 over the index's `entries`, whose blobs' bytes are in `raw`.
fn fixed(entries: &BTreeMap<RelPath, Entry>, raw: &BTreeMap<ObjectId, Vec<u8>>) -> Vec<Finding> {
    let bytes = |entry: &Entry| raw.get(&entry.id).map(Vec::as_slice).unwrap_or_default();
    let mut found = Vec::new();
    for (path, want) in [(".gitattributes", GITATTRIBUTES), (".gitignore", GITIGNORE)] {
        let path = RelPath::from_static(path);
        let held = entries.get(&path).filter(|e| e.regular).map(bytes);
        if held != Some(want.as_bytes()) {
            found.push(Finding::error(FIXED_BYTES, &path, G4_FIXED));
        }
    }
    let attributes = format!("{CRYPT_DIR}/{ATTRIBUTES_FILE}");
    for (path, entry) in entries.iter().filter(|(p, _)| p.as_str().starts_with(&format!("{CRYPT_DIR}/"))) {
        let data = bytes(entry);
        if path.as_str() == attributes {
            if data != GITCRYPT_ATTRIBUTES.as_bytes() {
                found.push(Finding::error(FIXED_BYTES, path, G4_FIXED));
            }
        } else if !is_key_file(path.as_str()) || !entry.regular {
            let why = ".git-crypt/ holds only git-crypt's .gitattributes and keys/default/0/<fingerprint>.gpg — \
                       remove it (git rm --cached)";
            found.push(Finding::error(FIXED_BYTES, path, why));
        } else if !is_openpgp(data) {
            let why = "not an OpenPGP message (a key file git-crypt writes starts with an OpenPGP packet) — remove \
                       it (git rm --cached)";
            found.push(Finding::error(FIXED_BYTES, path, why));
        }
    }
    found
}

/// Whether `path` names an attribute file besides the two the store keeps: its name is `.gitattributes`
/// case-folded, and it is neither the root one nor git-crypt's.
fn other_attributes(path: &str) -> bool {
    let (head, base) = path.rsplit_once('/').unwrap_or(("", path));
    let normal = if head.is_empty() { ATTRIBUTES_FILE.to_owned() } else { format!("{head}/{ATTRIBUTES_FILE}") };
    base.to_lowercase() == ATTRIBUTES_FILE
        && normal != ATTRIBUTES_FILE
        && normal != format!("{CRYPT_DIR}/.gitattributes")
}

/// G5 on the repository's `sources`, and GIT_ATTR_SOURCE when `attr_source_set`: each finding naming its source.
pub fn attribute_sources(sources: &AttributeSources, attr_source_set: bool) -> Vec<Finding> {
    let error = |message: String| Finding::bare(Severity::Error, ATTRIBUTE_SOURCES, message);
    let named = |path: &str, place: &str| {
        error(format!(
            "{path}: an attribute file besides the root .gitattributes (in the {place}) — it can switch encryption \
             off; remove it"
        ))
    };
    let mut found = Vec::new();
    let mut seen = BTreeSet::new();
    match &sources.index {
        Ok(paths) => {
            for path in paths.iter().filter(|p| other_attributes(p)) {
                seen.insert(path.as_str());
                found.push(named(path, "index"));
            }
        }
        Err(e) => found.push(error(format!("cannot list the index to look for attribute sources: {e}"))),
    }
    match &sources.untracked {
        Ok(paths) => {
            for path in paths.iter().filter(|p| other_attributes(p) && !seen.contains(p.as_str())) {
                found.push(named(path, "working tree"));
            }
        }
        Err(e) => found.push(error(format!("cannot list the working tree to look for attribute sources: {e}"))),
    }
    match &sources.info {
        Ok(info) => {
            let holds_a_line = match &info.text {
                Ok(text) => text.as_deref().unwrap_or_default().lines().any(|l| {
                    let l = l.trim();
                    !l.is_empty() && !l.starts_with('#')
                }),
                // A file that cannot be read may hold anything: it fails closed.
                Err(_) => true,
            };
            if holds_a_line {
                found.push(error(format!(
                    "{}: info/attributes holds an attribute line — it can switch encryption off; empty it (comments \
                     only)",
                    info.path
                )));
            }
        }
        Err(e) => found.push(error(format!("cannot locate info/attributes: {e}"))),
    }
    match &sources.attr_tree {
        Ok(Some(tree)) => found.push(error(format!(
            "attr.tree is set ({tree}) — it makes git read attributes from another tree; unset it (git config --unset \
             attr.tree)"
        ))),
        Ok(None) => {}
        Err(e) => found.push(error(format!("cannot tell whether attr.tree is set: {e}"))),
    }
    if attr_source_set {
        found.push(error("GIT_ATTR_SOURCE is set — it makes git read attributes from another tree; unset it".into()));
    }
    found
}

/// Whether a line of `text` starts a conflict marker: any line, or only those numbered in `lines` (from 1). Split on
/// `\n` alone, as git numbers lines.
pub fn has_markers(text: &str, lines: Option<&BTreeSet<usize>>) -> bool {
    let split: Vec<&str> = text.split('\n').collect();
    let marked = |n: usize| n > 0 && split.get(n - 1).is_some_and(|l| MARKERS.iter().any(|m| l.starts_with(m)));
    match lines {
        None => (1..=split.len()).any(marked),
        Some(lines) => lines.iter().any(|n| marked(*n)),
    }
}

/// G7's error at `path`.
pub(crate) fn marker_finding(path: &RelPath) -> Finding {
    Finding::error(CONFLICT_MARKERS, path, G7_MARKERS)
}

/// G7 in the working tree: each markdown file of `markdown` (the store's, as a page check reads them) holding a
/// conflict marker anywhere; one that cannot be read is passed over.
pub fn worktree_markers<'a>(files: &dyn StoreFiles, markdown: impl IntoIterator<Item = &'a RelPath>) -> Vec<Finding> {
    markdown
        .into_iter()
        .filter(|path| files.read_text(path).is_ok_and(|text| has_markers(&text, None)))
        .map(marker_finding)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marker_starts_a_line_git_numbers() {
        let text = "a\n<<<<<<< ours\nb\u{2028}>>>>>>> x\n=======\n>>>>>>> theirs";
        assert!(has_markers(text, None));
        assert!(has_markers(text, Some(&BTreeSet::from([2]))));
        assert!(!has_markers(text, Some(&BTreeSet::from([1, 3, 4, 9]))), "U+2028 splits no line, ======= is none");
        assert!(has_markers(text, Some(&BTreeSet::from([5]))));
        assert!(!has_markers("<<<<<<<\n", None), "a marker is followed by a space");
    }

    #[test]
    fn the_attribute_files_the_store_keeps_are_no_other_source() {
        for (path, other) in [
            (".gitattributes", false),
            (".GitAttributes", false),
            (".git-crypt/.gitattributes", false),
            ("raw/.gitattributes", true),
            ("sub/.GITATTRIBUTES", true),
            ("a/.gitattributes.bak", false),
        ] {
            assert_eq!(other_attributes(path), other, "{path}");
        }
    }

    #[test]
    fn a_key_file_is_named_as_git_crypt_names_it() {
        assert!(is_key_file(".git-crypt/keys/default/0/0123456789ABCDEF0123456789abcdef01234567.gpg"));
        assert!(!is_key_file(".git-crypt/keys/default/0/0123.gpg"));
        assert!(!is_key_file(".git-crypt/keys/default/1/0123456789abcdef0123456789abcdef01234567.gpg"));
        assert!(is_openpgp(b"\x85x") && !is_openpgp(b"plain") && !is_openpgp(b""));
    }
}
