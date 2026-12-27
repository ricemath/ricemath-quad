//! Python bindings for sampled quadrature and epsilon extrapolation.
mod batch;
mod errors;
mod keep;
mod rules;
mod sampled;
mod types;
use pyo3::prelude::*;
#[rustfmt::skip]
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(feature = "free-threaded", pymodule(name = "_native_pyo3", gil_used = false))]
fn ricemath_quad_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", ricemath_quad::VERSION)?;
    macro_rules! exceptions { ($($name:ident);+) => { $(m.add(stringify!($name), m.py().get_type::<errors::$name>())?;)+ }; }
    exceptions!(QuadError; InvalidInputError; NonFiniteValueError; LengthMismatchError; SampleLayoutError);
    m.add_class::<types::Extrapolation>()?;
    // The two enums are the classes of pyrmathquad._enums: the same objects in both layers.
    m.add("Status", m.py().import("pyrmathquad._enums")?.getattr("Status")?)?;
    m.add("Pair", m.py().import("pyrmathquad._enums")?.getattr("Pair")?)?;
    macro_rules! register { ($($name:ident);+) => { $(m.add_function(wrap_pyfunction!(sampled::$name, m)?)?;)+ }; }
    register!(trapezoid; trapezoid_f32; trapezoid_x; trapezoid_x_f32; simpson; simpson_f32;
        epsilon_limit; epsilon_limit_f32; gauss_legendre_orders; pair_points);
    register!(weights_trapezoid_x; weights_trapezoid_x_f32; cumulative_trapezoid_x; cumulative_trapezoid_x_f32; cumulative_trapezoid; cumulative_trapezoid_f32; weights_simpson_x; weights_simpson_x_f32; cumulative_simpson_x; cumulative_simpson_x_f32; weights_between; weights_between_f32; simpson_x; simpson_x_f32; trapezoid_x_u; trapezoid_x_u_f32; simpson_x_u; simpson_x_u_f32; integral_u_cov; integral_u_cov_f32; integral_u_with_common; integral_u_with_common_f32; trapezoid_xy_u; trapezoid_xy_u_f32; peak_area_with_baseline; peak_area_with_baseline_f32);
    m.add_class::<types::Options>()?; m.add_class::<types::Integral>()?; m.add_class::<types::RuleEstimate>()?;
    macro_rules! routines { ($($name:ident);+) => { $(m.add_function(wrap_pyfunction!(rules::$name, m)?)?;)+ }; }
    routines!(default_options; default_options_f32; gauss_legendre; gauss_legendre_f32; gauss_kronrod; gauss_kronrod_f32; qag; qag_f32; qags; qags_f32; qagi; qagi_f32; tanh_sinh; tanh_sinh_f32; exp_sinh; exp_sinh_f32; sinh_sinh; sinh_sinh_f32; romberg; romberg_f32; adaptive_simpson; adaptive_simpson_f32; cauchy_pv; cauchy_pv_f32; cauchy_pv_infinite; cauchy_pv_infinite_f32);
    macro_rules! batches { ($($name:ident);+) => { $(m.add_function(wrap_pyfunction!(batch::$name, m)?)?;)+ }; }
    batches!(batch_kernel; gauss_legendre_batch; gauss_legendre_batch_f32; trapezoid_batch; trapezoid_batch_f32; simpson_batch; simpson_batch_f32);
    Ok(())
}
