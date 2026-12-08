//! Reachability proof for the eight replay tolerance checks listed in
//! `docs/mutants/capi-14-replay.md`.
//!
//! In this package `env!("CARGO_MANIFEST_DIR")` is the `capi` folder, so the shared replay
//! helpers look for `capi/tests/fixtures/`. That folder does not exist, so each helper stops in
//! `read_table` before it reaches a tolerance check. The C ABI replay of the fixtures is in
//! `capi/tests/replay.rs`; it embeds the fixture text and does not call these helpers.
#[path = "../../tests/common/mod.rs"]
mod common;

use common::replay::{
    RuleEstimate, replay_kronrod, replay_routine, replay_samples, replay_sequences,
};
use core::panic::AssertUnwindSafe;
use ricemath_quad::{Error, Integral, Status};
use std::panic::catch_unwind;
use std::path::Path;

/// Runs `f`, which must panic in `read_table`, and returns its panic text.
fn stops_at_fixture_read(f: impl FnOnce()) -> String {
    let payload = catch_unwind(AssertUnwindSafe(f));
    assert!(payload.is_err(), "replay helper reached its checks");
    let payload = payload.err().unwrap_or_else(|| Box::new(String::new()));
    let text = payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_default();
    let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures");
    assert!(
        text.contains(&missing.display().to_string()),
        "panic is not the fixture read: {text}"
    );
    text
}

#[test]
fn capi_fixture_folder_is_absent() {
    // Given the capi package, when its fixture folder is looked up, then it does not exist.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures");
    assert!(!dir.exists(), "{} exists", dir.display());
}

#[test]
fn kronrod_replay_stops_before_its_checks() {
    // Given a kernel that must never run, when replay_kronrod starts, then the read stops it.
    stops_at_fixture_read(|| {
        replay_kronrod::<f64, _>("gk15", |_, _| -> Result<RuleEstimate<f64>, Error<f64>> {
            unreachable!("kernel called")
        });
    });
}

#[test]
fn routine_replay_stops_before_its_checks() {
    // Given a solver that must never run, when replay_routine starts, then the read stops it.
    stops_at_fixture_read(|| {
        replay_routine::<f64, _>("qags", |_, _, _| -> Result<Integral<f64>, Error<f64>> {
            unreachable!("solver called")
        });
    });
    // The status type stays in use so a change of the solver signature is seen here.
    assert_ne!(Status::Converged, Status::EvaluationLimit);
}

#[test]
fn sample_replay_stops_before_its_checks() {
    // Given each sampled rule, when replay_samples starts, then the read stops it.
    for rule in ["trapezoid", "trapezoid_x", "simpson"] {
        stops_at_fixture_read(|| {
            replay_samples::<f64, _>(rule, |_| unreachable!("rule called"));
        });
        stops_at_fixture_read(|| {
            replay_samples::<f32, _>(rule, |_| unreachable!("rule called"));
        });
    }
}

#[test]
fn sequence_replay_stops_before_its_checks() {
    // Given both float types, when replay_sequences starts, then the read stops it.
    stops_at_fixture_read(|| {
        replay_sequences::<f64, _>(|_| unreachable!("extrapolation called"));
    });
    stops_at_fixture_read(|| {
        replay_sequences::<f32, _>(|_| unreachable!("extrapolation called"));
    });
}
