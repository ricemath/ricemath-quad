//! Reachability proof for the eight replay tolerance checks listed in
//! `docs/mutants/capi-14-replay.md`.
//!
//! In this package `env!("CARGO_MANIFEST_DIR")` is the `capi` folder, so the shared replay
//! helpers look for `capi/tests/fixtures/`. That folder does not exist, so each helper stops in
//! `read_table` before it reaches a tolerance check. The C ABI replay of the fixtures is in
//! `capi/tests/replay.rs`; it embeds the fixture text and does not call these helpers.
#[path = "../../tests/common/mod.rs"]
mod common;

use common::replay::{replay_kronrod, replay_routine, replay_samples, replay_sequences};
use core::cell::Cell;
use core::panic::AssertUnwindSafe;
use ricemath_quad::Error;
use std::panic::catch_unwind;
use std::path::Path;

const NOT_RUN: Error<f64> = Error::InvalidInput {
    reason: "kernel called",
};

/// Runs `f`, which must panic in `read_table` before it calls its kernel (`called` stays false).
fn stops_at_fixture_read(called: &Cell<bool>, f: impl FnOnce()) -> String {
    let payload = catch_unwind(AssertUnwindSafe(f));
    assert!(payload.is_err(), "replay helper reached its checks");
    let payload = payload.err().unwrap_or_else(|| Box::new(String::new()));
    let text = payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_default();
    let missing = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures");
    assert!(
        text.contains(&missing.display().to_string()),
        "panic is not the fixture read: {text}"
    );
    assert!(!called.get(), "kernel ran before the fixture read");
    text
}

#[test]
fn capi_fixture_folder_is_absent() {
    // Given the capi package, when its fixture folder is looked up, then it does not exist.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures");
    assert!(!dir.exists(), "{} exists", dir.display());
}

#[test]
fn kronrod_replay_stops_before_its_checks() {
    // Given a kernel that records a call, when replay_kronrod starts, then the read stops it.
    let called = Cell::new(false);
    stops_at_fixture_read(&called, || {
        replay_kronrod::<f64, _>("gk15", |_, _| {
            called.set(true);
            Err(NOT_RUN)
        });
    });
}

#[test]
fn routine_replay_stops_before_its_checks() {
    // Given a solver that records a call, when replay_routine starts, then the read stops it.
    let called = Cell::new(false);
    stops_at_fixture_read(&called, || {
        replay_routine::<f64, _>("qags", |_, _, _| {
            called.set(true);
            Err(NOT_RUN)
        });
    });
}

#[test]
fn sample_replay_stops_before_its_checks() {
    // Given each sampled rule in both float types, when replay_samples starts, then the read
    // stops it.
    let called = Cell::new(false);
    for rule in ["trapezoid", "trapezoid_x", "simpson"] {
        stops_at_fixture_read(&called, || {
            replay_samples::<f64, _>(rule, |_| {
                called.set(true);
                Err(NOT_RUN)
            });
        });
        stops_at_fixture_read(&called, || {
            replay_samples::<f32, _>(rule, |_| {
                called.set(true);
                Err(Error::InvalidInput {
                    reason: "kernel called",
                })
            });
        });
    }
}

#[test]
fn sequence_replay_stops_before_its_checks() {
    // Given both float types, when replay_sequences starts, then the read stops it.
    let called = Cell::new(false);
    stops_at_fixture_read(&called, || {
        replay_sequences::<f64, _>(|_| {
            called.set(true);
            (0.0, 0.0)
        });
    });
    stops_at_fixture_read(&called, || {
        replay_sequences::<f32, _>(|_| {
            called.set(true);
            (0.0, 0.0)
        });
    });
}
