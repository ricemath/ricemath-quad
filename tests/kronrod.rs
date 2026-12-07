//! `gauss_kronrod` against every fixture row (routes O and P of `tests/common/replay.rs`), and
//! the exactness of each Kronrod rule for polynomials (route P).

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

use common::replay::replay_kronrod;
use ricemath_quad::{Pair, gauss_kronrod};

#[test]
fn gauss_kronrod_replays_the_f64_fixtures() {
    for pair in Pair::ALL {
        let r = replay_kronrod::<f64, _>(pair.name(), |c, p| {
            gauss_kronrod(|x| p.f(x), c.a, c.b, pair)
        });
        assert_eq!(r.rows, 58, "{}", pair.name());
        eprintln!("{} f64: {r:?}", pair.name());
    }
}

#[test]
fn gauss_kronrod_replays_the_f32_fixtures() {
    for pair in Pair::ALL {
        let r = replay_kronrod::<f32, _>(pair.name(), |c, p| {
            gauss_kronrod(|x| p.f(x), c.a, c.b, pair)
        });
        assert_eq!(r.rows, 58, "{}", pair.name());
    }
}

#[test]
fn exact_for_polynomials_up_to_the_kronrod_degree() {
    // Given x^k on [0, 1], when k <= 3n + 1 (n even) or 3n + 2 (n odd), then the result is
    // exact up to rounding, and the error estimate is the roundoff floor 50 eps resabs.
    for pair in Pair::ALL {
        let n = pair.gauss_points();
        let m = pair.kronrod_points();
        for k in 0..=3 * n + 1 + n % 2 {
            let r = gauss_kronrod(|x: f64| libm::pow(x, f64::from(k)), 0.0, 1.0, pair).unwrap();
            let exact = 1.0 / f64::from(k + 1);
            let bound = f64::from(4 * m + 2 * k + 16) * f64::EPSILON * exact;
            assert!((r.result - exact).abs() <= bound, "{} k = {k}", pair.name());
            assert!(
                r.abserr >= 50.0 * f64::EPSILON * r.resabs,
                "{} k = {k}",
                pair.name()
            );
        }
    }
}

fn check_large_finite_intervals<T: ricemath_quad::Float>() {
    // Given large finite bounds, when a rule integrates a scaled linear function in either
    // direction, then every sample stays within the bounds and the closed form is recovered.
    for (alpha, beta) in [(0.75, 0.875), (-0.875, -0.75), (-0.75, 0.875), (-1.0, 1.0)] {
        let expected = T::MAX * T::from_f64((beta - alpha) * (0.25 + 0.0625 * (alpha + beta)));
        let lo = T::MAX * T::from_f64(alpha);
        let hi = T::MAX * T::from_f64(beta);
        for pair in Pair::ALL {
            let bound = T::from_u32((2 * (pair.kronrod_points() + 4)).next_power_of_two())
                * T::EPSILON
                * expected;
            let mut values = [T::ZERO; 2];
            for (index, (a, b)) in [(lo, hi), (hi, lo)].into_iter().enumerate() {
                let mut calls = 0;
                let mut f = |x: T| {
                    assert!(
                        x.is_finite() && x >= lo && x <= hi,
                        "sample outside [{lo}, {hi}]: {x}"
                    );
                    calls += 1;
                    T::from_f64(0.25) + T::from_f64(0.125) * (x / T::MAX)
                };
                let value = gauss_kronrod(&mut f, a, b, pair).unwrap().result;
                assert_eq!(calls, pair.kronrod_points());
                let oriented = if index == 0 { expected } else { -expected };
                assert!(
                    value.is_finite() && (value - oriented).abs() <= bound,
                    "value {value}, expected {oriented}, bound {bound}"
                );
                values[index] = value;
            }
            assert_eq!(
                values[0].to_f64().to_bits(),
                (-values[1]).to_f64().to_bits()
            );
        }
    }
}

#[test]
fn large_finite_intervals_f64() {
    check_large_finite_intervals::<f64>();
}

#[test]
fn large_finite_intervals_f32() {
    check_large_finite_intervals::<f32>();
}
