//! Callable rules with deferred Python exceptions.
use crate::{
    errors::convert,
    types::{Integral, Options, RuleEstimate},
};
use pyo3::{exceptions::PyTypeError, prelude::*};
use ricemath_quad::{Error, Float, Pair, Workspace};
#[rustfmt::skip]
fn call<T: Float, R>(f: &Bound<'_, PyAny>, run: impl FnOnce(&mut dyn FnMut(T) -> T) -> Result<R, Error<T>>) -> PyResult<R> { let mut error = None; let real = f.py().import("numbers")?.getattr("Real")?;
    let result = run(&mut |x: T| {
        if error.is_some() { return T::from_f64(f64::NAN); } let value = f.call1((x.to_f64(),)).and_then(|v| { if !v.is_instance(&real)? { return Err(PyTypeError::new_err("callback must return a real number")); }
            v.extract::<f64>() });
        match value { Ok(v) => T::from_f64(v), Err(e) => { error = Some(e); T::from_f64(f64::NAN) } }
    }); if let Some(e) = error { Err(e) } else { result.map_err(convert) } }
#[rustfmt::skip]
fn pair<T: Float>(key: u32) -> Result<Pair, Error<T>> { Pair::ALL.iter().copied().find(|p| p.key() == key).ok_or(Error::InvalidInput { reason: "pair must be 1 to 6" }) }
#[rustfmt::skip]
macro_rules! work { ($t:ty, $limit:expr, $w:ident, $run:expr) => { match $limit {
        50 => { let mut $w = Workspace::<$t, 50>::new(); $run },
        200 => { let mut $w = Workspace::<$t, 200>::new(); $run },
        1000 => { let mut $w = Workspace::<$t, 1000>::new(); $run },
        _ => Err(Error::InvalidInput { reason: "limit must be 50, 200 or 1000" }),
    } };
}
#[rustfmt::skip]
macro_rules! export { ($t:ty, $name:ident, ($($arg:ident: $ty:ty),*), $sig:tt, $options:expr, $ret:ty, |$f:ident, $o:ident| $run:expr) => {
        #[pyfunction(signature = $sig)]
        pub(crate) fn $name(f: &Bound<'_, PyAny>, $($arg: $ty),*) -> PyResult<$ret> {
            let $o = $options.map_or_else(ricemath_quad::Options::<$t>::default, Options::core); call(f, |$f| $run).map(Into::into)
        } }; }
#[rustfmt::skip]
macro_rules! precision { ($t:ty, $default:ident, $gl:ident, $gk:ident, $qag:ident, $qags:ident, $qagi:ident, $ts:ident, $es:ident, $ss:ident, $rb:ident, $as:ident) => {
        #[pyfunction] pub(crate) fn $default() -> Options { let o = ricemath_quad::Options::<$t>::default(); Options { epsabs: o.epsabs.to_f64(), epsrel: o.epsrel.to_f64(), max_evaluations: o.max_evaluations } }
        #[pyfunction] pub(crate) fn $gl(f: &Bound<'_, PyAny>, a: $t, b: $t, n: u32) -> PyResult<f64> {
            call(f, |f| ricemath_quad::gauss_legendre(f, a, b, n)).map(f64::from) }
        #[pyfunction] pub(crate) fn $gk(f: &Bound<'_, PyAny>, a: $t, b: $t, pair: u32) -> PyResult<RuleEstimate> {
            call(f, |f| ricemath_quad::gauss_kronrod(f, a, b, self::pair(pair)?)).map(|r| RuleEstimate {
                result: r.result.to_f64(), abserr: r.abserr.to_f64(), resabs: r.resabs.to_f64(), resasc: r.resasc.to_f64(), evaluations: r.evaluations }) }
        export!($t, $qag, (a: $t, b: $t, pair: u32, limit: u32, options: Option<&Options>), (f, a, b, pair=2, limit=200, options=None), options, Integral, |f, o| {
            let p = self::pair(pair)?; work!($t, limit, w, ricemath_quad::qag(f, a, b, p, &o, &mut w))
        });
        export!($t, $qags, (a: $t, b: $t, limit: u32, options: Option<&Options>), (f, a, b, limit=200, options=None), options, Integral, |f, o| work!($t, limit, w, ricemath_quad::qags(f, a, b, &o, &mut w)));
        export!($t, $qagi, (a: $t, b: $t, limit: u32, options: Option<&Options>), (f, a, b, limit=200, options=None), options, Integral, |f, o| work!($t, limit, w, ricemath_quad::qagi(f, a, b, &o, &mut w)));
        export!($t, $ts, (a: $t, b: $t, options: Option<&Options>), (f, a, b, options=None), options, Integral, |f, o| ricemath_quad::tanh_sinh(f, a, b, &o));
        export!($t, $es, (a: $t, b: $t, options: Option<&Options>), (f, a, b, options=None), options, Integral, |f, o| ricemath_quad::exp_sinh(f, a, b, &o));
        export!($t, $ss, (options: Option<&Options>), (f, options=None), options, Integral, |f, o| ricemath_quad::sinh_sinh(f, &o));
        export!($t, $rb, (a: $t, b: $t, options: Option<&Options>), (f, a, b, options=None), options, Integral, |f, o| ricemath_quad::romberg(f, a, b, &o));
        export!($t, $as, (a: $t, b: $t, options: Option<&Options>), (f, a, b, options=None), options, Integral, |f, o| ricemath_quad::adaptive_simpson(f, a, b, &o));
    }; }
#[rustfmt::skip]
precision!(f64, default_options, gauss_legendre, gauss_kronrod, qag, qags, qagi, tanh_sinh, exp_sinh, sinh_sinh, romberg, adaptive_simpson);
#[rustfmt::skip]
precision!(f32, default_options_f32, gauss_legendre_f32, gauss_kronrod_f32, qag_f32, qags_f32, qagi_f32, tanh_sinh_f32, exp_sinh_f32, sinh_sinh_f32, romberg_f32, adaptive_simpson_f32);
#[rustfmt::skip]
macro_rules! principal_value { ($t:ty, $cpv:ident, $cpvi:ident) => {
        export!($t, $cpv, (a: $t, b: $t, c: $t, limit: u32, options: Option<&Options>), (f, a, b, c, limit=200, options=None), options, Integral, |f, o| work!($t, limit, w, ricemath_quad::principal_value::cauchy_pv(f, a, b, c, &o, &mut w)));
        export!($t, $cpvi, (c: $t, limit: u32, options: Option<&Options>), (f, c, limit=200, options=None), options, Integral, |f, o| work!($t, limit, w, ricemath_quad::principal_value::cauchy_pv_infinite(f, c, &o, &mut w)));
    }; }
principal_value!(f64, cauchy_pv, cauchy_pv_infinite);
principal_value!(f32, cauchy_pv_f32, cauchy_pv_infinite_f32);
