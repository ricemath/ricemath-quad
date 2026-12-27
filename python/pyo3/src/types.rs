//! Python result and enumeration types.
//!
//! `Status` and `Pair` are the `IntEnum` classes of `pyrmathquad._enums`. This module hands out
//! their members; it defines no enum class of its own.
use pyo3::prelude::*;
/// An extrapolated value and absolute error estimate.
#[pyclass(frozen, eq, get_all, module = "pyrmathquad._native_pyo3")]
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
/// Termination status code; the Python member is `pyrmathquad._enums.Status`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Status {
    Converged = 0,
    SubdivisionLimit = 1,
    Roundoff = 2,
    BadIntegrand = 3,
    NoConvergence = 4,
    Divergent = 5,
    EvaluationLimit = 6,
    Unknown = 7,
}
/// The member of the Python enum `name` (`Status`) for `code`.
pub(crate) fn member(py: Python<'_>, name: &str, code: u32) -> PyResult<Py<PyAny>> {
    Ok(py
        .import("pyrmathquad._enums")?
        .getattr(name)?
        .call1((code,))?
        .unbind())
}
#[rustfmt::skip]
macro_rules! record { ($name:ident, $($field:ident: $t:ty),+) => {
        #[doc = stringify!($name)] #[pyclass(frozen, eq, get_all, module = "pyrmathquad._native_pyo3")]
        #[derive(Clone, Debug, PartialEq)] pub(crate) struct $name { $(pub(crate) $field: $t),+ }
        #[pymethods] impl $name { #[new] fn new($($field: $t),+) -> Self { Self { $($field),+ } } }
    }; }
record!(Options, epsabs: f64, epsrel: f64, max_evaluations: u32);
record!(RuleEstimate, result: f64, abserr: f64, resabs: f64, resasc: f64, evaluations: u32);
/// An integral result; `status` is the `Status` member, read as an attribute.
#[derive(Clone, Debug, PartialEq)]
#[pyclass(frozen, eq, module = "pyrmathquad._native_pyo3")]
pub(crate) struct Integral {
    #[pyo3(get)]
    pub(crate) value: f64,
    #[pyo3(get)]
    pub(crate) abserr: f64,
    #[pyo3(get)]
    pub(crate) evaluations: u32,
    #[pyo3(get)]
    pub(crate) steps: u32,
    pub(crate) status_code: u32,
}
#[pymethods]
impl Integral {
    #[new]
    fn new(value: f64, abserr: f64, evaluations: u32, steps: u32, status: u32) -> Self {
        Self {
            value,
            abserr,
            evaluations,
            steps,
            status_code: status,
        }
    }
    #[getter]
    fn status(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        member(py, "Status", self.status_code)
    }
}
#[rustfmt::skip]
impl Options { pub(crate) fn core<T: ricemath_quad::Float>(&self) -> ricemath_quad::Options<T> { let mut o = ricemath_quad::Options::default(); o.epsabs = T::from_f64(self.epsabs); o.epsrel = T::from_f64(self.epsrel); o.max_evaluations = self.max_evaluations; o } }
#[rustfmt::skip]
impl<T: ricemath_quad::Float> From<ricemath_quad::Integral<T>> for Integral {
    fn from(r: ricemath_quad::Integral<T>) -> Self { use ricemath_quad::Status as S; let status = match r.status {
            S::Converged => Status::Converged, S::SubdivisionLimit => Status::SubdivisionLimit, S::Roundoff => Status::Roundoff, S::BadIntegrand => Status::BadIntegrand, S::NoConvergence => Status::NoConvergence, S::Divergent => Status::Divergent, S::EvaluationLimit => Status::EvaluationLimit, _ => Status::Unknown, };
        Self::new(r.value.to_f64(), r.abserr.to_f64(), r.evaluations, r.steps, status as u32)
    } }
