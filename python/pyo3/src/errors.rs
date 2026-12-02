//! Structured Python exceptions for core errors.
use pyo3::{create_exception, exceptions::PyException, prelude::*};
use ricemath_quad::{Error, Float};
macro_rules! exception {
    ($name:ident, $base:ident) => {
        create_exception!(ricemath_quad_pyo3, $name, $base, stringify!($name));
    };
}
exception!(QuadError, PyException);
exception!(NonFiniteValueError, QuadError);
exception!(InvalidInputError, QuadError);
pub(crate) fn convert<T: Float>(error: Error<T>) -> PyErr {
    Python::attach(|py| {
        let result = (|| -> PyResult<PyErr> {
            let (e, code, name) = match error {
                Error::InvalidInput { reason } => {
                    let e = InvalidInputError::new_err(reason);
                    e.value(py).setattr("reason", reason)?;
                    (e, 3, "invalid_input")
                }
                Error::NonFiniteValue { x, value } => {
                    let e = NonFiniteValueError::new_err("non_finite_value");
                    e.value(py).setattr("x", x.to_f64())?;
                    e.value(py).setattr("value", value.to_f64())?;
                    (e, 2, "non_finite_value")
                }
                _ => (QuadError::new_err("unknown_error"), 7, "unknown_error"),
            };
            e.value(py).setattr("code", code)?;
            e.value(py).setattr("code_name", name)?;
            Ok(e)
        })();
        result.unwrap_or_else(|e| e)
    })
}
