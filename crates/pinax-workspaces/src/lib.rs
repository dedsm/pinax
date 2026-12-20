//! Workspaces (brain.py 13359–13762, 9613–9639): which page a folder's work belongs to, so a session started there
//! can offer updates to the right page, ask once about a project the store does not know, and stay silent where told
//! to.

pub mod claims;
pub mod file;
pub mod hook;
pub mod identity;
pub mod ports;
pub mod suggest;
