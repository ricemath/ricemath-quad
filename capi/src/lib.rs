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
        /// Absolute tolerance.
        epsabs: T,
        /// Relative tolerance.
        epsrel: T,
        /// Evaluation budget.
        max_evaluations: u32,
    }
}
record! {
    /// Adaptive integral and termination status.
    RmQuadIntegral {
        /// Integral approximation.
        value: T,
        /// Absolute error estimate.
        abserr: T,
        /// Callback count.
        evaluations: u32,
        /// Subinterval or level count.
        steps: u32,
        /// An RM_QUAD_STATUS code.
        status: i32,
    }
}
record! {
    /// One Gauss-Kronrod estimate.
    RmQuadRule {
        /// Integral approximation.
        result: T,
        /// Absolute error estimate.
        abserr: T,
        /// Integral of the absolute integrand.
        resabs: T,
        /// Integral of the absolute deviation from the mean.
        resasc: T,
        /// Callback count.
        evaluations: u32,
    }
}
record! {
    /// Extrapolated value and error estimate.
    RmQuadExtrapolation {
        /// Extrapolated value.
        value: T,
        /// Absolute error estimate.
        abserr: T,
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
        ptr,
    };
    macro_rules! precision_tests {
        ($name:ident, $t:ty, $gl:ident, $gk:ident, $defaults:ident, $os:expr, $om:expr, $is:expr, $ie:expr, $it:expr, $ist:expr, $rs:expr, $re:expr, $es:expr, $ex:expr, $ev:expr, $er:expr) => {
            #[test]
            fn $name() {
                unsafe extern "C" fn lorentz(x: $t, ctx: *mut c_void) -> $t {
                    // SAFETY: tests pass an exclusive live u32 counter.
                    unsafe {
                        *ctx.cast::<u32>() += 1;
                    }
                    1.0 / (1.0 + x * x)
                }
                unsafe extern "C" fn nan(_: $t, _: *mut c_void) -> $t {
                    <$t>::NAN
                }
                let mut calls = 0_u32;
                let ctx = ptr::from_mut(&mut calls).cast();
                let mut out: $t = -9.0;
                let mut rule = RmQuadRule::<$t>::default();
                let mut detail = RmQuadError {
                    status: -1,
                    x: 0.0,
                    value: 0.0,
                    reason: [1; 96],
                };
                let mut options = RmQuadOptions::<$t>::default();
                // SAFETY: all outputs are exclusive live objects; callbacks and context match.
                unsafe {
                    assert_eq!($defaults(&mut options), 0);
                    assert_eq!($defaults(ptr::null_mut()), 5);
                    let expected = Options::<$t>::default();
                    assert_eq!(options.epsabs.to_bits(), expected.epsabs.to_bits());
                    assert_eq!(options.epsrel.to_bits(), expected.epsrel.to_bits());
                    assert_eq!(options.max_evaluations, expected.max_evaluations);
                    assert_eq!(
                        $gl(Some(lorentz), ctx, 0.0, 1.0, 10, &mut out, &mut detail),
                        0
                    );
                    let expected =
                        ricemath_quad::gauss_legendre(|x: $t| 1.0 / (1.0 + x * x), 0.0, 1.0, 10)
                            .unwrap();
                    assert_eq!(out.to_bits(), expected.to_bits());
                    assert_eq!(calls, 10);
                    assert_eq!(detail.status, 0);
                    assert!(detail.x.is_nan() && detail.value.is_nan());
                    assert_eq!(detail.reason, [0; 96]);
                    for pair in Pair::ALL {
                        calls = 0;
                        assert_eq!(
                            $gk(
                                Some(lorentz),
                                ctx,
                                0.0,
                                1.0,
                                pair.key(),
                                &mut rule,
                                &mut detail
                            ),
                            0
                        );
                        let e = ricemath_quad::gauss_kronrod(
                            |x: $t| 1.0 / (1.0 + x * x),
                            0.0,
                            1.0,
                            pair,
                        )
                        .unwrap();
                        assert_eq!(
                            [
                                rule.result.to_bits(),
                                rule.abserr.to_bits(),
                                rule.resabs.to_bits(),
                                rule.resasc.to_bits()
                            ],
                            [
                                e.result.to_bits(),
                                e.abserr.to_bits(),
                                e.resabs.to_bits(),
                                e.resasc.to_bits()
                            ]
                        );
                        assert_eq!(rule.evaluations, e.evaluations);
                        assert_eq!(calls, e.evaluations);
                    }
                    calls = 0;
                    for f in [
                        None,
                        Some(lorentz as unsafe extern "C" fn($t, *mut c_void) -> $t),
                    ] {
                        assert_eq!($gl(f, ctx, 0.0, 1.0, 10, ptr::null_mut(), &mut detail), 5);
                        assert_eq!(detail.status, 5);
                        assert_eq!($gk(f, ctx, 0.0, 1.0, 1, ptr::null_mut(), &mut detail), 5);
                        assert_eq!(detail.status, 5);
                    }
                    let saved = out;
                    assert_eq!($gl(None, ctx, 0.0, 1.0, 10, &mut out, &mut detail), 5);
                    assert_eq!(out, saved);
                    assert_eq!($gk(None, ctx, 0.0, 1.0, 1, &mut rule, &mut detail), 5);
                    assert_eq!(
                        $gl(Some(lorentz), ctx, 0.0, 1.0, 21, &mut out, &mut detail),
                        3
                    );
                    let Error::InvalidInput { reason } =
                        ricemath_quad::gauss_legendre(|x: $t| x, 0.0, 1.0, 21).unwrap_err()
                    else {
                        panic!()
                    };
                    assert_eq!(detail.reason, reason_bytes(reason));
                    assert_eq!(out, saved);
                    let saved_rule = rule;
                    for pair in [0, 7] {
                        assert_eq!(
                            $gk(Some(lorentz), ctx, 0.0, 1.0, pair, &mut rule, &mut detail),
                            3
                        );
                        assert_eq!(detail.status, 3);
                        assert_eq!(detail.reason, reason_bytes("pair must be 1 to 6"));
                        assert_eq!(rule, saved_rule);
                    }
                    assert_eq!(
                        $gk(
                            Some(lorentz),
                            ctx,
                            <$t>::NAN,
                            1.0,
                            1,
                            &mut rule,
                            &mut detail
                        ),
                        3
                    );
                    let Error::InvalidInput { reason } =
                        ricemath_quad::gauss_kronrod(|x: $t| x, <$t>::NAN, 1.0, Pair::Gk15)
                            .unwrap_err()
                    else {
                        panic!()
                    };
                    assert_eq!(detail.reason, reason_bytes(reason));
                    assert_eq!(rule, saved_rule);
                    assert_eq!(calls, 0);
                    assert_eq!(
                        $gl(
                            Some(nan),
                            ptr::null_mut(),
                            0.0,
                            1.0,
                            10,
                            &mut out,
                            &mut detail
                        ),
                        2
                    );
                    let Error::NonFiniteValue { x, .. } =
                        ricemath_quad::gauss_legendre(|_: $t| <$t>::NAN, 0.0, 1.0, 10).unwrap_err()
                    else {
                        panic!()
                    };
                    assert_eq!(detail.x.to_bits(), x.to_bits());
                    assert!(detail.value.is_nan());
                    assert_eq!(out, saved);
                    assert_eq!(
                        $gl(
                            Some(nan),
                            ptr::null_mut(),
                            0.0,
                            1.0,
                            10,
                            &mut out,
                            ptr::null_mut()
                        ),
                        2
                    );
                    assert_eq!(out, saved);
                    assert_eq!(
                        $gl(Some(lorentz), ctx, 0.0, 1.0, 10, &mut out, ptr::null_mut()),
                        0
                    );
                    assert_eq!(out.to_bits(), expected.to_bits());
                    assert_eq!(
                        $gk(Some(lorentz), ctx, 0.0, 1.0, 1, &mut rule, ptr::null_mut()),
                        0
                    );
                }
                assert_eq!(
                    (
                        size_of::<RmQuadOptions<$t>>(),
                        offset_of!(RmQuadOptions<$t>, max_evaluations)
                    ),
                    ($os, $om)
                );
                assert_eq!(
                    (
                        size_of::<RmQuadIntegral<$t>>(),
                        offset_of!(RmQuadIntegral<$t>, evaluations),
                        offset_of!(RmQuadIntegral<$t>, steps),
                        offset_of!(RmQuadIntegral<$t>, status)
                    ),
                    ($is, $ie, $it, $ist)
                );
                assert_eq!(
                    (
                        size_of::<RmQuadRule<$t>>(),
                        offset_of!(RmQuadRule<$t>, evaluations)
                    ),
                    ($rs, $re)
                );
                assert_eq!(size_of::<RmQuadExtrapolation<$t>>(), 2 * size_of::<$t>());
                assert_eq!(
                    (
                        size_of::<RmQuadError<$t>>(),
                        offset_of!(RmQuadError<$t>, x),
                        offset_of!(RmQuadError<$t>, value),
                        offset_of!(RmQuadError<$t>, reason)
                    ),
                    ($es, $ex, $ev, $er)
                );
            }
        };
    }
    precision_tests!(
        f64_contract,
        f64,
        rm_quad_gauss_legendre,
        rm_quad_gauss_kronrod,
        rm_quad_options_default,
        24,
        16,
        32,
        16,
        20,
        24,
        40,
        32,
        120,
        8,
        16,
        24
    );
    precision_tests!(
        f32_contract,
        f32,
        rm_quad_gauss_legendre_f32,
        rm_quad_gauss_kronrod_f32,
        rm_quad_options_default_f32,
        12,
        8,
        20,
        8,
        12,
        16,
        20,
        16,
        108,
        4,
        8,
        12
    );
    #[test]
    fn names_version_and_reason() {
        for (code, name) in [
            (0, "ok"),
            (2, "non_finite_value"),
            (3, "invalid_input"),
            (5, "null_pointer"),
            (6, "panic"),
            (7, "unknown_error"),
            (1, "unknown"),
            (4, "unknown"),
            (99, "unknown"),
        ] {
            // SAFETY: name exports return static NUL-terminated strings.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_quad_code_name(code)) }
                    .to_str()
                    .unwrap(),
                name
            );
        }
        for (status, name) in [
            (0, "converged"),
            (1, "subdivision_limit"),
            (2, "roundoff"),
            (3, "bad_integrand"),
            (4, "no_convergence"),
            (5, "divergent"),
            (6, "evaluation_limit"),
            (7, "unknown"),
            (-1, "unknown"),
        ] {
            // SAFETY: name exports return static NUL-terminated strings.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_quad_status_name(status)) }
                    .to_str()
                    .unwrap(),
                name
            );
        }
        // SAFETY: version is static and NUL-terminated.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_quad_version()) }
                .to_str()
                .unwrap(),
            ricemath_quad::VERSION
        );
        let bytes = reason_bytes(&"a".repeat(200));
        assert_eq!(&bytes[..95], &[b'a' as c_char; 95]);
        assert_eq!(bytes[95], 0);
    }
}
