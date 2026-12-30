---
status: accepted, amended by D-041
date: 2026-12-20
---

# D-031: Own code is explained in a record, and its comment cites it

## Context

AGENTS.md rule 10 and D-003 ask that code written in place of a library says why where it is written. Over the first
epics those reasons grew into paragraphs at the head of files, repeating each other and drifting from the code, while
the code, comments and documents are meant to describe the system as it is today, briefly (the prose pass of
2026-12-20, which also refuses story, criterion and proposal ids and names in comments). A reason that must stay
findable but is longer than a line belongs in a record.

## Decision

Where a comment says "our own code, because no library does the job", the reason is a section below and the comment is
one line: `Our own code: D-031, "<section name>".` A new piece of own code adds its section here, or a record of its own
that its comment cites, in the change that writes it. A reason of one line (a library's limit, a std fallback) may stay
as a one-line comment citing D-003.

### frontmatter codec (`pinax-pages`, `frontmatter.rs`)
A YAML library reads and writes other bytes than brain v22 (its quoting, its escapes, its reading of
`key: [a, "b, c"]`), and the bytes are the published store format. Whitespace is Python's, as brain's `strip` and `\s`
read it (the `py` module).

### Python string semantics (`pinax-pages`, `py.rs`)
Brain's frontmatter bytes rest on Python's `str.strip` (whitespace is Python's `isspace`, which Rust's `trim` does not
match) and on the `repr` of a list of strings (what `str(value)` gives when `normalize` reads a list where it expects
text). Built over the kernel's `isspace` and `repr`.

### Python str helpers (`pinax-kernel`, `py.rs`)
Rust's `char::is_whitespace` differs from Python's `str.isspace` by the four information separators (U+001C to
U+001F), and no crate gives Python's `repr`; the few lines are written once, because pages write them into store bytes
and the contexts quote values in messages as brain does.

### verbatim spans (`pinax-links`, `verbatim.rs`)
These are brain's spans, not a Markdown parser's: an indented code block is not one, a run of two backticks is an empty
inline code, and the scan is the regex's. pulldown-cmark reads CommonMark whole, so its spans would differ from brain's
and change what the lint reports. A line of three or more backticks or tildes, indented by at most three spaces, opens a
fence; it closes on a line of the same character, at least as long, with only whitespace after; an unclosed fence runs
to the end; then each HTML comment and inline code not starting inside an earlier span.

### block pairing (`pinax-web`, `marks.rs`, `paired`)
Where blocks were replaced, which new one is which old one reworded. The kernel's matcher (`similar`) pairs only equal
items; a crate that compares trees (of HTML, of syntax) brings its own tree and edit script, none reads ours. The few lines
keep the order and take the pairs whose words are most alike, by the matcher's ratio; past 2,500 pairs to try, a
body rewritten whole, blocks pair in their order.

### the switches of the Home Manager module (`xtask`, `switches.rs`)
Which options of `nix/module.nix` a person turns on or off, for the site's check, which refuses one that nothing tells who installs. The
module system itself says it, once Nix evaluates the module: `lib.isOption`, and the option's `type.name`. But the check runs where there is no
Nix: its sandbox has none, and CI's check on macOS does without it on purpose, since setting it up took about 170 of its 250 s. That check is off
for now, and is to come back as it was. A list that the flake's check evaluates and the site's reads would be a second copy to make again by hand, and a new
option would be told of only once the flake's check ran. So `rnix`, a maintained parser of Nix, reads the file, and the few lines find in its tree the options that
`mkEnableOption` makes, or `mkOption` with a type that names `bool`. What they cannot read (an option another function makes, one that is inherited) fails and is named, never passed
over. When the check has a Nix to ask, on every system, they go.

### web app lint rules (`web/eslint.config.js`)
Two rules no lint has. `comment` refuses every comment but a line that is only a decision record's number: ESLint's
`no-warning-comments` finds words, and none refuses a comment for being one. `recorded` lets a component Primer calls
experimental be imported right under the number of a record that names it: Primer's lint and `no-restricted-imports` refuse
one or allow one, and read no record. Every other rule of the app is Primer's, ESLint's or Stylelint's, configured.

### a shortcut on another alphabet (`web/src/shared/shortcuts.ts`, `isOnAnotherAlphabet`)
The app's shortcuts are matched by tinykeys. It takes a letter by what the key writes or by where the key is, never by the second only when
the first is no letter of ours. With the first alone, Ctrl+Shift+L does nothing on a Cyrillic keyboard, and nobody could leave a session's screen; with
both, the key at the place of L leaves it on a layout where that key is another letter. So where a key writes none of ours, its place is asked of
tinykeys as a second key. `@github/hotkey` compares the exact keys held and has no key that may be held or not, as Shift for the `/` of many layouts.

### The styles xterm.js and Primer bring with them (`web/src/features/sessions/policy.ts`)
The app's content policy refuses inline styles, and xterm.js has no setting to do without them (its
`documentOverride` does not reach every element it makes). So `document.createElement('style')`
gives a stand-in whose text goes to a constructed style sheet, and a `<span>`'s `style` attribute is set through its
`style` property: the same rules, by the interface the policy allows to the app's own script. Primer's element for what a
screen reader is told makes a `<style>` too, for the shadow tree it stands in, which hides it: a shadow tree adopts the same
sheets, or the words are drawn at the foot of the page. Nothing else in the app makes either.

### the size of a session's screen (`web/src/features/sessions/terminal.tsx`)
xterm.js's fit addon divides the room by the width xterm.js gives a cell, which is the whole row's width, rounded, over the columns
it has now: the same window then holds 76 columns or 75 by what it held before. So the room is divided by the letter xterm.js measures, in
the same way it measures it, less its scrollbar.

### worker pool (`pinax-git`, `pool.rs`)
std's scoped threads do it; rayon is not worth a dependency for the pool's two callers.

### key-file name check (`pinax-encryption`, `fixed.rs`, `is_key_file`)
A git-crypt key file is `.git-crypt/keys/default/0/<40 hex>.gpg`: a literal prefix, 40 hexadecimal digits and a suffix.
No pattern crate is worth it for that.

### evidence line parser (`pinax-meetings`, `evidence.rs`)
Brain matches an evidence line with one pattern whose text is lazy and holds no `[[`, a lookahead the regex crate does
not have. Since the text holds no `[[` and each optional part holds one, the parts are unambiguous, so each is taken off
the end instead.

### log link pattern (`pinax-meetings`, `perf.rs`)
A link in a log entry as brain reads it. Meetings does not read the Links context's scanner, and a perf review reads one
shape (`[[target]]`, an alias or heading cut off by `ref_target`) of one line.

### heading matcher (`pinax-meetings`, `topics.rs`)
`^##\s+<name>\s*$`, matched by hand because the name changes per call and a pattern would be compiled per lookup.

### remote normalisation (`pinax-workspaces`, `identity.rs`)
The identity is published language that outlives a run (`workspaces.md` and every page's `repos:` hold it, brain's
stores included), so it must be brain's normalisation character for character. No URL parser gives that: scp-like
`host:path` is no URL, and a parser's normal form is not brain's.

### whole-word scan (`pinax-workspaces`, `suggest.rs`)
Brain's pattern bounds the word with lookarounds (`(?<![a-z0-9])…(?![a-z0-9])`), which the regex crate does not have; a
match that fails a bound is dropped and the scan resumes one character on, as Python's `search` and `findall` do.
fancy-regex has lookarounds, but a second, backtracking engine for two one-character bounds costs more than these few
lines, and bounding the word by consuming its neighbours (`(?:^|[^a-z0-9])…`) would miss a word whose left neighbour
ended the previous match.

### doc example scan (`scripts/doc-examples`, which `scripts/dev check` asks)
Whether the doctests would run any test is rustdoc's to say, but asking it is the build the scan saves: rustdoc compiles
every library before it collects one example. `git grep` over the Rust files git lists (tracked, or untracked and not
ignored) but the trees `tests/fixtures/` plants, which no crate holds, looks for what rustdoc may read as one: a fence anywhere on a `///` or `//!` comment's line (a list item's, a
blockquote's) or an indented code block in one, a block doc comment, a doc attribute on one line or split by rustfmt
(whose text, or included file, it cannot follow). It over-counts on purpose (a `text` fence, three backticks inside a
line, a list continued four spaces deep): an extra run costs the time saved, a missed example would go
unrun. Where git cannot answer, the doctests run.

### published glob containment (`tools/archcheck`, `paths.rs`, `check_published`)
No glob library decides whether one glob's paths are all another's, so each is judged by what it can name: the path it
reads as with each wildcard a plain name (`crates/*/src/hook.rs` is `crates/x/src/hook.rs`, which is no one context's),
and every file of the tree it matches.

### PATH lookup (`tests/src/crypt.rs`, `on_path`)
A walk of PATH's directories, as the shell's `command -v` does; the one lookup the harness needs is not worth a crate.

### index stat refresh (`tests/src/starting.rs`, `refresh_index`)
A starting store copied into a test's sandbox has new inodes and change times, so git, reading the copied index, would
take every file as possibly changed and clean each through git-crypt again (a process a file, the cost the copy
saves), and a test that took git-crypt away would fail where a store built in place would not. No git command
rewrites an entry's file-system data without hashing its content through the filter (`update-index --refresh` keeps an
entry it finds unchanged as it was, and relaxing `core.checkStat` would change how pinax's own git calls judge a file in
every test). gix-index does it, but its dependency tree is compiled by every check share for a dozen lines over the
index's fixed entry layout (versions 2 and 3) and its SHA-1 trailer (sha1_smol, in the workspace already). Each working
file is first dated two seconds back: git reads the content of a file as new as its index.

### a path resolved in part (`pinax-fs`, `store.rs`)
A store's key resolves the links in the longest leading part of its path that exists and keeps the rest as written, so
a link to the default store is the default store. `std::fs::canonicalize` fails on a path that does not exist, and no
crate found resolves one in part.

### paths as the root reads them (`pinax-cli`, `root.rs`)
`~` is the home the environment was read with, and `..` is taken away from the text. `std::path::absolute` keeps the
`..` and reads the process's working directory.

### the unlock lock's wait (`pinax-gitcrypt`, `lock.rs`)
The non-blocking lock is polled until a deadline: std offers no lock with a timeout, and no crate is worth the loop.

### JSON escaped past ASCII (`pinax-views`, `contract.rs`)
The contracts' text escapes every character past ASCII, which serde_json's formatter does not; its string writer alone
is changed.

### images among links (`pinax-links`, `wikilink.rs`)
A link that a `!` comes before is an image. The regex crate has no lookbehind, so such a match is passed over and the
search goes on from the next character.

### git's similarity (`pinax-activity`, `renames.rs`)
Pages are encrypted, so git's own rename detection would compare ciphertext. Deleted and added files are paired by
their decrypted lines, equal blobs first.

## Rejected

- Keeping the reasons in comments: they repeat, drift, and are what the prose pass removed.
- One record per piece of own code: the sections are short, and a reader looks for them in one place.

## Costs

A new piece of own code touches a record as well as the file.

## Reversal

A maintained library that gives the same bytes retires its section with the code it replaces.
