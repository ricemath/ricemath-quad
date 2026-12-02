//! Buffer protocol batches with transactional output on callback errors.
use crate::errors;
use pyo3::{
    buffer::{Element, PyBuffer},
    exceptions::{PyBufferError, PyValueError},
    prelude::*,
};
use ricemath_quad::{
    Error, Float,
    batch::{self, BatchError},
};
fn buffer<T: Element>(obj: &Bound<'_, PyAny>, write: bool) -> PyResult<PyBuffer<T>> {
    let b = PyBuffer::get(obj).map_err(|e| PyBufferError::new_err(e.to_string()))?;
    if !b.is_c_contiguous() || (write && b.readonly()) {
        return Err(PyBufferError::new_err(
            "buffer must be C-contiguous and outputs writable",
        ));
    }
    Ok(b)
}
fn length(argument: &'static str, expected: usize, found: usize) -> PyResult<()> {
    if expected != found {
        return Err(errors::batch(BatchError::LengthMismatch {
            argument,
            expected,
            found,
        }));
    }
    Ok(())
}
fn outputs<T: Element>(
    value: &Bound<'_, PyAny>,
    code: &Bound<'_, PyAny>,
    n: usize,
) -> PyResult<(PyBuffer<T>, PyBuffer<i32>)> {
    let v = buffer(value, true)?;
    let c = buffer(code, true)?;
    length("out_value", n, v.item_count())?;
    length("out_code", n, c.item_count())?;
    Ok((v, c))
}
fn write<T: Float + Element>(
    py: Python<'_>,
    buffers: &(PyBuffer<T>, PyBuffer<i32>),
    out: Vec<Result<T, Error<T>>>,
) -> PyResult<()> {
    let (values, codes): (Vec<_>, Vec<_>) = out
        .into_iter()
        .map(|v| match v {
            Ok(v) => (v, 0),
            Err(e) => (
                T::from_f64(f64::NAN),
                match e {
                    Error::InvalidInput { .. } => 3,
                    Error::NonFiniteValue { .. } => 2,
                    _ => 7,
                },
            ),
        })
        .unzip();
    buffers.0.copy_from_slice(py, &values)?;
    buffers.1.copy_from_slice(py, &codes)
}
macro_rules! precision {
    ($t:ty, $gl:ident, $tr:ident, $si:ident) => {
        #[pyfunction]
        pub(crate) fn $gl(
            f: &Bound<'_, PyAny>,
            a: &Bound<'_, PyAny>,
            b: &Bound<'_, PyAny>,
            n: u32,
            out_value: &Bound<'_, PyAny>,
            out_code: &Bound<'_, PyAny>,
        ) -> PyResult<()> {
            let py = f.py();
            let a = buffer::<$t>(a, false)?.to_vec(py)?;
            let b = buffer::<$t>(b, false)?.to_vec(py)?;
            length("b", a.len(), b.len())?;
            let buffers = outputs::<$t>(out_value, out_code, a.len())?;
            let mut out = vec![Ok(0.0); a.len()];
            let mut error = None;
            let result = batch::gauss_legendre_batch(
                |first, xs, values| {
                    if error.is_some() {
                        values.fill(<$t>::NAN);
                        return;
                    }
                    let result = f
                        .call1((first, xs.iter().map(|x| f64::from(*x)).collect::<Vec<_>>()))
                        .and_then(|v| v.extract::<Vec<$t>>())
                        .and_then(|v| {
                            if v.len() != values.len() {
                                return Err(PyValueError::new_err(
                                    "callback result length must equal xs length",
                                ));
                            }
                            values.copy_from_slice(&v);
                            Ok(())
                        });
                    if let Err(e) = result {
                        error = Some(e);
                        values.fill(<$t>::NAN);
                    }
                },
                &a,
                &b,
                n,
                &mut out,
            );
            if let Some(e) = error {
                return Err(e);
            }
            result.map_err(errors::batch)?;
            write(py, &buffers, out)
        }
        sampled!($t, $tr, trapezoid_batch);
        sampled!($t, $si, simpson_batch);
    };
}
macro_rules! sampled {
    ($t:ty, $name:ident, $rule:ident) => {
        #[pyfunction]
        pub(crate) fn $name(
            py: Python<'_>,
            y: &Bound<'_, PyAny>,
            series: usize,
            dx: &Bound<'_, PyAny>,
            out_value: &Bound<'_, PyAny>,
            out_code: &Bound<'_, PyAny>,
        ) -> PyResult<()> {
            let y = buffer::<$t>(y, false)?.to_vec(py)?;
            let dx = buffer::<$t>(dx, false)?.to_vec(py)?;
            let buffers = outputs::<$t>(out_value, out_code, series)?;
            let out = py
                .detach(move || {
                    let mut out = vec![Ok(0.0); series];
                    batch::$rule(&y, series, &dx, &mut out).map(|()| out)
                })
                .map_err(errors::batch)?;
            write(py, &buffers, out)
        }
    };
}
precision!(f64, gauss_legendre_batch, trapezoid_batch, simpson_batch);
precision!(
    f32,
    gauss_legendre_batch_f32,
    trapezoid_batch_f32,
    simpson_batch_f32
);
#[pyfunction]
pub(crate) fn batch_kernel() -> &'static str {
    batch::batch_kernel()
}
