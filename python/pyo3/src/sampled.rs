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
// Weights, running integrals and integrals with uncertainty: the core call in the caller type.
use ricemath_quad::sampled as sm;
fn bad<T: Float>(reason: &'static str) -> Error<T> {
    Error::InvalidInput { reason }
}
fn same<T: Float>(lengths: &[usize]) -> Result<(), Error<T>> {
    if lengths.windows(2).all(|w| w.first() == w.get(1)) {
        Ok(())
    } else {
        Err(bad("arrays must have the lengths that the call requires"))
    }
}
macro_rules! fill {
    ($name:ident, $t:ty, ($($a:ident),+), ($($s:ident),*), $call:path) => {
        #[pyfunction]
        pub(crate) fn $name($($a: Vec<$t>,)+ $($s: $t),*) -> PyResult<Vec<$t>> {
            let first = [$($a.len()),+][0];
            same::<$t>(&[$($a.len()),+]).map_err(convert)?;
            let mut out = vec![0.0; first];
            $call($(&$a,)+ $($s,)* &mut out).map_err(convert)?;
            Ok(out)
        }
    };
}
macro_rules! pair {
    ($name:ident, $t:ty, ($($a:ident),+), ($($s:ident: $st:ty),*), $call:path) => {
        #[pyfunction]
        pub(crate) fn $name($($a: Vec<$t>,)+ $($s: $st),*) -> PyResult<($t, $t)> {
            same::<$t>(&[$($a.len()),+]).map_err(convert)?;
            $call($(&$a,)+ $($s),*).map_err(convert)
        }
    };
}
macro_rules! sampled_py {
    ($t:ty, $wt:ident, $cte:ident, $ct:ident, $ws:ident, $cs:ident, $wb:ident, $sx:ident,
     $tu:ident, $su:ident, $cov:ident, $com:ident, $txy:ident, $peak:ident) => {
        fill!($wt, $t, (x), (), sm::weights_trapezoid_x);
        fill!($cte, $t, (x, y), (), sm::cumulative_trapezoid_x);
        #[pyfunction]
        pub(crate) fn $ct(y: Vec<$t>, dx: $t) -> PyResult<Vec<$t>> {
            let mut out = vec![0.0; y.len()];
            sm::cumulative_trapezoid(&y, dx, &mut out).map_err(convert)?;
            Ok(out)
        }
        fill!($ws, $t, (x), (), sm::weights_simpson_x);
        fill!($cs, $t, (x, y), (), sm::cumulative_simpson_x);
        #[pyfunction]
        pub(crate) fn $wb(x: Vec<$t>, a: $t, b: $t) -> PyResult<Vec<$t>> {
            let mut out = vec![0.0; x.len()];
            sm::weights_between(&x, a, b, &mut out).map_err(convert)?;
            Ok(out)
        }
        #[pyfunction]
        pub(crate) fn $sx(x: Vec<$t>, y: Vec<$t>) -> PyResult<f64> {
            same::<$t>(&[x.len(), y.len()]).map_err(convert)?;
            sm::simpson_x(&x, &y).map(f64::from).map_err(convert)
        }
        pair!($tu, $t, (x, y, u_y), (), sm::trapezoid_x_u);
        #[pyfunction]
        pub(crate) fn $su(x: Vec<$t>, y: Vec<$t>, u_y: Vec<$t>) -> PyResult<($t, $t)> {
            same::<$t>(&[x.len(), y.len(), u_y.len()]).map_err(convert)?;
            let mut work = vec![0.0; x.len()];
            sm::simpson_x_u(&x, &y, &u_y, &mut work).map_err(convert)
        }
        #[pyfunction]
        pub(crate) fn $cov(weights: Vec<$t>, y: Vec<$t>, cov: Vec<$t>) -> PyResult<($t, $t)> {
            same::<$t>(&[weights.len(), y.len()]).map_err(convert)?;
            if weights.len().checked_mul(weights.len()) != Some(cov.len()) {
                return Err(convert(bad::<$t>("cov must hold n * n values")));
            }
            sm::integral_u_cov(&weights, &y, &cov).map_err(convert)
        }
        pair!($com, $t, (weights, y, u_y), (u_common: $t), sm::integral_u_with_common);
        pair!($txy, $t, (x, u_x, y, u_y), (), sm::trapezoid_xy_u);
        pair!($peak, $t, (x, y, u_y), (i_start: usize, i_end: usize, n_base: usize),
            sm::peak_area_with_baseline);
    };
}
sampled_py!(
    f64,
    weights_trapezoid_x,
    cumulative_trapezoid_x,
    cumulative_trapezoid,
    weights_simpson_x,
    cumulative_simpson_x,
    weights_between,
    simpson_x,
    trapezoid_x_u,
    simpson_x_u,
    integral_u_cov,
    integral_u_with_common,
    trapezoid_xy_u,
    peak_area_with_baseline
);
sampled_py!(
    f32,
    weights_trapezoid_x_f32,
    cumulative_trapezoid_x_f32,
    cumulative_trapezoid_f32,
    weights_simpson_x_f32,
    cumulative_simpson_x_f32,
    weights_between_f32,
    simpson_x_f32,
    trapezoid_x_u_f32,
    simpson_x_u_f32,
    integral_u_cov_f32,
    integral_u_with_common_f32,
    trapezoid_xy_u_f32,
    peak_area_with_baseline_f32
);
