//! `gauss_legendre` against every fixture row (routes O and P of `tests/common/replay.rs`), and
//! the exactness of each rule for polynomials (route P).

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

use common::replay::replay_gauss_legendre;
use ricemath_quad::{GAUSS_LEGENDRE_ORDERS, gauss_legendre};

#[test]
fn gauss_legendre_replays_the_f64_fixtures() {
    for &n in GAUSS_LEGENDRE_ORDERS {
        let r = replay_gauss_legendre::<f64, _>(n, |c, p| gauss_legendre(|x| p.f(x), c.a, c.b, n));
        assert_eq!(r.rows, 58, "gl{n}");
    }
}

#[test]
fn gauss_legendre_replays_the_f32_fixtures() {
    for &n in GAUSS_LEGENDRE_ORDERS {
        let r = replay_gauss_legendre::<f32, _>(n, |c, p| gauss_legendre(|x| p.f(x), c.a, c.b, n));
        assert_eq!(r.rows, 58, "gl{n}");
    }
}

#[test]
fn exact_for_polynomials_up_to_degree_2n_minus_1() {
    // Given x^k on [0, 1], when k <= 2n - 1, then the error is rounding only.
    for &n in GAUSS_LEGENDRE_ORDERS {
        for k in 0..2 * n {
            let v = gauss_legendre(|x: f64| libm::pow(x, f64::from(k)), 0.0, 1.0, n).unwrap();
            let exact = 1.0 / f64::from(k + 1);
            let bound = f64::from(4 * n + 2 * k + 16) * f64::EPSILON * exact;
            assert!(
                (v - exact).abs() <= bound,
                "n = {n}, k = {k}: {v} vs {exact}"
            );
        }
    }
}

#[test]
fn not_exact_for_degree_2n() {
    // Given x^(2n) on [-1, 1], when n <= 10, then the rule error is far above rounding.
    for n in 1..=10_u32 {
        let k = f64::from(2 * n);
        let v = gauss_legendre(|x: f64| libm::pow(x, k), -1.0, 1.0, n).unwrap();
        let exact = 2.0 / (k + 1.0);
        assert!((v - exact).abs() > 1e-7 * exact, "n = {n}");
    }
}

fn check_large_finite_intervals<T: ricemath_quad::Float>() {
    // Given large finite bounds, when a rule integrates a scaled linear function in either
    // direction, then every sample stays within the bounds and the closed form is recovered.
    for (alpha, beta) in [(0.75, 0.875), (-0.875, -0.75), (-0.75, 0.875), (-1.0, 1.0)] {
        let expected = T::MAX * T::from_f64((beta - alpha) * (0.25 + 0.0625 * (alpha + beta)));
        let lo = T::MAX * T::from_f64(alpha);
        let hi = T::MAX * T::from_f64(beta);
        for &n in GAUSS_LEGENDRE_ORDERS {
            let bound = T::from_u32((2 * (n + 4)).next_power_of_two()) * T::EPSILON * expected;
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
                let value = gauss_legendre(&mut f, a, b, n).unwrap();
                assert_eq!(calls, n);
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
