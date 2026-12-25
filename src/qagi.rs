//! QUADPACK QAGI: integration over an infinite or a half-infinite range.

use crate::kronrod::RuleEstimate;
use crate::outcome::eval;
use crate::{Error, Float, Integral, Options, Workspace};

/// Computes the area under a curve that goes on for ever on one side or on both sides.
/// Use it when an end is infinite and the curve falls to zero.
///
/// Integrates an infinite or half-infinite interval using QUADPACK
/// `dqagi.f`, `dqagie.f` and `dqk15i.f` (netlib, public domain).
///
/// The map `x = bound + (1 - t) / t` transforms a right tail onto `(0, 1]`.
/// A left tail uses the negative displacement; the whole line sums `f(x)`
/// and `f(-x)` with bound zero. A transformed 15-point rule, bisection and
/// epsilon extrapolation estimate the integral. Reversed limits negate the value.
/// Codes 0--5 are `Converged`, `SubdivisionLimit`, `Roundoff`, `BadIntegrand`,
/// `NoConvergence` and `Divergent`. `EvaluationLimit` stops before the budget
/// is exceeded; no initial rule gives zero and infinite error.
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`), including intermediate sums.
/// See the crate precision contract and `spec/qagi.yaml` for source/read status.
///
/// Use this for a convergent half-infinite or whole-line integral; use
/// [`crate::qags()`] when both limits are finite.
/// Limits have the argument units of `f`, must be distinct and not NaN, and at least
/// one must be infinite. Reversed limits negate the result; equal limits are invalid.
/// The integral and `epsabs` have units of `f(x)` times `x`; `epsrel` is unitless.
/// Use [`Options::validate`] for tolerance ranges and a positive evaluation budget.
/// The workspace holds at most `N` transformed segments. Check the returned status.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid options (negative or non-finite tolerances,
/// a relative-only tolerance below the [`Options::validate`] floor, or a zero budget);
/// for NaN limits, equal limits, or two finite limits.
/// [`Error::NonFiniteValue`] if `f` returns NaN or infinity at an evaluated point.
///
/// # Examples
///
/// ```
/// use ricemath_quad::{Options, Workspace, qagi};
/// let r = qagi(|x: f64| libm::exp(-x), 0.0, f64::INFINITY,
///              &Options::default(), &mut Workspace::<_, 50>::new()).unwrap();
/// assert!(r.is_converged());
/// assert!((r.value - 1.0).abs() <= Options::<f64>::default().tolerance(r.value));
/// ```
///
/// # How it fits
/// It maps the infinite range onto a finite one and works as [`qags`](fn@crate::qags) does, so the result is an [improper integral](https://en.wikipedia.org/wiki/Improper_integral).
/// Use [`exp_sinh`](fn@crate::exp_sinh) or [`sinh_sinh`](fn@crate::sinh_sinh) when you do not want a workspace. Use [`qags`](fn@crate::qags) when both ends are finite.
///
/// # See also
///
/// [`crate::qags()`] handles finite limits; [`crate::sinh_sinh()`] uses whole-line double exponential nodes.
///
/// # References
///
/// - Method: `docs/methods/qagi.md#qagi`.
/// - Piessens, QUADPACK Fortran routines dqag, dqage, dqags, dqagse, dqagi, dqagie, dqk15 to dqk61, dqk15i, dqelg, dqpsrt (public domain) (algorithm; locator: subroutines dqagi, dqagie, dqk15i (prologue and code); read: direct).
/// - Piessens 1983, QUADPACK: A Subroutine Package for Automatic Integration (see-also; locator: missing; read: none).
pub fn qagi<T: Float, F: FnMut(T) -> T, const N: usize>(
    mut f: F,
    a: T,
    b: T,
    options: &Options<T>,
    work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    if a.is_nan() || b.is_nan() || a == b || (a.is_finite() && b.is_finite()) {
        return Err(Error::InvalidInput {
            reason: "qagi requires distinct limits with at least one infinite limit",
        });
    }
    let reversed = b < a;
    let (lo, hi) = if reversed { (b, a) } else { (a, b) };
    let (bound, inf) = if lo.is_finite() {
        (lo, 1)
    } else if hi.is_finite() {
        (hi, -1)
    } else {
        (T::ZERO, 2)
    };
    let points = if inf == 2 { 30 } else { 15 };
    let mut result = crate::qags::adaptive(
        |lo, hi| rule15i(&mut f, bound, inf, lo, hi),
        T::ZERO,
        T::ONE,
        points,
        options,
        work,
    )?;
    if reversed {
        result.value = -result.value;
    }
    Ok(result)
}

fn rule15i<T: Float, F: FnMut(T) -> T>(
    f: &mut F,
    bound: T,
    inf: i32,
    a: T,
    b: T,
) -> Result<RuleEstimate<T>, Error<T>> {
    // dqk15i.f has the same xgk and wgk data statements as dqk15.f.
    // Its eight wg entries have zeros at Fortran positions 1, 3, 5, 7;
    // GK15.wg stores only the positive Gauss weights and the center weight.
    let table = &crate::tables::GK15;
    let invalid = || Error::InvalidInput {
        reason: "invalid infinite-rule table index",
    };
    let centr = T::HALF * (a + b);
    let hlgth = T::HALF * (b - a);
    let dinf = T::from_f64(f64::from(inf.min(1)));
    let tabsc = bound + dinf * (T::ONE - centr) / centr;
    let mut fval = eval(f, tabsc)?;
    if inf == 2 {
        fval += eval(f, -tabsc)?;
    }
    let fc = (fval / centr) / centr;
    let mut gauss_sum = T::from_f64(*table.wg.get(3).ok_or_else(invalid)?) * fc;
    let mut kronrod_sum = T::from_f64(*table.wgk.get(7).ok_or_else(invalid)?) * fc;
    let mut resabs = kronrod_sum.abs();
    let mut fv1 = [T::ZERO; 7];
    let mut fv2 = [T::ZERO; 7];
    for j in 0..7 {
        let absc = hlgth * T::from_f64(*table.xgk.get(j).ok_or_else(invalid)?);
        let absc1 = centr - absc;
        let absc2 = centr + absc;
        let tabsc1 = bound + dinf * (T::ONE - absc1) / absc1;
        let tabsc2 = bound + dinf * (T::ONE - absc2) / absc2;
        let mut fval1 = eval(f, tabsc1)?;
        let mut fval2 = eval(f, tabsc2)?;
        if inf == 2 {
            fval1 += eval(f, -tabsc1)?;
            fval2 += eval(f, -tabsc2)?;
        }
        fval1 = (fval1 / absc1) / absc1;
        fval2 = (fval2 / absc2) / absc2;
        *fv1.get_mut(j).ok_or_else(invalid)? = fval1;
        *fv2.get_mut(j).ok_or_else(invalid)? = fval2;
        let fsum = fval1 + fval2;
        let wg = if j % 2 == 1 {
            T::from_f64(*table.wg.get(j / 2).ok_or_else(invalid)?)
        } else {
            T::ZERO
        };
        gauss_sum += wg * fsum;
        kronrod_sum += T::from_f64(*table.wgk.get(j).ok_or_else(invalid)?) * fsum;
        resabs += T::from_f64(*table.wgk.get(j).ok_or_else(invalid)?) * (fval1.abs() + fval2.abs());
    }
    let reskh = kronrod_sum * T::HALF;
    let mut resasc = T::from_f64(*table.wgk.get(7).ok_or_else(invalid)?) * (fc - reskh).abs();
    for j in 0..7 {
        resasc += T::from_f64(*table.wgk.get(j).ok_or_else(invalid)?)
            * ((*fv1.get(j).ok_or_else(invalid)? - reskh).abs()
                + (*fv2.get(j).ok_or_else(invalid)? - reskh).abs());
    }
    let result = kronrod_sum * hlgth;
    resabs *= hlgth;
    resasc *= hlgth;
    let mut abserr = ((kronrod_sum - gauss_sum) * hlgth).abs();
    if resasc != T::ZERO && abserr != T::ZERO {
        abserr = resasc * T::ONE.min((T::from_u32(200) * abserr / resasc).powf(T::from_f64(1.5)));
    }
    let epmach50 = T::from_u32(50) * T::EPSILON;
    if resabs > T::MIN_POSITIVE / epmach50 {
        abserr = (epmach50 * resabs).max(abserr);
    }
    Ok(RuleEstimate {
        result,
        abserr,
        resabs,
        resasc,
        evaluations: if inf == 2 { 30 } else { 15 },
    })
}

#[cfg(test)]
mod mutation_tests {
    use super::rule15i;
    use crate::{Pair, gauss_kronrod};

    #[test]
    fn mapped_polynomials_match_finite_rule() {
        // x/(1+x)^3 maps to 1-t; x^2/(1+x)^4 maps to (1-t)^2.
        for power in [0, 1, 2, 7, 14] {
            for (a, b) in [(0.0, 1.0), (0.25, 0.5), (0.5, 1.0)] {
                for scale in [1.0, -1.0, 1e-280, 1e-300] {
                    let mut f = |x: f64| {
                        let t = 1.0 / (1.0 + x);
                        scale * libm::pow(1.0 - t, f64::from(power)) * t * t
                    };
                    let actual = rule15i(&mut f, 0.0, 1, a, b).unwrap();
                    let expected = gauss_kronrod(
                        |t: f64| scale * libm::pow(1.0 - t, f64::from(power)),
                        a,
                        b,
                        Pair::Gk15,
                    )
                    .unwrap();
                    for (got, want) in [
                        (actual.result, expected.result),
                        (actual.resabs, expected.resabs),
                        (actual.resasc, expected.resasc),
                    ] {
                        assert!(
                            (got - want).abs() <= 2e-14 * scale.abs() + 1e-323,
                            "power={power}, [{a},{b}], scale={scale}: {got} != {want}"
                        );
                    }
                    let rounding = if scale.abs() < 1e-290 { 2e-14 } else { 1e-27 };
                    assert!(
                        (actual.abserr - expected.abserr).abs()
                            <= 1e-6 * expected.abserr + rounding * scale.abs() + 1e-320
                    );
                    assert_eq!(actual.evaluations, 15);
                }
            }
        }
    }

    #[test]
    fn underflow_floor_boundary() {
        let threshold = f32::MIN_POSITIVE / (50.0 * f32::EPSILON);
        let mut found = false;
        for bits in threshold.to_bits() - 128..=threshold.to_bits() + 128 {
            let scale = f32::from_bits(bits);
            let r = rule15i(
                &mut |x: f32| {
                    let t = 1.0 / (1.0 + x);
                    scale * t * t
                },
                0.0,
                1,
                0.0,
                1.0,
            )
            .unwrap();
            if r.resabs.to_bits() == threshold.to_bits() {
                assert!(r.abserr < f32::MIN_POSITIVE);
                found = true;
            }
        }
        assert!(found);
    }

    #[test]
    fn subnormal_error_survives_zero_deviation() {
        let found = (1..256).any(|bits| {
            let scale = f32::from_bits(bits);
            let r = rule15i(
                &mut |x: f32| {
                    let t = 1.0 / (1.0 + x);
                    scale * t * t
                },
                0.0,
                1,
                0.5,
                1.0,
            )
            .unwrap();
            r.resasc == 0.0 && r.abserr > 0.0
        });
        assert!(
            found,
            "zero deviation must retain a nonzero subnormal rule difference"
        );
    }

    #[test]
    fn whole_line_visits_opposite_nodes_in_pairs() {
        let mut nodes = [0.0_f64; 30];
        let mut count = 0;
        let r = rule15i(
            &mut |x: f64| {
                nodes[count] = x;
                count += 1;
                0.0
            },
            0.0,
            2,
            0.0,
            1.0,
        )
        .unwrap();
        assert_eq!(count, 30);
        assert_eq!(nodes[1].to_bits(), (-nodes[0]).to_bits());
        for group in nodes[2..].chunks_exact(4) {
            assert!(group[0] > 0.0 && group[1] > 0.0);
            assert_eq!(group[2].to_bits(), (-group[0]).to_bits());
            assert_eq!(group[3].to_bits(), (-group[1]).to_bits());
        }
        assert_eq!(r.evaluations, 30);
        for v in [r.result, r.abserr, r.resabs, r.resasc] {
            assert_eq!(v.to_bits(), 0.0_f64.to_bits());
        }
    }
}
