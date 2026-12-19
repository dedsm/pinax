//! Promises: the dstask tasks Pinax reads and what the store makes of them (brain.py 6604–6647, 5193–5208,
//! 14829–14841). Pinax never writes to dstask: it reads the open tasks through the `Tasks` port (`ports`), which the
//! dstask adapter implements, and prints what a person may run.
//!
//! The domain is pure: the read's state (`task::TaskRead`: ok with the open tasks, unavailable, off, skipped or absent)
//! is computed from the configuration and the port's answer (`read`); the retag lines a renamed person or series
//! needs are values (`retag`); a capture item's project page is found through the resolver the caller hands it. Who a
//! task is with and whether it is owed or waited on, with the owed alert, are `people`'s (8384–8411); a task's context
//! from the store, its project page and the pages that mention it, is `context`'s (14768–14826).

pub mod context;
pub mod people;
pub mod ports;
pub mod read;
pub mod retag;
pub mod task;
