//! Exercise the shared replay validators from the C package mutation target.
// The shared source resolves fixtures at compile time. This test harness supplies
// the workspace root without copying fixtures or changing the production reader.
macro_rules! env {
    ("CARGO_MANIFEST_DIR") => {
        concat!(core::env!("CARGO_MANIFEST_DIR"), "/..")
    };
}

#[path = "../../tests/common/mod.rs"]
#[expect(
    clippy::elidable_lifetime_names,
    clippy::expect_used,
    clippy::float_cmp,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::std_instead_of_core,
    clippy::too_many_lines,
    clippy::unreadable_literal,
    clippy::unwrap_used,
    dead_code,
    unreachable_pub,
    reason = "shared replay tests retain the existing fixture-validation lint baseline"
)]
mod common;
