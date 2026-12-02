//! Callable rules with deferred Python exceptions.
use crate::{
    errors::convert,
    types::{Integral, Options, RuleEstimate},
};
use pyo3::{exceptions::PyTypeError, prelude::*};
use ricemath_quad::{Error, Float, Pair, Workspace};
fn call<T: Float, R>(
    f: &Bound<'_, PyAny>,
    run: impl FnOnce(&mut dyn FnMut(T) -> T) -> Result<R, Error<T>>,
) -> PyResult<R> {
    let mut error = None;
    let real = f.py().import("numbers")?.getattr("Real")?;
    let result = run(&mut |x: T| {
        if error.is_some() {
            return T::from_f64(f64::NAN);
        }
        let value = f.call1((x.to_f64(),)).and_then(|v| {
            if !v.is_instance(&real)? {
                return Err(PyTypeError::new_err("callback must return a real number"));
            }
            v.extract::<f64>()
        });
        match value {
            Ok(v) => T::from_f64(v),
            Err(e) => {
                error = Some(e);
                T::from_f64(f64::NAN)
            }
        }
    });
    if let Some(e) = error {
        Err(e)
    } else {
        result.map_err(convert)
    }
}
fn pair<T: Float>(key: u32) -> Result<Pair, Error<T>> {
    Pair::ALL
        .iter()
        .copied()
        .find(|p| p.key() == key)
        .ok_or(Error::InvalidInput {
            reason: "pair must be 1 to 6",
        })
}
macro_rules! work {
    ($t:ty, $limit:expr, $w:ident, $run:expr) => {
        match $limit {
            50 => {
                let mut $w = Workspace::<$t, 50>::new();
                $run
            }
            200 => {
                let mut $w = Workspace::<$t, 200>::new();
                $run
            }
            1000 => {
                let mut $w = Workspace::<$t, 1000>::new();
                $run
            }
            _ => Err(Error::InvalidInput {
                reason: "limit must be 50, 200 or 1000",
            }),
        }
    };
}
macro_rules! precision {
    ($t:ty, $default:ident, $gl:ident, $gk:ident, $qag:ident, $qags:ident, $qagi:ident, $ts:ident, $es:ident, $ss:ident, $rb:ident, $as:ident) => {
        #[pyfunction]
        pub(crate) fn $default() -> Options {
            let o = ricemath_quad::Options::<$t>::default();
            Options {
                epsabs: o.epsabs.to_f64(),
                epsrel: o.epsrel.to_f64(),
                max_evaluations: o.max_evaluations,
            }
        }
        #[pyfunction]
        pub(crate) fn $gl(f: &Bound<'_, PyAny>, a: $t, b: $t, n: u32) -> PyResult<f64> {
            call(f, |f| ricemath_quad::gauss_legendre(f, a, b, n)).map(f64::from)
        }
        #[pyfunction]
        pub(crate) fn $gk(f: &Bound<'_, PyAny>, a: $t, b: $t, pair: u32) -> PyResult<RuleEstimate> {
            call(f, |f| {
                ricemath_quad::gauss_kronrod(f, a, b, self::pair(pair)?)
            })
            .map(|r| RuleEstimate {
                result: r.result.to_f64(),
                abserr: r.abserr.to_f64(),
                resabs: r.resabs.to_f64(),
                resasc: r.resasc.to_f64(),
                evaluations: r.evaluations,
            })
        }
        #[pyfunction(signature = (f, a, b, pair=2, limit=200, options=None))]
        pub(crate) fn $qag(
            f: &Bound<'_, PyAny>,
            a: $t,
            b: $t,
            pair: u32,
            limit: u32,
            options: Option<&Options>,
        ) -> PyResult<Integral> {
            let o = options.map_or_else(ricemath_quad::Options::default, Options::core);
            call(f, |f| {
                let p = self::pair(pair)?;
                work!($t, limit, w, ricemath_quad::qag(f, a, b, p, &o, &mut w))
            })
            .map(Integral::from)
        }
        adaptive!($t, $qags, qags, workspace);
        adaptive!($t, $qagi, qagi, workspace);
        adaptive!($t, $ts, tanh_sinh);
        adaptive!($t, $es, exp_sinh);
        adaptive!($t, $rb, romberg);
        adaptive!($t, $as, adaptive_simpson);
        #[pyfunction(signature = (f, options=None))]
        pub(crate) fn $ss(f: &Bound<'_, PyAny>, options: Option<&Options>) -> PyResult<Integral> {
            let o = options.map_or_else(ricemath_quad::Options::default, Options::core);
            call(f, |f: &mut dyn FnMut($t) -> $t| {
                ricemath_quad::sinh_sinh(f, &o)
            })
            .map(Integral::from)
        }
    };
}
macro_rules! adaptive {
    ($t:ty, $name:ident, $rule:ident, workspace) => {
        #[pyfunction(signature = (f, a, b, limit=200, options=None))]
        pub(crate) fn $name(
            f: &Bound<'_, PyAny>,
            a: $t,
            b: $t,
            limit: u32,
            options: Option<&Options>,
        ) -> PyResult<Integral> {
            let o = options.map_or_else(ricemath_quad::Options::default, Options::core);
            call(f, |f| {
                work!($t, limit, w, ricemath_quad::$rule(f, a, b, &o, &mut w))
            })
            .map(Integral::from)
        }
    };
    ($t:ty, $name:ident, $rule:ident) => {
        #[pyfunction(signature = (f, a, b, options=None))]
        pub(crate) fn $name(
            f: &Bound<'_, PyAny>,
            a: $t,
            b: $t,
            options: Option<&Options>,
        ) -> PyResult<Integral> {
            let o = options.map_or_else(ricemath_quad::Options::default, Options::core);
            call(f, |f| ricemath_quad::$rule(f, a, b, &o)).map(Integral::from)
        }
    };
}
precision!(
    f64,
    default_options,
    gauss_legendre,
    gauss_kronrod,
    qag,
    qags,
    qagi,
    tanh_sinh,
    exp_sinh,
    sinh_sinh,
    romberg,
    adaptive_simpson
);
precision!(
    f32,
    default_options_f32,
    gauss_legendre_f32,
    gauss_kronrod_f32,
    qag_f32,
    qags_f32,
    qagi_f32,
    tanh_sinh_f32,
    exp_sinh_f32,
    sinh_sinh_f32,
    romberg_f32,
    adaptive_simpson_f32
);
