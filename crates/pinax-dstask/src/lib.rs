//! The dstask adapter: the one place dstask runs and its output is parsed (brain.py 6616–6647, the process half of
//! `_dstask_read`). It implements Promises' `Tasks` port (`parse::Dstask`).

pub mod parse;
