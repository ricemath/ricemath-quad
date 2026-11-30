mod common;

use ricemath_quad::extrapolation::EpsilonTable;
use ricemath_quad::Float;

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
