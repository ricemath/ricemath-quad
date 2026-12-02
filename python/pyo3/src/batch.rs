//! Buffer protocol batches with transactional output on callback errors.
use crate::errors;
#[rustfmt::skip]
use pyo3::{buffer::{Element, PyBuffer}, exceptions::{PyBufferError, PyValueError}, prelude::*};
#[rustfmt::skip]
use ricemath_quad::{Error, Float, batch::{self, BatchError}};
/// A buffer; `None` stands for an empty export that `CPython` gives with a null data pointer.
struct Buf<T>(Option<PyBuffer<T>>);
impl<T: Element> Buf<T> {
    fn item_count(&self) -> usize {
        self.0.as_ref().map_or(0, |b| b.item_count())
    }
    fn to_vec(&self, py: Python<'_>) -> PyResult<Vec<T>> {
        self.0
            .as_ref()
            .map_or_else(|| Ok(Vec::new()), |b| b.to_vec(py))
    }
    fn copy_from_slice(&self, py: Python<'_>, v: &[T]) -> PyResult<()> {
        self.0.as_ref().map_or(Ok(()), |b| b.copy_from_slice(py, v))
    }
}
#[rustfmt::skip]
fn buffer<T: Element>(obj: &Bound<'_, PyAny>, write: bool) -> PyResult<Buf<T>> {
    let b = match PyBuffer::get(obj) {
        Ok(b) => b,
        Err(e) => {
            let view = obj.py().import("builtins")?.getattr("memoryview")?.call1((obj,)).map_err(|_| PyBufferError::new_err(e.to_string()))?;
            let empty = view.getattr("nbytes")?.extract::<usize>()? == 0 && view.getattr("ndim")?.extract::<usize>()? == 1;
            let fmt = view.getattr("format")?.extract::<String>()?;
            let ok_fmt = if size_of::<T>() == 8 && core::any::type_name::<T>() == "f64" { fmt == "d" } else if core::any::type_name::<T>() == "f32" { fmt == "f" } else { fmt == "i" };
            if !empty || !ok_fmt || (write && view.getattr("readonly")?.extract::<bool>()?) { return Err(PyBufferError::new_err(e.to_string())); }
            return Ok(Buf(None));
        }
    };
    if !b.is_c_contiguous() || (write && b.readonly()) { return Err(PyBufferError::new_err("buffer must be C-contiguous and outputs writable")); }
    if b.item_count() == 0 { return Ok(Buf(None)); }
    Ok(Buf(Some(b))) }
#[rustfmt::skip]
fn length(argument: &'static str, expected: usize, found: usize) -> PyResult<()> {
    if expected != found { return Err(errors::batch(BatchError::LengthMismatch { argument, expected, found })); } Ok(()) }
#[rustfmt::skip]
fn outputs<T: Element>( value: &Bound<'_, PyAny>, code: &Bound<'_, PyAny>, n: usize, ) -> PyResult<(Buf<T>, Buf<i32>)> {
    let v = buffer(value, true)?; let c = buffer(code, true)?; length("out_value", n, v.item_count())?; length("out_code", n, c.item_count())?; Ok((v, c)) }
#[rustfmt::skip]
fn write<T: Float + Element>( py: Python<'_>, buffers: &(Buf<T>, Buf<i32>), out: Vec<Result<T, Error<T>>>, ) -> PyResult<()> {
    let (values, codes): (Vec<_>, Vec<_>) = out.into_iter().map(|v| match v {
        Ok(v) => (v, 0), Err(e) => (T::from_f64(f64::NAN), match e { Error::InvalidInput { .. } => 3, Error::NonFiniteValue { .. } => 2, _ => 7 }),
    }).unzip(); buffers.0.copy_from_slice(py, &values)?; buffers.1.copy_from_slice(py, &codes) }
#[rustfmt::skip]
macro_rules! precision {
    ($t:ty, $gl:ident, $tr:ident, $si:ident) => {
        #[pyfunction] pub(crate) fn $gl( f: &Bound<'_, PyAny>, a: &Bound<'_, PyAny>, b: &Bound<'_, PyAny>, n: u32, out_value: &Bound<'_, PyAny>, out_code: &Bound<'_, PyAny>, ) -> PyResult<()> {
            let py = f.py(); let a = buffer::<$t>(a, false)?.to_vec(py)?; let b = buffer::<$t>(b, false)?.to_vec(py)?;
            length("b", a.len(), b.len())?; let buffers = outputs::<$t>(out_value, out_code, a.len())?;
            let mut out = vec![Ok(0.0); a.len()]; let mut error = None; let result = batch::gauss_legendre_batch(|first, xs, values| {
                if error.is_some() { values.fill(<$t>::NAN); return; }
                let result = f.call1((first, xs.iter().map(|x| f64::from(*x)).collect::<Vec<_>>())).and_then(|v| v.extract::<Vec<$t>>()).and_then(|v| {
                    if v.len() != values.len() { return Err(PyValueError::new_err("callback result length must equal xs length")); }
                    values.copy_from_slice(&v); Ok(()) });
                if let Err(e) = result { error = Some(e); values.fill(<$t>::NAN); } }, &a, &b, n, &mut out);
            if let Some(e) = error { return Err(e); } result.map_err(errors::batch)?; write(py, &buffers, out)
        }
        sampled!($t, $tr, trapezoid_batch);
        sampled!($t, $si, simpson_batch);
    }; }
#[rustfmt::skip]
macro_rules! sampled {
    ($t:ty, $name:ident, $rule:ident) => {
        #[pyfunction] pub(crate) fn $name( py: Python<'_>, y: &Bound<'_, PyAny>, series: usize, dx: &Bound<'_, PyAny>, out_value: &Bound<'_, PyAny>, out_code: &Bound<'_, PyAny>, ) -> PyResult<()> {
            let y = buffer::<$t>(y, false)?.to_vec(py)?; let dx = buffer::<$t>(dx, false)?.to_vec(py)?;
            let buffers = outputs::<$t>(out_value, out_code, series)?; let out = py.detach(move || {
                let mut out = vec![Ok(0.0); series]; batch::$rule(&y, series, &dx, &mut out).map(|()| out)
            }).map_err(errors::batch)?; write(py, &buffers, out)
        } }; }
#[rustfmt::skip]
precision!(f64, gauss_legendre_batch, trapezoid_batch, simpson_batch);
#[rustfmt::skip]
precision!( f32, gauss_legendre_batch_f32, trapezoid_batch_f32, simpson_batch_f32 );
#[pyfunction]
pub(crate) fn batch_kernel() -> &'static str {
    batch::batch_kernel()
}
