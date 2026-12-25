//! The six Gauss-Kronrod pairs of QUADPACK with the QUADPACK error estimate.
//!
//! Method: the rules `dqk15`, `dqk21`, `dqk31`, `dqk41`, `dqk51` and `dqk61` of QUADPACK
//! (Piessens, de Doncker-Kapenga, Ueberhuber, Kahaner; public domain), read from the netlib
//! files named in `PROVENANCE.md`. The `(2n + 1)`-point Kronrod rule adds `n + 1` nodes to the
//! `n`-point Gauss rule; the difference of the two gives the error estimate. The node and
//! weight tables come from `tools/oracle/rules.py` (mpmath, 90 digits), and the generator
//! checks them against the data statements of the QUADPACK files. Written in the seed of the
//! crate (spec `spec/gauss_kronrod.yaml`).

use crate::float::Float;
use crate::gauss::midpoint;
use crate::outcome::{Error, check_finite_limits, eval};
use crate::tables;

/// One Gauss-Kronrod pair: `n`-point Gauss rule and `(2n + 1)`-point Kronrod rule.
///
/// The names are the numbers of Kronrod points. [`Pair::key`] gives the QUADPACK `key` of the
/// pair (argument of `dqag`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pair {
    /// 7-point Gauss, 15-point Kronrod (QUADPACK `dqk15`, `key = 1`).
    Gk15,
    /// 10-point Gauss, 21-point Kronrod (QUADPACK `dqk21`, `key = 2`).
    Gk21,
    /// 15-point Gauss, 31-point Kronrod (QUADPACK `dqk31`, `key = 3`).
    Gk31,
    /// 20-point Gauss, 41-point Kronrod (QUADPACK `dqk41`, `key = 4`).
    Gk41,
    /// 25-point Gauss, 51-point Kronrod (QUADPACK `dqk51`, `key = 5`).
    Gk51,
    /// 30-point Gauss, 61-point Kronrod (QUADPACK `dqk61`, `key = 6`).
    Gk61,
}

impl Pair {
    /// The six pairs, in the order of the QUADPACK `key`.
    pub const ALL: [Pair; 6] = [
        Pair::Gk15,
        Pair::Gk21,
        Pair::Gk31,
        Pair::Gk41,
        Pair::Gk51,
        Pair::Gk61,
    ];

    /// The QUADPACK `key` of the pair (1 to 6).
    ///
    /// # Usage
    /// To map a pair to QUADPACK or `dqag` settings; use [`name`](Pair::name) for a label.
    /// The key is not a number of points.
    ///
    /// # Examples
    /// ```
    /// use ricemath_quad::Pair;
    /// assert_eq!(Pair::Gk21.key(), 2);
    /// ```
    ///
    /// # See also
    /// - [`kronrod_points`](Pair::kronrod_points): the number of integrand calls.
    /// - [`name`](Pair::name): the text name.
    #[must_use]
    pub fn key(self) -> u32 {
        match self {
            Pair::Gk15 => 1,
            Pair::Gk21 => 2,
            Pair::Gk31 => 3,
            Pair::Gk41 => 4,
            Pair::Gk51 => 5,
            Pair::Gk61 => 6,
        }
    }

    /// The number of points of the Gauss rule (7, 10, 15, 20, 25 or 30).
    ///
    /// # Usage
    /// To know the order of the embedded Gauss rule; for the cost of the pair use
    /// [`kronrod_points`](Pair::kronrod_points). The pair names are not Gauss orders.
    ///
    /// # Examples
    /// ```
    /// use ricemath_quad::Pair;
    /// assert_eq!(Pair::Gk21.gauss_points(), 10);
    /// ```
    ///
    /// # See also
    /// - [`kronrod_points`](Pair::kronrod_points): `2n + 1` points.
    /// - [`gauss_legendre`](fn@crate::gauss_legendre): the Gauss rule alone.
    #[must_use]
    pub fn gauss_points(self) -> u32 {
        5 * self.key() + if self == Pair::Gk15 { 2 } else { 0 }
    }

    /// The number of points of the Kronrod rule (15 to 61), which is the number of calls of
    /// the integrand.
    ///
    /// # Usage
    /// To budget integrand calls per interval; use [`gauss_points`](Pair::gauss_points) for
    /// the embedded rule. An empty interval (`a == b`) makes no call at all.
    ///
    /// # Examples
    /// ```
    /// use ricemath_quad::Pair;
    /// assert_eq!(Pair::Gk21.kronrod_points(), 21);
    /// ```
    ///
    /// # See also
    /// - [`gauss_points`](Pair::gauss_points): the Gauss order.
    /// - [`gauss_kronrod`](fn@crate::gauss_kronrod): applies the pair.
    #[must_use]
    pub fn kronrod_points(self) -> u32 {
        2 * self.gauss_points() + 1
    }

    /// The name of the pair in the fixtures (`"gk15"` to `"gk61"`).
    ///
    /// # Usage
    /// For labels and reports; use [`key`](Pair::key) for the QUADPACK number.
    /// The name is lower case (`"gk21"`), unlike the variant `Gk21`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_quad::Pair;
    /// assert_eq!(Pair::Gk21.name(), "gk21");
    /// ```
    ///
    /// # See also
    /// - [`key`](Pair::key): the QUADPACK number.
    /// - [`kronrod_points`](Pair::kronrod_points): the number in the name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Pair::Gk15 => "gk15",
            Pair::Gk21 => "gk21",
            Pair::Gk31 => "gk31",
            Pair::Gk41 => "gk41",
            Pair::Gk51 => "gk51",
            Pair::Gk61 => "gk61",
        }
    }

    fn table(self) -> &'static tables::Pair {
        match self {
            Pair::Gk15 => &tables::GK15,
            Pair::Gk21 => &tables::GK21,
            Pair::Gk31 => &tables::GK31,
            Pair::Gk41 => &tables::GK41,
            Pair::Gk51 => &tables::GK51,
            Pair::Gk61 => &tables::GK61,
        }
    }
}

/// The result of one Gauss-Kronrod pair on one interval (the outputs of QUADPACK `dqkNN`).
/// All four numeric estimates have integrand units times coordinate units;
/// `evaluations` is a dimensionless count. Arithmetic uses the caller type `T`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuleEstimate<T> {
    /// The Kronrod approximation to the integral of `f` (QUADPACK `result`).
    pub result: T,
    /// The estimate of the absolute error (QUADPACK `abserr`).
    pub abserr: T,
    /// The Kronrod approximation to the integral of `|f|` (QUADPACK `resabs`).
    pub resabs: T,
    /// The Kronrod approximation to the integral of `|f - result / (b - a)|` (QUADPACK
    /// `resasc`).
    pub resasc: T,
    /// The number of calls of `f`: the number of Kronrod points (0 when `a == b`).
    pub evaluations: u32,
}

/// Computes the area under a curve with one rule, and tells you how far off the answer may be.
/// Use it when you want one step and not a loop.
///
/// Applies one Gauss-Kronrod pair to `f` on `[a, b]`, with the QUADPACK error estimate.
///
/// This is QUADPACK `dqk15` to `dqk61` (choose with `pair`). With `centr = (a + b) / 2` and
/// `hlgth = (b - a) / 2`, `f` is evaluated at `centr`, then at `centr -+ hlgth * x` for the
/// Gauss nodes `x`, then for the other Kronrod nodes. The error estimate is
///
/// ```text
/// abserr = |(kronrod_sum - gauss_sum) * hlgth|
/// if resasc != 0 and abserr != 0: abserr = resasc * min(1, (200 * abserr / resasc)^1.5)
/// if resabs > uflow / (50 * epmach): abserr = max(50 * epmach * resabs, abserr)
/// ```
///
/// with `epmach` = [`Float::EPSILON`] and `uflow` = [`Float::MIN_POSITIVE`] of the type.
/// `b < a` is allowed and gives the negative `result` (the same bits; `resabs`, `resasc` and
/// `abserr` do not change). `a == b` gives zeros and does not call `f` (QUADPACK calls `f`).
///
/// If the sum of the limits overflows, the limits are halved before adding them to keep
/// the midpoint finite.
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`), including intermediate sums.
/// See the crate precision contract and `spec/gauss_kronrod.yaml` for source/read status.
/// Table nodes and weights are stored as `f64` and rounded once to `T` before use.
/// For one interval with an error estimate; use [`qag`](fn@crate::qag) to subdivide until a
/// tolerance is met and [`gauss_legendre`](fn@crate::gauss_legendre) when no estimate is needed.
/// `a`, `b` are finite, in the units of `x`; `result` and `abserr` have the units of `f`
/// times `x`. `f32` and `f64` work; the roundoff floor is `50 * EPSILON * resabs`.
/// A common mistake is to ignore `abserr`: this call applies no tolerance.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: a limit is not finite.
/// - [`Error::NonFiniteValue`]: `f` returned NaN or an infinite value.
///
/// # Examples
///
/// ```
/// use ricemath_quad::{Pair, gauss_kronrod};
/// let r = gauss_kronrod(|x: f64| x.cos(), 0.0, 1.0, Pair::Gk21).unwrap();
/// assert!((r.result - 1.0_f64.sin()).abs() <= r.abserr);
/// assert_eq!(r.evaluations, 21);
/// ```
///
/// # How it fits
/// It runs a Gauss rule and a Kronrod rule on the same points and compares them: a [Gauss–Kronrod pair](https://en.wikipedia.org/wiki/Gauss%E2%80%93Kronrod_quadrature_formula).
/// [`qag`](fn@crate::qag) repeats this rule on smaller and smaller pieces. [`gauss_legendre`](fn@crate::gauss_legendre) is the Gauss rule alone.
///
/// # See also
///
/// - [`qag`](fn@crate::qag): adaptive subdivision with these pairs.
/// - [`gauss_legendre`](fn@crate::gauss_legendre): a fixed Gauss rule, no estimate.
/// - [`Pair::kronrod_points`]: the integrand calls of each pair.
///
/// # References
///
/// - Method: `docs/methods/kronrod.md#gauss_kronrod`.
/// - Piessens, QUADPACK Fortran routines dqag, dqage, dqags, dqagse, dqagi, dqagie, dqk15 to dqk61, dqk15i, dqelg, dqpsrt (public domain) (constants; locator: subroutines dqk15 to dqk61 (prologue, data statements and code); read: direct).
/// - Piessens 1983, QUADPACK: A Subroutine Package for Automatic Integration (see-also; locator: missing; read: none).
pub fn gauss_kronrod<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    pair: Pair,
) -> Result<RuleEstimate<T>, Error<T>> {
    check_finite_limits(a, b)?;
    if a == b {
        return Ok(RuleEstimate {
            result: T::ZERO,
            abserr: T::ZERO,
            resabs: T::ZERO,
            resasc: T::ZERO,
            evaluations: 0,
        });
    }
    apply(&mut f, a, b, pair)
}

/// The rule without the input checks, for the adaptive routines (finite `a != b`).
/// Crate-internal.
pub(crate) fn apply<T: Float, F: FnMut(T) -> T>(
    f: &mut F,
    a: T,
    b: T,
    pair: Pair,
) -> Result<RuleEstimate<T>, Error<T>> {
    let t = pair.table();
    let m = t.xgk.len();
    let invalid = || Error::InvalidInput {
        reason: "invalid Gauss-Kronrod table index",
    };
    let wgk = |j: usize| t.wgk.get(j).copied().map(T::from_f64).ok_or_else(invalid);
    let centr = midpoint(a, b);
    let hlgth = T::HALF * (b - a);
    let dhlgth = hlgth.abs();
    let mut fv1 = [T::ZERO; 31];
    let mut fv2 = [T::ZERO; 31];
    let fc = eval(f, centr)?;
    let mut gauss_sum = if pair.gauss_points() % 2 == 1 {
        T::from_f64(*t.wg.last().ok_or_else(invalid)?) * fc
    } else {
        T::ZERO
    };
    let mut kronrod_sum = wgk(m - 1)? * fc;
    let mut resabs = kronrod_sum.abs();
    for j in (1..m - 1).step_by(2) {
        let absc = hlgth * T::from_f64(*t.xgk.get(j).ok_or_else(invalid)?);
        let fval1 = eval(f, centr - absc)?;
        let fval2 = eval(f, centr + absc)?;
        *fv1.get_mut(j).ok_or_else(invalid)? = fval1;
        *fv2.get_mut(j).ok_or_else(invalid)? = fval2;
        let fsum = fval1 + fval2;
        gauss_sum += T::from_f64(*t.wg.get(j / 2).ok_or_else(invalid)?) * fsum;
        kronrod_sum += wgk(j)? * fsum;
        resabs += wgk(j)? * (fval1.abs() + fval2.abs());
    }
    for j in (0..m - 1).step_by(2) {
        let absc = hlgth * T::from_f64(*t.xgk.get(j).ok_or_else(invalid)?);
        let fval1 = eval(f, centr - absc)?;
        let fval2 = eval(f, centr + absc)?;
        *fv1.get_mut(j).ok_or_else(invalid)? = fval1;
        *fv2.get_mut(j).ok_or_else(invalid)? = fval2;
        let fsum = fval1 + fval2;
        kronrod_sum += wgk(j)? * fsum;
        resabs += wgk(j)? * (fval1.abs() + fval2.abs());
    }
    let reskh = kronrod_sum * T::HALF;
    let mut resasc = wgk(m - 1)? * (fc - reskh).abs();
    for j in 0..m - 1 {
        resasc += wgk(j)?
            * ((*fv1.get(j).ok_or_else(invalid)? - reskh).abs()
                + (*fv2.get(j).ok_or_else(invalid)? - reskh).abs());
    }
    let result = kronrod_sum * hlgth;
    resabs *= dhlgth;
    resasc *= dhlgth;
    let mut abserr = ((kronrod_sum - gauss_sum) * hlgth).abs();
    if resasc != T::ZERO && abserr != T::ZERO {
        let ratio = T::from_u32(200) * abserr / resasc;
        abserr = resasc * T::ONE.min(ratio.powf(T::from_f64(1.5)));
    }
    let epmach50 = T::EPSILON * T::from_u32(50);
    if resabs > T::MIN_POSITIVE / epmach50 {
        abserr = (epmach50 * resabs).max(abserr);
    }
    Ok(RuleEstimate {
        result,
        abserr,
        resabs,
        resasc,
        evaluations: pair.kronrod_points(),
    })
}

#[cfg(test)]
mod tests {
    use super::{Pair, gauss_kronrod};
    use crate::outcome::Error;

    #[test]
    fn pair_facts() {
        let facts: [(u32, u32, u32); 6] =
            Pair::ALL.map(|p| (p.key(), p.gauss_points(), p.kronrod_points()));
        assert_eq!(
            facts,
            [
                (1, 7, 15),
                (2, 10, 21),
                (3, 15, 31),
                (4, 20, 41),
                (5, 25, 51),
                (6, 30, 61)
            ]
        );
        for p in Pair::ALL {
            assert_eq!(u32::try_from(p.table().xgk.len()), Ok(p.gauss_points() + 1));
            assert_eq!(p.name()[2..].parse::<u32>(), Ok(p.kronrod_points()));
        }
    }

    #[test]
    fn counts_symmetry_and_errors() {
        for p in Pair::ALL {
            let mut calls = 0;
            let r = gauss_kronrod(
                |x: f32| {
                    calls += 1;
                    1.0 / (1.0 + x * x)
                },
                -1.0,
                3.0,
                p,
            )
            .unwrap();
            assert_eq!(
                (calls, r.evaluations),
                (p.kronrod_points(), p.kronrod_points())
            );
            let s = gauss_kronrod(|x: f32| 1.0 / (1.0 + x * x), 3.0, -1.0, p).unwrap();
            assert_eq!(s.result.to_bits(), (-r.result).to_bits());
            assert_eq!(
                (s.abserr.to_bits(), s.resabs.to_bits(), s.resasc.to_bits()),
                (r.abserr.to_bits(), r.resabs.to_bits(), r.resasc.to_bits())
            );
        }
        assert!(matches!(
            gauss_kronrod(|x: f64| x, 0.0, f64::NEG_INFINITY, Pair::Gk15),
            Err(Error::InvalidInput { .. })
        ));
        let z = gauss_kronrod(|_: f64| panic!("called"), 2.0, 2.0, Pair::Gk61).unwrap();
        assert_eq!((z.result.to_bits(), z.evaluations), (0.0_f64.to_bits(), 0));
        assert!(matches!(
            gauss_kronrod(|x: f64| if x.to_bits() == 0.5_f64.to_bits() { f64::NAN } else { x }, 0.0, 1.0, Pair::Gk21),
            Err(Error::NonFiniteValue { x, .. }) if x.to_bits() == 0.5_f64.to_bits()
        ));
    }
}
