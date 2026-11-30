//! Replay and API checks for the infinite-range rule.

mod common;

use ricemath_quad::{Options, sinh_sinh::sinh_sinh};

#[test]
fn replay_f64() {
    let r =
        common::replay::replay_routine::<f64, _>("sinh_sinh", |_, p, o| sinh_sinh(|x| p.f(x), o));
    assert_eq!((r.rows, r.converged_rows), (5, 5));
}

#[test]
fn replay_f32() {
    let r =
        common::replay::replay_routine::<f32, _>("sinh_sinh", |_, p, o| sinh_sinh(|x| p.f(x), o));
    assert_eq!((r.rows, r.converged_rows), (5, 5));
}

#[test]
fn gaussian() {
    let o = Options::<f64>::default();
    let r = sinh_sinh(|x| libm::exp(-x * x), &o).unwrap();
    assert!((r.value - libm::sqrt(core::f64::consts::PI)).abs() <= o.tolerance(r.value));
}
