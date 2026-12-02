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
        #[pyclass(eq, eq_int, rename_all = "SCREAMING_SNAKE_CASE", module = "ricemath_quad_pyo3")]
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
