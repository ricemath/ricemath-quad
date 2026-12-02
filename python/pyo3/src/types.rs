//! Python result and enumeration types.
use pyo3::prelude::*;
/// An extrapolated value and absolute error estimate.
#[pyclass(frozen, eq, get_all, module = "ricemath_quad_pyo3")]
#[derive(Debug, PartialEq)]
pub(crate) struct Extrapolation {
    pub(crate) value: f64,
    pub(crate) abserr: f64,
}
#[pymethods]
impl Extrapolation {
    #[new]
    fn new(value: f64, abserr: f64) -> Self {
        Self { value, abserr }
    }
}
macro_rules! enumeration {
    ($name:ident, $($variant:ident = $value:literal);+ $(;)?) => {
        #[doc = stringify!($name)]
        #[pyclass(eq, eq_int, from_py_object, rename_all = "SCREAMING_SNAKE_CASE", module = "ricemath_quad_pyo3")]
        #[derive(Clone, Debug, PartialEq)]
        pub(crate) enum $name { $($variant = $value),+ }
        #[pymethods]
        impl $name {
            fn __index__(&self) -> u32 { self.clone() as u32 }
        }
    };
}
enumeration!(Status, Converged = 0; SubdivisionLimit = 1; Roundoff = 2; BadIntegrand = 3;
    NoConvergence = 4; Divergent = 5; EvaluationLimit = 6; Unknown = 7);
enumeration!(Pair, Gk15 = 1; Gk21 = 2; Gk31 = 3; Gk41 = 4; Gk51 = 5; Gk61 = 6);
macro_rules! record {
    ($name:ident, $($field:ident: $t:ty),+) => {
        #[doc = stringify!($name)]
        #[pyclass(frozen, eq, get_all, module = "ricemath_quad_pyo3")]
        #[derive(Clone, Debug, PartialEq)]
        pub(crate) struct $name { $(pub(crate) $field: $t),+ }
        #[pymethods]
        impl $name {
            #[new]
            fn new($($field: $t),+) -> Self { Self { $($field),+ } }
        }
    };
}
record!(Options, epsabs: f64, epsrel: f64, max_evaluations: u32);
record!(Integral, value: f64, abserr: f64, evaluations: u32, steps: u32, status: Status);
record!(RuleEstimate, result: f64, abserr: f64, resabs: f64, resasc: f64, evaluations: u32);
impl Options {
    pub(crate) fn core<T: ricemath_quad::Float>(&self) -> ricemath_quad::Options<T> {
        let mut o = ricemath_quad::Options::default();
        o.epsabs = T::from_f64(self.epsabs);
        o.epsrel = T::from_f64(self.epsrel);
        o.max_evaluations = self.max_evaluations;
        o
    }
}
impl<T: ricemath_quad::Float> From<ricemath_quad::Integral<T>> for Integral {
    fn from(r: ricemath_quad::Integral<T>) -> Self {
        use ricemath_quad::Status as S;
        let status = match r.status {
            S::Converged => Status::Converged,
            S::SubdivisionLimit => Status::SubdivisionLimit,
            S::Roundoff => Status::Roundoff,
            S::BadIntegrand => Status::BadIntegrand,
            S::NoConvergence => Status::NoConvergence,
            S::Divergent => Status::Divergent,
            S::EvaluationLimit => Status::EvaluationLimit,
            _ => Status::Unknown,
        };
        Self::new(
            r.value.to_f64(),
            r.abserr.to_f64(),
            r.evaluations,
            r.steps,
            status,
        )
    }
}
