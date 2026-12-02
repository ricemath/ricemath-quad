//! Structured Python exceptions for core errors.
use pyo3::{exceptions::PyException, prelude::*};
use ricemath_quad::{Error, Float};
pyo3::create_exception!(
    ricemath_quad_pyo3,
    QuadError,
    PyException,
    "A quadrature error."
);
pyo3::create_exception!(
    ricemath_quad_pyo3,
    NonFiniteValueError,
    QuadError,
    "A nonfinite integrand value."
);
pyo3::create_exception!(
    ricemath_quad_pyo3,
    InvalidInputError,
    QuadError,
    "An invalid input."
);

pub(crate) fn convert<T: Float>(error: Error<T>) -> PyErr {
    Python::attach(|py| {
        let (error, code, name) = match error {
            Error::InvalidInput { reason } => {
                let e = InvalidInputError::new_err(reason);
                if let Err(e) = e.value(py).setattr("reason", reason) {
                    return e;
                }
                (e, 3, "invalid_input")
            }
            Error::NonFiniteValue { x, value } => {
                let e = NonFiniteValueError::new_err("non_finite_value");
                if let Err(e) = e
                    .value(py)
                    .setattr("x", x.to_f64())
                    .and_then(|()| e.value(py).setattr("value", value.to_f64()))
                {
                    return e;
                }
                (e, 2, "non_finite_value")
            }
            _ => (QuadError::new_err("unknown_error"), 7, "unknown_error"),
        };
        match error
            .value(py)
            .setattr("code", code)
            .and_then(|()| error.value(py).setattr("code_name", name))
        {
            Ok(()) => error,
            Err(e) => e,
        }
    })
}
