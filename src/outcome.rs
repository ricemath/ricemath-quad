#![expect(
    clippy::must_use_candidate,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! The result, status and error types of every routine, and the shared input checks.

use core::fmt;

use crate::float::Float;

/// Why an adaptive routine ended. Design point Q4 of `PLAN.md`.
///
/// The values `SubdivisionLimit` to `Divergent` are the QUADPACK codes `ier = 1` to `ier = 5`.
/// A status other than [`Status::Converged`] comes with the best value that the routine has;
/// its error estimate is less reliable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Status {
    /// The error estimate meets the tolerance (QUADPACK `ier = 0`).
    Converged,
    /// The work area is full: the routine needs more subintervals than its capacity
    /// (QUADPACK `ier = 1`).
    SubdivisionLimit,
    /// Roundoff error prevents the tolerance (QUADPACK `ier = 2`).
    Roundoff,
    /// The integrand behaves very badly at some points of the interval (QUADPACK `ier = 3`).
    BadIntegrand,
    /// The extrapolation does not converge (QUADPACK `ier = 4`).
    NoConvergence,
    /// The integral is probably divergent or converges very slowly (QUADPACK `ier = 5`).
    Divergent,
    /// The next step would call the integrand more often than `Options::max_evaluations`.
    EvaluationLimit,
}

impl Status {
    /// The QUADPACK error code `ier` of the status (`EvaluationLimit`: 1, as QUADPACK has no
    /// evaluation limit and its nearest code is the subdivision limit).
    ///
    /// # Usage
    ///
    /// Use this dimensionless code when comparing results with QUADPACK.
    /// Every status is accepted; codes range from 0 to 5.
    /// Inspect the status itself to distinguish evaluation and subdivision limits:
    /// both map to 1, so a code alone loses that distinction.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_quad::Status;
    /// assert_eq!(Status::Converged.ier(), 0);
    /// assert_eq!(Status::EvaluationLimit.ier(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// [`Integral::is_converged`] tests success without converting to a numeric code.
    pub fn ier(self) -> u32 {
        match self {
            Self::Converged => 0,
            Self::SubdivisionLimit | Self::EvaluationLimit => 1,
            Self::Roundoff => 2,
            Self::BadIntegrand => 3,
            Self::NoConvergence => 4,
            Self::Divergent => 5,
        }
    }
}

/// The result of an adaptive routine. Design point Q4 of `PLAN.md`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Integral<T> {
    /// The approximation to the integral.
    pub value: T,
    /// The estimate of the absolute error.
    pub abserr: T,
    /// The number of calls of the integrand.
    pub evaluations: u32,
    /// The number of subintervals of the final partition (QUADPACK `last`), or for the double
    /// exponential rules and Romberg the number of levels.
    pub steps: u32,
    /// Why the routine ended.
    pub status: Status,
}

impl<T> Integral<T> {
    /// True when the status is [`Status::Converged`].
    ///
    /// # Usage
    ///
    /// Check this before relying on an adaptive result's requested accuracy.
    /// It accepts any integral and reads only its status; it does not recompute error.
    /// An `Ok` result can still have a nonconverged status and a best available value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_quad::{Integral, Status};
    /// let result = Integral {
    ///     value: 0.0_f64, abserr: 0.0, evaluations: 0, steps: 0,
    ///     status: Status::Converged,
    /// };
    /// assert!(result.is_converged());
    /// ```
    ///
    /// # See also
    ///
    /// [`Status::ier`] converts the stopping status to a QUADPACK code.
    pub fn is_converged(&self) -> bool {
        self.status == Status::Converged
    }
}

/// Why a routine gave no result. Design point Q5 of `PLAN.md`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Error<T> {
    /// An argument or an option is not valid (for example a NaN limit, a tolerance below the
    /// QUADPACK limit, or a rule order that has no table).
    InvalidInput {
        /// What is wrong.
        reason: &'static str,
    },
    /// The integrand returned NaN or an infinite value.
    NonFiniteValue {
        /// The argument of the call.
        x: T,
        /// The value returned.
        value: T,
    },
}

impl<T: Float> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { reason } => write!(f, "invalid input: {reason}"),
            Self::NonFiniteValue { x, value } => {
                write!(f, "the integrand returned {value} at x = {x}")
            }
        }
    }
}

impl<T: Float> core::error::Error for Error<T> {}

/// Checks that both limits are finite numbers. Crate-internal.
pub(crate) fn check_finite_limits<T: Float>(a: T, b: T) -> Result<(), Error<T>> {
    if a.is_finite() && b.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            reason: "the limits must be finite",
        })
    }
}

/// Calls `f` and turns NaN or an infinite value into an error. Crate-internal.
#[inline]
pub(crate) fn eval<T: Float, F: FnMut(T) -> T>(f: &mut F, x: T) -> Result<T, Error<T>> {
    let value = f(x);
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::NonFiniteValue { x, value })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, Integral, Status, check_finite_limits, eval};

    #[test]
    fn limits_and_values() {
        assert_eq!(check_finite_limits(0.0_f64, 1.0), Ok(()));
        assert!(check_finite_limits(f64::NAN, 1.0).is_err());
        assert!(check_finite_limits(0.0_f32, f32::INFINITY).is_err());
        assert_eq!(eval(&mut |x: f64| 2.0 * x, 1.5), Ok(3.0));
        assert_eq!(
            eval(&mut |_x: f64| f64::INFINITY, 0.5),
            Err(Error::NonFiniteValue {
                x: 0.5,
                value: f64::INFINITY
            })
        );
    }

    #[test]
    fn status_codes() {
        let codes = [
            Status::Converged,
            Status::SubdivisionLimit,
            Status::Roundoff,
            Status::BadIntegrand,
            Status::NoConvergence,
            Status::Divergent,
            Status::EvaluationLimit,
        ]
        .map(Status::ier);
        assert_eq!(codes, [0, 1, 2, 3, 4, 5, 1]);
        let r = Integral {
            value: 1.0_f64,
            abserr: 0.0,
            evaluations: 21,
            steps: 1,
            status: Status::Converged,
        };
        assert!(r.is_converged());
    }

    #[cfg(feature = "std")]
    #[test]
    #[expect(
        unused_extern_crates,
        reason = "lint standard v1 baseline: refactory clears it"
    )]
    fn errors_display() {
        extern crate std;
        use std::string::ToString;
        let e: Error<f64> = Error::InvalidInput { reason: "x" };
        assert_eq!(e.to_string(), "invalid input: x");
        let e: Error<f64> = Error::NonFiniteValue {
            x: 1.0,
            value: f64::NAN,
        };
        assert_eq!(e.to_string(), "the integrand returned NaN at x = 1");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
