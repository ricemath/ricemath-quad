//! Epsilon-table replay and state properties for both supported float types.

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

use ricemath_quad::Float;
use ricemath_quad::extrapolation::EpsilonTable;

#[test]
fn replays_f64_sequences() {
    let rows = common::replay::replay_sequences::<f64, _>(|terms| {
        let mut t = EpsilonTable::new();
        let mut e = None;
        for &v in terms {
            e = Some(t.push(v));
        }
        let e = e.unwrap();
        (e.value, e.abserr)
    });
    assert_eq!(rows, 7);
}

#[test]
fn replays_f32_sequences() {
    let rows = common::replay::replay_sequences::<f32, _>(|terms| {
        let mut t = EpsilonTable::new();
        let mut e = None;
        for &v in terms {
            e = Some(t.push(v));
        }
        let e = e.unwrap();
        (e.value, e.abserr)
    });
    assert_eq!(rows, 7);
}

fn initial_errors<T: Float>() {
    let mut t = EpsilonTable::<T>::default();
    assert!(t.is_empty());
    assert_eq!(t.push(T::ONE).abserr, T::MAX);
    assert_eq!(t.push(T::HALF).abserr, T::MAX);
    assert_eq!(t.len(), 2);
}

#[test]
fn first_two_results_have_unknown_error() {
    initial_errors::<f64>();
    initial_errors::<f32>();
}

fn append_length<T: Float>() {
    let mut a = EpsilonTable::new();
    let mut b = EpsilonTable::new();
    a.append(T::ONE);
    a.push(T::HALF);
    b.push(T::ONE);
    b.push(T::HALF);
    assert_eq!(a.len(), b.len());
}

#[test]
fn append_then_push_has_the_same_length_as_two_pushes() {
    append_length::<f64>();
    append_length::<f32>();
}

fn geometric_and_constant<T: Float>() {
    let mut t = EpsilonTable::new();
    t.push(T::from_f64(1.5));
    t.push(T::from_f64(1.25));
    let e = t.push(T::from_f64(1.125));
    assert!((e.value - T::ONE).abs() <= T::EPSILON);
    assert_eq!(e.abserr, T::MAX);

    let mut constant = EpsilonTable::new();
    constant.push(T::ONE);
    constant.push(T::ONE);
    let e = constant.push(T::ONE);
    assert_eq!(e.value, T::ONE);
    assert_eq!(e.abserr, T::from_u32(5) * T::EPSILON);
    for _ in 0..200 {
        let e = constant.push(T::ONE);
        assert_eq!(e.value, T::ONE);
        assert!(!e.abserr.is_nan());
        assert!(constant.len() <= 50);
    }
}

#[test]
fn geometric_extrapolation_and_constant_convergence() {
    geometric_and_constant::<f64>();
    geometric_and_constant::<f32>();
}

#[test]
fn long_sequence_stays_bounded() {
    let mut t = EpsilonTable::<f64>::new();
    for k in 1..=500 {
        let e = t.push(1.0 / f64::from(k));
        assert!(e.value.is_finite());
        assert!(e.abserr >= 0.0);
        assert!(t.len() <= 50);
    }
    let mut stored = EpsilonTable::<f64>::new();
    for k in 1..=100 {
        stored.append(f64::from(k));
        assert!(stored.len() <= 50);
    }
    assert!(stored.push(101.0).value.is_finite());
}

fn continued_geometric<T: Float>() {
    let mut table = EpsilonTable::new();
    let ratio = T::from_f64(-0.75);
    let limit = T::ONE / (T::ONE - ratio);
    let mut term = T::ONE;
    let mut sum = T::ZERO;
    for k in 1..=20 {
        sum += term;
        let estimate = table.push(sum);
        if k >= 3 {
            assert!(
                (estimate.value - limit).abs() <= T::from_u32(32) * T::EPSILON,
                "term {k}: {estimate:?}"
            );
        }
        term *= ratio;
    }
}

#[test]
fn geometric_sequence_can_continue_after_convergence() {
    continued_geometric::<f64>();
    continued_geometric::<f32>();
}
