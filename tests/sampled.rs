//! Replay and input-rule checks for sampled-data integration.

#[expect(
    clippy::elidable_lifetime_names,
    clippy::float_cmp,
    clippy::std_instead_of_core,
    clippy::too_many_lines,
    clippy::unreadable_literal,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use common::replay::replay_samples;
use ricemath_quad::sampled::{simpson, trapezoid, trapezoid_x};
use ricemath_quad::{Error, Float};

fn replay<T: Float>() {
    assert_eq!(
        replay_samples::<T, _>("trapezoid", |s| trapezoid(&s.y, s.dx.unwrap())),
        64
    );
    assert_eq!(
        replay_samples::<T, _>("trapezoid_x", |s| trapezoid_x(&s.x, &s.y)),
        40
    );
    assert_eq!(
        replay_samples::<T, _>("simpson", |s| simpson(&s.y, s.dx.unwrap())),
        64
    );
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

fn invalid<T: Float>(r: Result<T, Error<T>>) {
    assert!(matches!(r, Err(Error::InvalidInput { .. })), "{r:?}");
}

fn input_rules<T: Float>() {
    let one = T::ONE;
    let zero = T::ZERO;
    invalid(trapezoid::<T>(&[], one));
    invalid(trapezoid_x::<T>(&[], &[]));
    invalid(simpson::<T>(&[], one));
    invalid(trapezoid_x(&[zero], &[one, one]));
    invalid(trapezoid_x(&[zero, one], &[one]));
    assert_eq!(trapezoid(&[one], one).unwrap(), zero);
    assert_eq!(trapezoid_x(&[zero], &[one]).unwrap(), zero);
    assert_eq!(simpson(&[one], one).unwrap(), zero);
    for bad in [T::from_f64(f64::NAN), T::INFINITY, -T::INFINITY] {
        // Validate every position, including the single-sample fast path.
        for y in [&[bad][..], &[bad, one][..], &[one, bad][..]] {
            invalid(trapezoid(y, one));
            invalid(simpson(y, one));
            invalid(trapezoid_x(&[zero, one][..y.len()], y));
        }
        invalid(trapezoid_x(&[bad], &[one]));
        invalid(trapezoid_x(&[zero, bad], &[one, one]));
        invalid(trapezoid_x(&[bad, one], &[one, one]));
        invalid(trapezoid(&[one], bad));
        invalid(simpson(&[one], bad));
    }
    assert_eq!(trapezoid(&[one, one], zero).unwrap(), zero);
    assert_eq!(simpson(&[one, one], zero).unwrap(), zero);
    assert_eq!(simpson(&[one, one], -one).unwrap(), -one);
    assert_eq!(trapezoid_x(&[one, zero, one], &[one; 3]).unwrap(), zero);
}

#[test]
fn input_rules_f64() {
    input_rules::<f64>();
}

#[test]
fn input_rules_f32() {
    input_rules::<f32>();
}
