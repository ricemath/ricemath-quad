//! Run shared replay regression tests through the C package's established lint context.
// The reader needs the workspace fixture root, just as in mutants_5_replay.rs.
macro_rules! env {
    ("CARGO_MANIFEST_DIR") => {
        concat!(core::env!("CARGO_MANIFEST_DIR"), "/..")
    };
}

#[path = "replay.rs"]
mod replay;
