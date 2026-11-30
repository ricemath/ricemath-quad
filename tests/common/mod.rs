//! The test problem catalog and the fixture replay helpers, shared by every test file
//! (`mod common;`).
//!
//! - `catalog.rs`: the integrands in Rust (the mirror of `tools/oracle/problems.py`).
//! - `replay.rs`: the fixture readers and the replay helpers of the routes O, X and P.
//!
//! Items here are used by some test files and not by others, so dead-code warnings are
//! switched off for this module only.
#![allow(dead_code)]

pub mod catalog;
pub mod replay;
