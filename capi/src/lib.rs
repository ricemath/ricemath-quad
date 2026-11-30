//! C ABI for fixed quadrature rules. Outputs change only on success.
use core::ffi::{c_char, c_void};
use ricemath_quad::{Error, Float, Options, Pair, Status};

macro_rules! record {
    ($(#[$doc:meta])* $name:ident { $($(#[$field_doc:meta])* $field:ident: $ty:ty),* $(,)? }) => {
        $(#[$doc])* #[repr(C)] #[derive(Clone, Copy, Debug, PartialEq, Default)]
        pub struct $name<T> { $($(#[$field_doc])* pub $field: $ty),* }
    };
}
record! {
    /// Adaptive tolerances and evaluation budget.
    RmQuadOptions {
        #[doc = "Absolute tolerance."] epsabs: T,
        #[doc = "Relative tolerance."] epsrel: T,
        #[doc = "Evaluation budget."] max_evaluations: u32,
    }
}
record! {
    /// Adaptive integral and termination status.
    RmQuadIntegral {
        #[doc = "Integral approximation."] value: T,
        #[doc = "Absolute error estimate."] abserr: T,
        #[doc = "Callback count."] evaluations: u32,
        #[doc = "Subinterval or level count."] steps: u32,
        #[doc = "An RM_QUAD_STATUS code."] status: i32,
    }
}
record! {
    /// One Gauss-Kronrod estimate.
    RmQuadRule {
        #[doc = "Integral approximation."] result: T,
        #[doc = "Absolute error estimate."] abserr: T,
        #[doc = "Integral of the absolute integrand."] resabs: T,
        #[doc = "Integral of the absolute deviation from the mean."] resasc: T,
        #[doc = "Callback count."] evaluations: u32,
    }
}
record! {
    /// Extrapolated value and error estimate.
    RmQuadExtrapolation {
        #[doc = "Extrapolated value."] value: T,
        #[doc = "Absolute error estimate."] abserr: T,
    }
}
/// Detail written once on every return when supplied, including success and null inputs.
/// Status is the return code; x and value are NaN and reason is zeroed by default.
/// Code 2 records the offending x and value. Code 3 records at most 95 reason bytes,
/// followed by a NUL byte. Other codes retain the defaults.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmQuadError<T> {
    /// Function return code.
    pub status: i32,
    /// Offending callback argument, or NaN.
    pub x: T,
    /// Offending callback result, or NaN.
    pub value: T,
    /// NUL-terminated reason, zero padded to 96 bytes.
    pub reason: [c_char; 96],
}
/// Nullable C callback with caller-owned context; it must not unwind.
pub type RmQuadFn<T> = Option<unsafe extern "C" fn(x: T, ctx: *mut c_void) -> T>;
macro_rules! constants {
    ($t:ty; $($name:ident = $value:expr),* $(,)?) => { $(
        #[doc = concat!(stringify!($name), " ABI code.")]
        pub const $name: $t = $value;
    )* };
}
constants!(i32; RM_QUAD_OK=0, RM_QUAD_NON_FINITE_VALUE=2, RM_QUAD_INVALID_INPUT=3,
    RM_QUAD_NULL_POINTER=5, RM_QUAD_PANIC=6, RM_QUAD_UNKNOWN_ERROR=7,
    RM_QUAD_STATUS_CONVERGED=0, RM_QUAD_STATUS_SUBDIVISION_LIMIT=1,
    RM_QUAD_STATUS_ROUNDOFF=2, RM_QUAD_STATUS_BAD_INTEGRAND=3,
    RM_QUAD_STATUS_NO_CONVERGENCE=4, RM_QUAD_STATUS_DIVERGENT=5,
    RM_QUAD_STATUS_EVALUATION_LIMIT=6, RM_QUAD_STATUS_UNKNOWN=7);
constants!(u32; RM_QUAD_PAIR_GK15=1, RM_QUAD_PAIR_GK21=2, RM_QUAD_PAIR_GK31=3,
    RM_QUAD_PAIR_GK41=4, RM_QUAD_PAIR_GK51=5, RM_QUAD_PAIR_GK61=6);
impl<T> From<ricemath_quad::Integral<T>> for RmQuadIntegral<T> {
    fn from(v: ricemath_quad::Integral<T>) -> Self {
        let status = match v.status {
            Status::Converged => RM_QUAD_STATUS_CONVERGED,
            Status::SubdivisionLimit => RM_QUAD_STATUS_SUBDIVISION_LIMIT,
            Status::Roundoff => RM_QUAD_STATUS_ROUNDOFF,
            Status::BadIntegrand => RM_QUAD_STATUS_BAD_INTEGRAND,
            Status::NoConvergence => RM_QUAD_STATUS_NO_CONVERGENCE,
            Status::Divergent => RM_QUAD_STATUS_DIVERGENT,
            Status::EvaluationLimit => RM_QUAD_STATUS_EVALUATION_LIMIT,
            _ => RM_QUAD_STATUS_UNKNOWN,
        };
        Self {
            value: v.value,
            abserr: v.abserr,
            evaluations: v.evaluations,
            steps: v.steps,
            status,
        }
    }
}
fn reason_bytes(text: &str) -> [c_char; 96] {
    let mut bytes = [0; 96];
    for (out, &byte) in bytes[..95].iter_mut().zip(text.as_bytes()) {
        *out = byte as c_char;
    }
    bytes
}
fn pair_of(key: u32) -> Option<Pair> {
    Pair::ALL.into_iter().find(|p| p.key() == key)
}
// SAFETY contract: non-null outputs must be valid, aligned, writable and disjoint.
unsafe fn guarded<T: Float, R>(
    valid: bool,
    out: *mut R,
    detail: *mut RmQuadError<T>,
    call: impl FnOnce() -> Result<R, Error<T>>,
) -> i32 {
    let mut d = RmQuadError {
        status: RM_QUAD_OK,
        x: T::from_f64(f64::NAN),
        value: T::from_f64(f64::NAN),
        reason: [0; 96],
    };
    if !valid || out.is_null() {
        d.status = RM_QUAD_NULL_POINTER;
    } else {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(call)) {
            Ok(Ok(value)) => {
                // SAFETY: caller guarantees writable output; null was checked.
                unsafe {
                    out.write(value);
                }
            }
            Ok(Err(Error::NonFiniteValue { x, value })) => {
                d.status = RM_QUAD_NON_FINITE_VALUE;
                d.x = x;
                d.value = value;
            }
            Ok(Err(Error::InvalidInput { reason })) => {
                d.status = RM_QUAD_INVALID_INPUT;
                d.reason = reason_bytes(reason);
            }
            Ok(Err(_)) => d.status = RM_QUAD_UNKNOWN_ERROR,
            Err(_) => d.status = RM_QUAD_PANIC,
        }
    }
    if !detail.is_null() {
        // SAFETY: caller guarantees writable detail when non-null.
        unsafe {
            detail.write(d);
        }
    }
    d.status
}
macro_rules! exports {
    ($t:ty, $defaults:ident, $gl:ident, $gk:ident) => {
        /// Writes the core default options. Null output returns 5.
        /// # Safety
        /// A non-null output must be aligned, writable and exclusively accessible.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $defaults(out: *mut RmQuadOptions<$t>) -> i32 {
            // SAFETY: output contract is forwarded to the shared guard.
            unsafe {
                guarded::<$t, _>(true, out, core::ptr::null_mut(), || {
                    let o = Options::<$t>::default();
                    Ok(RmQuadOptions {
                        epsabs: o.epsabs,
                        epsrel: o.epsrel,
                        max_evaluations: o.max_evaluations,
                    })
                })
            }
        }
        /// Applies a Gauss-Legendre rule; writes output only on code 0, detail on every return.
        /// Null callback or output returns 5 without invoking the callback; context and detail may be null.
        /// # Safety
        /// Non-null outputs must be aligned, writable, exclusive and disjoint. The callback
        /// must accept this context and every sample, and must not unwind or invalidate outputs.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $gl(
            f: RmQuadFn<$t>,
            ctx: *mut c_void,
            a: $t,
            b: $t,
            n: u32,
            out: *mut $t,
            detail: *mut RmQuadError<$t>,
        ) -> i32 {
            // SAFETY: caller guarantees output and callback contracts; guard checks nulls.
            unsafe {
                guarded(f.is_some(), out, detail, || {
                    ricemath_quad::gauss_legendre(|x| f.unwrap()(x, ctx), a, b, n)
                })
            }
        }
        /// Applies a Gauss-Kronrod pair; writes output only on code 0, detail on every return.
        /// Null callback or output returns 5 without invoking the callback; context and detail may be null.
        /// # Safety
        /// Non-null outputs must be aligned, writable, exclusive and disjoint. The callback
        /// must accept this context and every sample, and must not unwind or invalidate outputs.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $gk(
            f: RmQuadFn<$t>,
            ctx: *mut c_void,
            a: $t,
            b: $t,
            pair: u32,
            out: *mut RmQuadRule<$t>,
            detail: *mut RmQuadError<$t>,
        ) -> i32 {
            // SAFETY: caller guarantees output and callback contracts; guard checks nulls.
            unsafe {
                guarded(f.is_some(), out, detail, || {
                    let pair = pair_of(pair).ok_or(Error::InvalidInput {
                        reason: "pair must be 1 to 6",
                    })?;
                    let r = ricemath_quad::gauss_kronrod(|x| f.unwrap()(x, ctx), a, b, pair)?;
                    Ok(RmQuadRule {
                        result: r.result,
                        abserr: r.abserr,
                        resabs: r.resabs,
                        resasc: r.resasc,
                        evaluations: r.evaluations,
                    })
                })
            }
        }
    };
}
exports!(
    f64,
    rm_quad_options_default,
    rm_quad_gauss_legendre,
    rm_quad_gauss_kronrod
);
exports!(
    f32,
    rm_quad_options_default_f32,
    rm_quad_gauss_legendre_f32,
    rm_quad_gauss_kronrod_f32
);
/// Returns a static NUL-terminated return-code name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_code_name(code: i32) -> *const c_char {
    match code {
        RM_QUAD_OK => c"ok",
        RM_QUAD_NON_FINITE_VALUE => c"non_finite_value",
        RM_QUAD_INVALID_INPUT => c"invalid_input",
        RM_QUAD_NULL_POINTER => c"null_pointer",
        RM_QUAD_PANIC => c"panic",
        RM_QUAD_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Returns a static NUL-terminated integral-status name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_status_name(status: i32) -> *const c_char {
    match status {
        0 => c"converged",
        1 => c"subdivision_limit",
        2 => c"roundoff",
        3 => c"bad_integrand",
        4 => c"no_convergence",
        5 => c"divergent",
        6 => c"evaluation_limit",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Returns the core version as static NUL-terminated text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_version() -> *const c_char {
    static VERSION: [u8; ricemath_quad::VERSION.len() + 1] = {
        let mut bytes = [0; ricemath_quad::VERSION.len() + 1];
        let mut i = 0;
        while i < ricemath_quad::VERSION.len() {
            bytes[i] = ricemath_quad::VERSION.as_bytes()[i];
            i += 1;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr::null_mut,
    };
    use ricemath_quad::{gauss_kronrod as gk_core, gauss_legendre as gl_core};
    macro_rules! precision_tests {
        ($name:ident, $t:ty, $gl:ident, $gk:ident, $default:ident, $layout:expr) => {
            #[test]
            fn $name() {
                use super::{$default as defaults, $gk as gk, $gl as gl};
                unsafe extern "C" fn lorentz(x: $t, ctx: *mut c_void) -> $t {
                    // SAFETY: tests supply an exclusive live counter.
                    unsafe {
                        *ctx.cast::<u32>() += 1;
                    }
                    1.0 / (1.0 + x * x)
                }
                unsafe extern "C" fn nan(_: $t, _: *mut c_void) -> $t {
                    <$t>::NAN
                }
                let f: RmQuadFn<$t> = Some(lorentz);
                let mut count = 0_u32;
                let ctx = core::ptr::from_mut(&mut count).cast();
                let mut v = -9.0;
                let mut r = RmQuadRule::<$t>::default();
                let mut d = RmQuadError {
                    status: -1,
                    x: 0.0,
                    value: 0.0,
                    reason: [1; 96],
                };
                let mut o = RmQuadOptions::<$t>::default();
                let integrand = |x: $t| 1.0 / (1.0 + x * x);
                // SAFETY: live exclusive outputs, matching context; callbacks never unwind.
                unsafe {
                    assert_eq!(defaults(&mut o), 0);
                    assert_eq!(defaults(null_mut()), 5);
                    let e = Options::<$t>::default();
                    assert_eq!(
                        (o.epsabs, o.epsrel, o.max_evaluations),
                        (e.epsabs, e.epsrel, e.max_evaluations)
                    );
                    assert_eq!(gl(f, ctx, 0.0, 1.0, 10, &mut v, &mut d), 0);
                    let e = gl_core(integrand, 0.0, 1.0, 10).unwrap();
                    assert_eq!(v.to_bits(), e.to_bits());
                    assert_eq!(count, 10);
                    assert_eq!(d.status, 0);
                    assert!(d.x.is_nan() && d.value.is_nan());
                    assert_eq!(d.reason, [0; 96]);
                    for p in Pair::ALL {
                        count = 0;
                        assert_eq!(gk(f, ctx, 0.0, 1.0, p.key(), &mut r, &mut d), 0);
                        let e = gk_core(integrand, 0.0, 1.0, p).unwrap();
                        assert_eq!(r.result.to_bits(), e.result.to_bits());
                        assert_eq!(r.abserr.to_bits(), e.abserr.to_bits());
                        assert_eq!(r.resabs.to_bits(), e.resabs.to_bits());
                        assert_eq!(r.resasc.to_bits(), e.resasc.to_bits());
                        assert_eq!((r.evaluations, count), (e.evaluations, e.evaluations));
                    }
                    count = 0;
                    let saved = (v, r);
                    for cb in [None, f] {
                        assert_eq!(gl(cb, ctx, 0.0, 1.0, 10, null_mut(), &mut d), 5);
                        assert_eq!(d.status, 5);
                        assert_eq!(gk(cb, ctx, 0.0, 1.0, 1, null_mut(), &mut d), 5);
                        assert_eq!(d.status, 5);
                    }
                    assert_eq!(gl(None, ctx, 0.0, 1.0, 10, &mut v, &mut d), 5);
                    assert_eq!(gk(None, ctx, 0.0, 1.0, 1, &mut r, &mut d), 5);
                    assert_eq!(gl(f, ctx, 0.0, 1.0, 21, &mut v, &mut d), 3);
                    let err = gl_core(integrand, 0.0, 1.0, 21).unwrap_err();
                    assert_reason(d, err);
                    for p in [0, 7] {
                        assert_eq!(gk(f, ctx, 0.0, 1.0, p, &mut r, &mut d), 3);
                        assert_eq!(d.status, 3);
                        assert_eq!(d.reason, reason_bytes("pair must be 1 to 6"));
                    }
                    assert_eq!(gk(f, ctx, <$t>::NAN, 1.0, 1, &mut r, &mut d), 3);
                    let err = gk_core(integrand, <$t>::NAN, 1.0, Pair::Gk15).unwrap_err();
                    assert_reason(d, err);
                    assert_eq!((v, r), saved);
                    assert_eq!(count, 0);
                    assert_eq!(gl(Some(nan), null_mut(), 0.0, 1.0, 10, &mut v, &mut d), 2);
                    let err = gl_core(|_: $t| <$t>::NAN, 0.0, 1.0, 10).unwrap_err();
                    let Error::NonFiniteValue { x, .. } = err else {
                        panic!()
                    };
                    assert_eq!(d.x.to_bits(), x.to_bits());
                    assert_eq!(d.status, 2);
                    assert!(d.value.is_nan());
                    assert_eq!(
                        gl(Some(nan), null_mut(), 0.0, 1.0, 10, &mut v, null_mut()),
                        2
                    );
                    assert_eq!(v, saved.0);
                    assert_eq!(gl(f, ctx, 0.0, 1.0, 10, &mut v, null_mut()), 0);
                    assert_eq!(v.to_bits(), e.to_bits());
                    assert_eq!(gk(f, ctx, 0.0, 1.0, 1, &mut r, null_mut()), 0);
                }
                assert_eq!(
                    [
                        size_of::<RmQuadOptions<$t>>(),
                        offset_of!(RmQuadOptions<$t>, max_evaluations),
                        size_of::<RmQuadIntegral<$t>>(),
                        offset_of!(RmQuadIntegral<$t>, evaluations),
                        offset_of!(RmQuadIntegral<$t>, steps),
                        offset_of!(RmQuadIntegral<$t>, status),
                        size_of::<RmQuadRule<$t>>(),
                        offset_of!(RmQuadRule<$t>, evaluations),
                        size_of::<RmQuadExtrapolation<$t>>(),
                        size_of::<RmQuadError<$t>>(),
                        offset_of!(RmQuadError<$t>, x),
                        offset_of!(RmQuadError<$t>, value),
                        offset_of!(RmQuadError<$t>, reason),
                    ],
                    $layout
                );
            }
        };
    }
    fn assert_reason<T: Float>(d: RmQuadError<T>, err: Error<T>) {
        let Error::InvalidInput { reason } = err else {
            panic!()
        };
        assert_eq!(d.status, 3);
        assert_eq!(d.reason, reason_bytes(reason));
    }
    precision_tests!(
        f64_contract,
        f64,
        rm_quad_gauss_legendre,
        rm_quad_gauss_kronrod,
        rm_quad_options_default,
        [24, 16, 32, 16, 20, 24, 40, 32, 16, 120, 8, 16, 24]
    );
    precision_tests!(
        f32_contract,
        f32,
        rm_quad_gauss_legendre_f32,
        rm_quad_gauss_kronrod_f32,
        rm_quad_options_default_f32,
        [12, 8, 20, 8, 12, 16, 20, 16, 8, 108, 4, 8, 12]
    );
    #[test]
    fn names_version_and_reason() {
        let codes = [
            (0, "ok"),
            (2, "non_finite_value"),
            (3, "invalid_input"),
            (5, "null_pointer"),
            (6, "panic"),
            (7, "unknown_error"),
            (1, "unknown"),
            (4, "unknown"),
            (99, "unknown"),
        ];
        let statuses = [
            (0, "converged"),
            (1, "subdivision_limit"),
            (2, "roundoff"),
            (3, "bad_integrand"),
            (4, "no_convergence"),
            (5, "divergent"),
            (6, "evaluation_limit"),
            (7, "unknown"),
            (-1, "unknown"),
        ];
        for (entries, name_fn) in [
            (
                &codes,
                rm_quad_code_name as extern "C" fn(i32) -> *const c_char,
            ),
            (&statuses, rm_quad_status_name),
        ] {
            for &(code, text) in entries {
                // SAFETY: exports return static NUL-terminated text.
                assert_eq!(
                    unsafe { CStr::from_ptr(name_fn(code)) }.to_str().unwrap(),
                    text
                );
            }
        }
        // SAFETY: version is static and NUL-terminated.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_quad_version()) }
                .to_str()
                .unwrap(),
            ricemath_quad::VERSION
        );
        assert_eq!(reason_bytes(&"a".repeat(200)), {
            let mut b = [b'a' as c_char; 96];
            b[95] = 0;
            b
        });
        for (i, p) in Pair::ALL.into_iter().enumerate() {
            assert_eq!(pair_of(i as u32 + 1), Some(p));
        }
    }
}
