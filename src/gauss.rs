//! Fixed Gauss-Legendre rules.
//!
//! Method: the n-point Gauss-Legendre rule on `[a, b]`. The nodes are the roots of the
//! Legendre polynomial `P_n` and the weights are `2 / ((1 - x^2) P_n'(x)^2)`; the tables in
//! `src/generated/tables.rs` come from `tools/oracle/rules.py` (mpmath, 90 digits), not from a
//! book. The rule is exact for polynomials of degree up to `2n - 1`. Written in the seed of the
//! crate (spec `spec/gauss_legendre.yaml`).

use crate::float::Float;
use crate::outcome::{Error, check_finite_limits, eval};
use crate::tables;

/// The orders `n` that [`gauss_legendre`] accepts: 1 to 20, 24, 32, 40, 48, 64, 96 and 128.
pub const GAUSS_LEGENDRE_ORDERS: &[u32] = &tables::GL_ORDERS;

/// Computes the area under a smooth curve with a fixed number `n` of points.
/// Use it when `f` is smooth and you know how many points you want.
///
/// Integrates `f` over `[a, b]` with the `n`-point Gauss-Legendre rule.
///
/// With `centr = (a + b) / 2` and `hlgth = (b - a) / 2` the rule evaluates `f` at
/// `centr - hlgth * x` and `centr + hlgth * x` for each positive node `x` (largest first), and
/// at `centr` when `n` is odd, and returns `hlgth * sum(w * f)`. `b < a` is allowed and gives
/// the negative of the integral over `[b, a]` (the same bits). `a == b` gives 0 and does not
/// call `f`. If the sum of the limits overflows, the limits are halved before adding
/// them to keep the midpoint finite.
///
/// Evaluations: exactly `n` (0 when `a == b`).
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`), including intermediate sums.
/// See the crate precision contract and `spec/gauss_legendre.yaml` for source/read status.
/// Table nodes and weights are stored as `f64` and rounded once to `T` before use.
/// For smooth integrands at a fixed cost; use [`gauss_kronrod`](fn@crate::gauss_kronrod) for an
/// error estimate and [`qag`](fn@crate::qag) to adapt to a tolerance.
/// `a`, `b` are finite, in the units of `x`; the result has the units of `f` times `x`.
/// `n` is one of [`GAUSS_LEGENDRE_ORDERS`]; `f32` and `f64` are accepted.
/// A common mistake is to pass an unlisted order such as 21, or to trust one order for a
/// peaked or singular `f` without comparing a higher one.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `n` is not in [`GAUSS_LEGENDRE_ORDERS`], or a limit is not finite.
/// - [`Error::NonFiniteValue`]: `f` returned NaN or an infinite value.
///
/// # Examples
///
/// ```
/// use ricemath_quad::gauss_legendre;
/// // The 3-point rule is exact for x^5.
/// let v = gauss_legendre(|x: f64| x * x * x * x * x, 0.0, 1.0, 3).unwrap();
/// assert!((v - 1.0 / 6.0).abs() < 1e-15);
/// ```
///
/// # How it fits
/// The method is [Gauss–Legendre quadrature](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature): `n` fixed points and weights, exact for polynomials up to degree `2n - 1`.
/// It gives no error estimate. Use [`gauss_kronrod`](fn@crate::gauss_kronrod) for one, or [`qag`](fn@crate::qag) to adapt to a tolerance.
///
/// # See also
///
/// - [`gauss_legendre_batch`](crate::batch::gauss_legendre_batch): many intervals at once.
/// - [`gauss_kronrod`](fn@crate::gauss_kronrod): a pair of rules with an error estimate.
/// - [`tanh_sinh`](fn@crate::tanh_sinh): adaptive levels, for endpoint singularities.
///
/// # References
///
/// - Method: `docs/methods/gauss.md#gauss_legendre`.
/// - `ricemath-oracle`: constants; locator `functions gauss_legendre, check_degree`; read: direct.
pub fn gauss_legendre<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    n: u32,
) -> Result<T, Error<T>> {
    let Some((xs, ws)) = tables::gauss_legendre(n) else {
        return Err(Error::InvalidInput {
            reason: "no Gauss-Legendre rule of this order (see GAUSS_LEGENDRE_ORDERS)",
        });
    };
    check_finite_limits(a, b)?;
    if a == b {
        return Ok(T::ZERO);
    }
    let centr = midpoint(a, b);
    let hlgth = T::HALF * (b - a);
    let mut sum = T::ZERO;
    for (&x, &w) in xs.iter().zip(ws) {
        let w = T::from_f64(w);
        if x == 0.0 {
            sum += w * eval(&mut f, centr)?;
        } else {
            let absc = hlgth * T::from_f64(x);
            let f1 = eval(&mut f, centr - absc)?;
            let f2 = eval(&mut f, centr + absc)?;
            sum += w * (f1 + f2);
        }
    }
    Ok(sum * hlgth)
}

/// Midpoint for finite bounds. Keep the original rule arithmetic whenever the sum is
/// finite, so ordinary inputs retain their rounding.
pub(crate) fn midpoint<T: Float>(a: T, b: T) -> T {
    let sum = a + b;
    if sum.is_finite() {
        T::HALF * sum
    } else {
        T::HALF * a + T::HALF * b
    }
}

#[rustfmt::skip]
#[path = "generated/gauss.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{GAUSS_LEGENDRE_ORDERS, gauss_legendre};
    use crate::outcome::Error;

    #[test]
    fn counts_and_symmetry() {
        for &n in GAUSS_LEGENDRE_ORDERS {
            let mut calls = 0;
            let v = gauss_legendre(
                |x: f64| {
                    calls += 1;
                    libm::exp(x)
                },
                -1.0,
                2.0,
                n,
            )
            .unwrap();
            assert_eq!(calls, n);
            let r = gauss_legendre(libm::exp, 2.0, -1.0, n).unwrap();
            assert_eq!(r.to_bits(), (-v).to_bits(), "n = {n}");
        }
    }

    #[test]
    fn errors() {
        let bad = |r: Result<f64, Error<f64>>| matches!(r, Err(Error::InvalidInput { .. }));
        assert!(bad(gauss_legendre(|x| x, 0.0, 1.0, 0)));
        assert!(bad(gauss_legendre(|x| x, 0.0, 1.0, 21)));
        assert!(bad(gauss_legendre(|x| x, f64::NAN, 1.0, 5)));
        assert!(bad(gauss_legendre(|x| x, 0.0, f64::INFINITY, 5)));
        assert_eq!(gauss_legendre(|_| panic!("called"), 1.0, 1.0, 5), Ok(0.0));
        assert!(matches!(
            gauss_legendre(|x: f64| 1.0 / x, 0.0, 1.0, 3),
            Ok(v) if v.is_finite()
        ));
        assert!(matches!(
            gauss_legendre(|x: f64| 1.0 / x, -1.0, 1.0, 3),
            Err(Error::NonFiniteValue { x, .. }) if x == 0.0
        ));
    }
}
