//! The black-box specification, one test binary: each file under tests/tests a module of it (build.rs), its tests named
//! `<file>::<test>`.

include!(concat!(env!("OUT_DIR"), "/files.rs"));
