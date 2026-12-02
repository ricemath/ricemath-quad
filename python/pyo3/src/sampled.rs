//! Sampled rules forwarded to the core in the requested precision.
use crate::{errors::convert, types::Extrapolation};
use pyo3::{prelude::*, types::PyTuple};
use ricemath_quad::{EpsilonTable, Error, Float};

fn epsilon<T: Float>(terms: &[T]) -> Result<Extrapolation, Error<T>> {
    let (&first, rest) = terms.split_first().ok_or(Error::InvalidInput {
        reason: "at least one term is required",
    })?;
    let mut table = EpsilonTable::new();
    let mut result = table.push(first);
    for &term in rest {
        result = table.push(term);
    }
    Ok(Extrapolation {
        value: result.value.to_f64(),
        abserr: result.abserr.to_f64(),
    })
}
macro_rules! uniform {
    ($name:ident, $rule:ident, $t:ty) => {
        #[pyfunction]
        pub(crate) fn $name(y: Vec<$t>, dx: $t) -> PyResult<f64> {
            ricemath_quad::$rule(&y, dx).map(f64::from).map_err(convert)
        }
    };
}
uniform!(trapezoid, trapezoid, f64);
uniform!(trapezoid_f32, trapezoid, f32);
uniform!(simpson, simpson, f64);
uniform!(simpson_f32, simpson, f32);
macro_rules! coordinates {
    ($name:ident, $t:ty) => {
        #[pyfunction]
        pub(crate) fn $name(x: Vec<$t>, y: Vec<$t>) -> PyResult<f64> {
            ricemath_quad::trapezoid_x(&x, &y)
                .map(f64::from)
                .map_err(convert)
        }
    };
}
coordinates!(trapezoid_x, f64);
coordinates!(trapezoid_x_f32, f32);
macro_rules! sequence {
    ($name:ident, $t:ty) => {
        #[pyfunction]
        pub(crate) fn $name(terms: Vec<$t>) -> PyResult<Extrapolation> {
            epsilon(&terms).map_err(convert)
        }
    };
}
sequence!(epsilon_limit, f64);
sequence!(epsilon_limit_f32, f32);
#[pyfunction]
pub(crate) fn gauss_legendre_orders(py: Python<'_>) -> PyResult<Bound<'_, PyTuple>> {
    PyTuple::new(py, ricemath_quad::GAUSS_LEGENDRE_ORDERS.iter().copied())
}
#[pyfunction]
pub(crate) fn pair_points(pair: &Bound<'_, PyAny>) -> PyResult<u32> {
    let pair = match pair.extract::<u32>() {
        Ok(value) => value,
        Err(e) if e.is_instance_of::<pyo3::exceptions::PyOverflowError>(pair.py()) => return Ok(0),
        Err(e) => return Err(e),
    };
    Ok(ricemath_quad::Pair::ALL
        .iter()
        .find(|p| p.key() == pair)
        .map_or(0, |p| p.kronrod_points()))
}
