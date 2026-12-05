//! Exercise the shared replay validators from the C package mutation target.
// The shared source resolves fixtures at compile time. This test harness supplies
// the workspace root without copying fixtures or changing the production reader.
macro_rules! env {
    ("CARGO_MANIFEST_DIR") => {
        concat!(core::env!("CARGO_MANIFEST_DIR"), "/..")
    };
}

#[path = "replay.rs"]
mod replay;
