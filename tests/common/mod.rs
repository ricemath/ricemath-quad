//! The test problem catalog and the fixture replay helpers, shared by every test file
//! (`mod common;`).
//!
//! - `catalog.rs`: the integrands in Rust (the mirror of `tools/oracle/problems.py`).
//! - `replay.rs`: the fixture readers and the replay helpers of the routes O, X and P.
//!
//! Items here are used by some test files and not by others, so each `mod common;` line that
//! sees dead code carries its own `expect(dead_code)`.
#![expect(
    unreachable_pub,
    reason = "lint standard v1 baseline: shared items stay pub to keep this change small"
)]

pub mod catalog;
pub mod replay;
