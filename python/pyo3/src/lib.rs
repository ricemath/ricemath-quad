//! Python bindings for sampled quadrature and epsilon extrapolation.
mod errors;
mod sampled;
mod types;
use pyo3::prelude::*;
#[pymodule]
fn ricemath_quad_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", ricemath_quad::VERSION)?;
    m.add("QuadError", m.py().get_type::<errors::QuadError>())?;
    m.add(
        "InvalidInputError",
        m.py().get_type::<errors::InvalidInputError>(),
    )?;
    m.add(
        "NonFiniteValueError",
        m.py().get_type::<errors::NonFiniteValueError>(),
    )?;
    m.add_class::<types::Extrapolation>()?;
    m.add_class::<types::Status>()?;
    m.add_class::<types::Pair>()?;
    macro_rules! register { ($($name:ident),+) => { $(m.add_function(wrap_pyfunction!(sampled::$name, m)?)?;)+ }; }
    register!(
        trapezoid,
        trapezoid_f32,
        trapezoid_x,
        trapezoid_x_f32,
        simpson,
        simpson_f32,
        epsilon_limit,
        epsilon_limit_f32,
        gauss_legendre_orders,
        pair_points
    );
    Ok(())
}
