//! Run the C fixture harness and its shared boundary checks with the root fixtures.
//!
//! The shared reader resolves fixtures using the compiling package's manifest directory.
//! This test target supplies the core manifest directory at compile time, without copying
//! fixtures or changing the process working directory or environment.
macro_rules! env {
    ("CARGO_MANIFEST_DIR") => {
        concat!(core::env!("CARGO_MANIFEST_DIR"), "/..")
    };
}

// Reuse the existing C ABI/core comparisons and the shared replay boundary tests.
#[path = "replay.rs"]
mod replay;
