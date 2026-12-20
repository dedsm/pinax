//! Workspaces (brain.py 13359–13762, 9613–9639): which page a folder's work belongs to, so a session started there
//! can offer updates to the right page, ask once about a project the store does not know, and stay silent where told
//! to.
//!
//! A folder's identity (`identity`) holds on every machine, whose homes differ, and in every worktree of a repository:
//! a repository with a remote is its normalised remote (`github.com/owner/repo`), one without is its root commit
//! (`git:3f9c2a1b0c4d`), and anything else its path from the home (`~/Documents/taxes`). A claim may add a subfolder
//! (`github.com/x/mono//services/api`), and the most specific claim wins. Tracked is a live page listing the identity
//! in `repos:` (`claims`); ignored and snoozed are workspaces.md's two sections (`file`); anything else is undecided,
//! with the pages it looks like (`suggest`). The session hook's text is `hook`'s.
//!
//! The domain is pure: git's answers about a folder come through the DirProbe port (`ports`), the store's pages and
//! workspaces.md as values, and what to write as text the caller writes.

pub mod claims;
pub mod file;
pub mod hook;
pub mod identity;
pub mod ports;
pub mod suggest;
