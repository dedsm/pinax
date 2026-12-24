use std::collections::{BTreeMap, BTreeSet};

use pinax_encryption::fixed::{CRYPT_ATTRIBUTES, FIXED_FILES, current, is_key_file, is_plaintext_path};
use pinax_kernel::finding::{Finding, Rule, Severity};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{StoreFiles, is_ciphertext};

use crate::ports::{AttributeSources, Entry, ObjectId, StagedTree, Undecryptable};

pub const PLAINTEXT: Rule = Rule::new("gate.plaintext");

pub const DECRYPT: Rule = Rule::new("gate.decrypt");

pub const FIXED_BYTES: Rule = Rule::new("gate.fixed-bytes");

pub const ATTRIBUTE_SOURCES: Rule = Rule::new("gate.attribute-sources");

pub const CONFLICT_MARKERS: Rule = Rule::new("gate.conflict-markers");

const G2_PLAINTEXT: &str =
    "staged in plaintext — every file but .gitattributes, .gitignore and .git-crypt/ is encrypted";
const G2_MODE: &str = "not a regular file (symlinks and submodules are not stored)";
const G3_FAILS: &str = "does not decrypt (tampered, or written by a locked checkout)";
const G3_TWICE: &str = "encrypted twice — run `pinax encrypt --unlock`, then add it again";
const G3_EMPTY: &str = "empty — an encrypted empty file looks changed to git forever (and breaks `git merge`): give it \
                        a line (`pinax normalize` fills an empty `.gitkeep`)";
const G4_FIXED: &str = "must equal the bytes pinax writes — run `pinax sync`";
const G7_MARKERS: &str = "unresolved conflict markers";

const MARKERS: [&str; 2] = ["<<<<<<< ", ">>>>>>> "];

const ATTRIBUTES_FILE: &str = ".gitattributes";

fn g3(why: Undecryptable) -> &'static str {
    match why {
        Undecryptable::Fails => G3_FAILS,
        Undecryptable::Twice => G3_TWICE,
        Undecryptable::Empty => G3_EMPTY,
    }
}

pub(crate) fn g3_short(why: Undecryptable) -> &'static str {
    match why {
        Undecryptable::Fails => "does not decrypt",
        Undecryptable::Twice => "encrypted twice",
        Undecryptable::Empty => "empty",
    }
}

pub(crate) fn is_openpgp(data: &[u8]) -> bool {
    data.first().is_some_and(|b| *b >= 0x80)
}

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
    let blobs: Vec<(ObjectId, RelPath)> = changed.iter().map(|(p, e)| (e.id.clone(), (*p).clone())).collect();
    for ((path, _), why) in changed.iter().zip(tree.undecryptable(&blobs)) {
        if let Some(why) = why {
            found.push(Finding::error(DECRYPT, path, g3(why)));
        }
    }
    found.extend(fixed(&entries, &raw));
    found.extend(attribute_sources(sources, attr_source_set));
    found
}

fn fixed(entries: &BTreeMap<RelPath, Entry>, raw: &BTreeMap<ObjectId, Vec<u8>>) -> Vec<Finding> {
    let bytes = |entry: &Entry| raw.get(&entry.id).map(Vec::as_slice).unwrap_or_default();
    let mut found = Vec::new();
    for path in &FIXED_FILES {
        let held = entries.get(path).filter(|e| e.regular).map(bytes);
        if held != current(path).map(str::as_bytes) {
            found.push(Finding::error(FIXED_BYTES, path, G4_FIXED));
        }
    }
    let under_crypt_dir = |p: &RelPath| is_plaintext_path(p) && !FIXED_FILES.contains(p);
    for (path, entry) in entries.iter().filter(|(p, _)| under_crypt_dir(p)) {
        let data = bytes(entry);
        if *path == CRYPT_ATTRIBUTES {
            if Some(data) != current(path).map(str::as_bytes) {
                found.push(Finding::error(FIXED_BYTES, path, G4_FIXED));
            }
        } else if !is_key_file(path) || !entry.regular {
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

fn other_attributes(path: &str) -> bool {
    let (head, base) = path.rsplit_once('/').unwrap_or(("", path));
    let normal = if head.is_empty() { ATTRIBUTES_FILE.to_owned() } else { format!("{head}/{ATTRIBUTES_FILE}") };
    base.to_lowercase() == ATTRIBUTES_FILE && normal != FIXED_FILES[0].as_str() && normal != CRYPT_ATTRIBUTES.as_str()
}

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

pub fn has_markers(text: &str, lines: Option<&BTreeSet<usize>>) -> bool {
    let split: Vec<&str> = text.split('\n').collect();
    let marked = |n: usize| n > 0 && split.get(n - 1).is_some_and(|l| MARKERS.iter().any(|m| l.starts_with(m)));
    match lines {
        None => (1..=split.len()).any(marked),
        Some(lines) => lines.iter().any(|n| marked(*n)),
    }
}

pub(crate) fn marker_finding(path: &RelPath) -> Finding {
    Finding::error(CONFLICT_MARKERS, path, G7_MARKERS)
}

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
    fn a_key_file_starts_with_an_openpgp_packet() {
        assert!(is_openpgp(b"\x85x") && !is_openpgp(b"plain") && !is_openpgp(b""));
    }
}
