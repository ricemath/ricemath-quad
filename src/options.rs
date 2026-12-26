//! The options of every adaptive routine: tolerances and the evaluation limit.

use crate::float::Float;
use crate::outcome::Error;

/// Tolerances and the evaluation limit of an adaptive routine. Design point Q3 of `PLAN.md`.
///
/// A routine stops with [`Status::Converged`](crate::Status::Converged) when its error estimate
/// `abserr` and its value `v` satisfy
///
/// ```text
/// abserr <= max(epsabs, epsrel * |v|)
/// ```
///
/// This is the rule of QUADPACK (`errbnd`) and of `scipy.integrate.quad`.
///
/// Defaults: `epsabs = epsrel = 1.49e-8` for `f64` (the defaults of `scipy.integrate.quad`)
/// and `3.45e-4` for `f32` (about the square root of the f32 epsilon, as `1.49e-8` is for f64);
/// `max_evaluations = 100_000`. Change a field after [`Options::default`]:
///
/// ```
/// let mut options = ricemath_quad::Options::<f64>::default();
/// options.epsrel = 1e-12;
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Options<T> {
    /// The absolute tolerance, in integral units. Finite and at least 0.
    pub epsabs: T,
    /// The dimensionless relative tolerance. Finite and at least 0.
    pub epsrel: T,
    /// The largest number of calls of the integrand. At least 1. A routine stops with
    /// [`Status::EvaluationLimit`](crate::Status::EvaluationLimit) before a step that would
    /// pass it.
    pub max_evaluations: u32,
}

impl<T: Float> Default for Options<T> {
    fn default() -> Self {
        let tol = if T::MANTISSA_DIGITS == 53 {
            1.49e-8
        } else {
            3.45e-4
        };
        Self {
            epsabs: T::from_f64(tol),
            epsrel: T::from_f64(tol),
            max_evaluations: 100_000,
        }
    }
}

impl<T: Float> Options<T> {
    /// Gives the largest error that the settings accept for a value `v`.
    /// Use it to compare an error estimate with the goal.
    ///
    /// The tolerance on the error estimate at the value `v`: `max(epsabs, epsrel * |v|)`
    /// (QUADPACK `errbnd`).
    ///
    /// # Usage
    ///
    /// Use this to compare an absolute error estimate with the requested accuracy at `v`.
    /// `v` and `epsabs` have integral units; `epsrel` is dimensionless.
    /// Use finite `v` and validated options; this method does not validate the fields.
    /// Near zero, use a positive absolute tolerance rather than relying on relative error.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_quad::Options;
    /// let options = Options::<f64>::default();
    /// assert_eq!(options.tolerance(-2.0), 2.0 * options.epsrel);
    /// ```
    ///
    /// # How it fits
    /// A routine stops with `Converged` when its error estimate is at most this number.
    /// Check the fields first with [`Options::validate`].
    ///
    /// # See also
    ///
    /// [`Options::validate`] checks the fields before they are used.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/options.md#optionstolerance`.
    #[inline]
    pub fn tolerance(&self, v: T) -> T {
        self.epsabs.max(self.epsrel * v.abs())
    }

    /// Checks the accuracy settings before you use them.
    /// Use it when you build settings from user input.
    ///
    /// Checks the fields.
    ///
    /// # Usage
    ///
    /// Check options after changing their fields; integration routines also check them.
    /// `epsabs` has integral units and `epsrel` is dimensionless.
    /// The tolerances must be finite and at least 0, and `max_evaluations` at least 1. As in
    /// QUADPACK (`ier = 6`), `epsabs <= 0` together with `epsrel < max(50 * EPSILON, 0.5e-28)`
    /// is not valid. The floor depends on the type: do not request f64 precision from f32.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for negative or non-finite tolerances, zero
    /// `max_evaluations`, or zero `epsabs` with `epsrel` below the floor above.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_quad::Options;
    /// let mut options = Options::<f64>::default();
    /// options.epsabs = 0.0;
    /// options.validate().unwrap();
    /// options.max_evaluations = 0;
    /// assert!(options.validate().is_err());
    /// ```
    ///
    /// # How it fits
    /// Every integration function runs this check itself, so call it only to report a bad setting early.
    /// [`Options::tolerance`] gives the goal that the error estimate must meet.
    ///
    /// # See also
    ///
    /// [`Options::tolerance`] computes the stopping threshold from valid fields.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/options.md#optionsvalidate`.
    pub fn validate(&self) -> Result<(), Error<T>> {
        let ok = |v: T| v.is_finite() && v >= T::ZERO;
        if !ok(self.epsabs) {
            return Err(Error::InvalidInput {
                reason: "epsabs must be finite and at least 0",
            });
        }
        if !ok(self.epsrel) {
            return Err(Error::InvalidInput {
                reason: "epsrel must be finite and at least 0",
            });
        }
        let floor = (T::from_u32(50) * T::EPSILON).max(T::from_f64(0.5e-28));
        if self.epsabs <= T::ZERO && self.epsrel < floor {
            return Err(Error::InvalidInput {
                reason: "epsabs <= 0 needs epsrel >= max(50 * EPSILON, 0.5e-28)",
            });
        }
        if self.max_evaluations == 0 {
            return Err(Error::InvalidInput {
                reason: "max_evaluations must be at least 1",
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Options;
    use crate::outcome::Error;

    #[test]
    fn defaults() {
        let o = Options::<f64>::default();
        assert_eq!(
            (o.epsabs, o.epsrel, o.max_evaluations),
            (1.49e-8, 1.49e-8, 100_000)
        );
        let o = Options::<f32>::default();
        assert_eq!(o.epsrel, 3.45e-4_f32);
        assert_eq!(o.validate(), Ok(()));
    }

    #[test]
    fn tolerance_rule() {
        let o = Options::<f64> {
            epsabs: 1e-10,
            epsrel: 1e-6,
            ..Options::default()
        };
        assert_eq!(o.tolerance(-2.0), 2e-6);
        assert_eq!(o.tolerance(1e-6), 1e-10);
    }

    #[test]
    fn validate_rejects_bad_fields() {
        let bad = |f: fn(&mut Options<f64>)| {
            let mut o = Options::<f64>::default();
            f(&mut o);
            matches!(o.validate(), Err(Error::InvalidInput { .. }))
        };
        assert!(bad(|o| o.epsabs = f64::NAN));
        assert!(bad(|o| o.epsrel = -1.0));
        assert!(bad(|o| o.max_evaluations = 0));
        assert!(bad(|o| {
            o.epsabs = 0.0;
            o.epsrel = 10.0 * f64::EPSILON;
        }));
        let o = Options::<f64> {
            epsabs: 0.0,
            epsrel: 50.0 * f64::EPSILON,
            ..Options::default()
        };
        assert_eq!(o.validate(), Ok(()));
    }
}
