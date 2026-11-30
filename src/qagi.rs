//! QUADPACK QAGI: integration over an infinite or a half-infinite range.

use crate::kronrod::RuleEstimate;
use crate::outcome::eval;
use crate::{Error, Float, Integral, Options, Workspace};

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
/// # Errors
/// Returns option validation errors, `Error::InvalidInput` for NaN limits,
/// equal infinities or two finite limits, and `Error::NonFiniteValue` when
/// the integrand returns NaN or infinity.
///
/// # Examples
/// ```
/// use ricemath_quad::{Options, Workspace, qagi::qagi};
/// let r = qagi(|x: f64| libm::exp(-x), 0.0, f64::INFINITY,
///              &Options::default(), &mut Workspace::<_, 50>::new()).unwrap();
/// assert!(r.is_converged());
/// assert!((r.value - 1.0).abs() < 1e-8);
/// ```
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
    let centr = T::HALF * (a + b);
    let hlgth = T::HALF * (b - a);
    let dinf = T::from_f64(f64::from(inf.min(1)));
    let tabsc = bound + dinf * (T::ONE - centr) / centr;
    let mut fval = eval(f, tabsc)?;
    if inf == 2 {
        fval += eval(f, -tabsc)?;
    }
    let fc = (fval / centr) / centr;
    let mut resg = T::from_f64(table.wg[3]) * fc;
    let mut resk = T::from_f64(table.wgk[7]) * fc;
    let mut resabs = resk.abs();
    let mut fv1 = [T::ZERO; 7];
    let mut fv2 = [T::ZERO; 7];
    for j in 0..7 {
        let absc = hlgth * T::from_f64(table.xgk[j]);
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
        fv1[j] = fval1;
        fv2[j] = fval2;
        let fsum = fval1 + fval2;
        let wg = if j % 2 == 1 {
            T::from_f64(table.wg[j / 2])
        } else {
            T::ZERO
        };
        resg += wg * fsum;
        resk += T::from_f64(table.wgk[j]) * fsum;
        resabs += T::from_f64(table.wgk[j]) * (fval1.abs() + fval2.abs());
    }
    let reskh = resk * T::HALF;
    let mut resasc = T::from_f64(table.wgk[7]) * (fc - reskh).abs();
    for j in 0..7 {
        resasc += T::from_f64(table.wgk[j]) * ((fv1[j] - reskh).abs() + (fv2[j] - reskh).abs());
    }
    let result = resk * hlgth;
    resabs *= hlgth;
    resasc *= hlgth;
    let mut abserr = ((resk - resg) * hlgth).abs();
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
