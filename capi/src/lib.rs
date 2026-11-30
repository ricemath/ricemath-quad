#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};
    macro_rules! precision_tests {
        ($name:ident, $t:ty, $gl:ident, $gk:ident, $defaults:ident, $os:expr, $om:expr, $is:expr, $ie:expr, $it:expr, $ist:expr, $rs:expr, $re:expr, $es:expr, $ex:expr, $ev:expr, $er:expr) => {
            #[test]
            fn $name() {
                unsafe extern "C" fn lorentz(x: $t, ctx: *mut c_void) -> $t {
                    // SAFETY: tests pass an exclusive live u32 counter.
                    unsafe { *ctx.cast::<u32>() += 1; }
                    1.0 / (1.0 + x * x)
                }
                unsafe extern "C" fn nan(_: $t, _: *mut c_void) -> $t { <$t>::NAN }
                let mut calls = 0_u32;
                let ctx = ptr::from_mut(&mut calls).cast();
                let mut out: $t = -9.0;
                let mut rule = RmQuadRule::<$t>::default();
                let mut detail = RmQuadError { status: -1, x: 0.0, value: 0.0, reason: [1; 96] };
                let mut options = RmQuadOptions::<$t>::default();
                // SAFETY: all outputs are exclusive live objects; callbacks and context match.
                unsafe {
                    assert_eq!($defaults(&mut options), 0);
                    assert_eq!($defaults(ptr::null_mut()), 5);
                    let expected = Options::<$t>::default();
                    assert_eq!(options.epsabs.to_bits(), expected.epsabs.to_bits());
                    assert_eq!(options.epsrel.to_bits(), expected.epsrel.to_bits());
                    assert_eq!(options.max_evaluations, expected.max_evaluations);
                    assert_eq!($gl(Some(lorentz), ctx, 0.0, 1.0, 10, &mut out, &mut detail), 0);
                    let expected = ricemath_quad::gauss_legendre(|x: $t| 1.0 / (1.0 + x*x), 0.0, 1.0, 10).unwrap();
                    assert_eq!(out.to_bits(), expected.to_bits());
                    assert_eq!(calls, 10);
                    assert_eq!(detail.status, 0);
                    assert!(detail.x.is_nan() && detail.value.is_nan());
                    assert_eq!(detail.reason, [0; 96]);
                    for pair in Pair::ALL {
                        calls = 0;
                        assert_eq!($gk(Some(lorentz), ctx, 0.0, 1.0, pair.key(), &mut rule, &mut detail), 0);
                        let e = ricemath_quad::gauss_kronrod(|x: $t| 1.0 / (1.0 + x*x), 0.0, 1.0, pair).unwrap();
                        assert_eq!([rule.result.to_bits(), rule.abserr.to_bits(), rule.resabs.to_bits(), rule.resasc.to_bits()], [e.result.to_bits(), e.abserr.to_bits(), e.resabs.to_bits(), e.resasc.to_bits()]);
                        assert_eq!(rule.evaluations, e.evaluations);
                        assert_eq!(calls, e.evaluations);
                    }
                    calls = 0;
                    for f in [None, Some(lorentz as unsafe extern "C" fn($t, *mut c_void) -> $t)] {
                        assert_eq!($gl(f, ctx, 0.0, 1.0, 10, ptr::null_mut(), &mut detail), 5);
                        assert_eq!(detail.status, 5);
                        assert_eq!($gk(f, ctx, 0.0, 1.0, 1, ptr::null_mut(), &mut detail), 5);
                        assert_eq!(detail.status, 5);
                    }
                    let saved = out;
                    assert_eq!($gl(None, ctx, 0.0, 1.0, 10, &mut out, &mut detail), 5);
                    assert_eq!(out, saved);
                    assert_eq!($gk(None, ctx, 0.0, 1.0, 1, &mut rule, &mut detail), 5);
                    assert_eq!($gl(Some(lorentz), ctx, 0.0, 1.0, 21, &mut out, &mut detail), 3);
                    let Error::InvalidInput { reason } = ricemath_quad::gauss_legendre(|x: $t| x, 0.0, 1.0, 21).unwrap_err() else { panic!() };
                    assert_eq!(detail.reason, reason_bytes(reason));
                    assert_eq!(out, saved);
                    let saved_rule = rule;
                    for pair in [0, 7] {
                        assert_eq!($gk(Some(lorentz), ctx, 0.0, 1.0, pair, &mut rule, &mut detail), 3);
                        assert_eq!(detail.status, 3);
                        assert_eq!(detail.reason, reason_bytes("pair must be 1 to 6"));
                        assert_eq!(rule, saved_rule);
                    }
                    assert_eq!($gk(Some(lorentz), ctx, <$t>::NAN, 1.0, 1, &mut rule, &mut detail), 3);
                    let Error::InvalidInput { reason } = ricemath_quad::gauss_kronrod(|x: $t| x, <$t>::NAN, 1.0, Pair::Gk15).unwrap_err() else { panic!() };
                    assert_eq!(detail.reason, reason_bytes(reason));
                    assert_eq!(rule, saved_rule);
                    assert_eq!(calls, 0);
                    assert_eq!($gl(Some(nan), ptr::null_mut(), 0.0, 1.0, 10, &mut out, &mut detail), 2);
                    let Error::NonFiniteValue { x, .. } = ricemath_quad::gauss_legendre(|_: $t| <$t>::NAN, 0.0, 1.0, 10).unwrap_err() else { panic!() };
                    assert_eq!(detail.x.to_bits(), x.to_bits());
                    assert!(detail.value.is_nan());
                    assert_eq!(out, saved);
                    assert_eq!($gl(Some(nan), ptr::null_mut(), 0.0, 1.0, 10, &mut out, ptr::null_mut()), 2);
                    assert_eq!(out, saved);
                    assert_eq!($gl(Some(lorentz), ctx, 0.0, 1.0, 10, &mut out, ptr::null_mut()), 0);
                    assert_eq!(out.to_bits(), expected.to_bits());
                    assert_eq!($gk(Some(lorentz), ctx, 0.0, 1.0, 1, &mut rule, ptr::null_mut()), 0);
                }
                assert_eq!((size_of::<RmQuadOptions<$t>>(), offset_of!(RmQuadOptions<$t>, max_evaluations)), ($os, $om));
                assert_eq!((size_of::<RmQuadIntegral<$t>>(), offset_of!(RmQuadIntegral<$t>, evaluations), offset_of!(RmQuadIntegral<$t>, steps), offset_of!(RmQuadIntegral<$t>, status)), ($is, $ie, $it, $ist));
                assert_eq!((size_of::<RmQuadRule<$t>>(), offset_of!(RmQuadRule<$t>, evaluations)), ($rs, $re));
                assert_eq!(size_of::<RmQuadExtrapolation<$t>>(), 2 * size_of::<$t>());
                assert_eq!((size_of::<RmQuadError<$t>>(), offset_of!(RmQuadError<$t>, x), offset_of!(RmQuadError<$t>, value), offset_of!(RmQuadError<$t>, reason)), ($es, $ex, $ev, $er));
            }
        };
    }
    precision_tests!(f64_contract, f64, rm_quad_gauss_legendre, rm_quad_gauss_kronrod, rm_quad_options_default, 24,16,32,16,20,24,40,32,120,8,16,24);
    precision_tests!(f32_contract, f32, rm_quad_gauss_legendre_f32, rm_quad_gauss_kronrod_f32, rm_quad_options_default_f32, 12,8,20,8,12,16,20,16,108,4,8,12);
    #[test]
    fn names_version_and_reason() {
        for (code, name) in [(0,"ok"),(2,"non_finite_value"),(3,"invalid_input"),(5,"null_pointer"),(6,"panic"),(7,"unknown_error"),(1,"unknown"),(4,"unknown"),(99,"unknown")] {
            // SAFETY: name exports return static NUL-terminated strings.
            assert_eq!(unsafe { CStr::from_ptr(rm_quad_code_name(code)) }.to_str().unwrap(), name);
        }
        for (status, name) in [(0,"converged"),(1,"subdivision_limit"),(2,"roundoff"),(3,"bad_integrand"),(4,"no_convergence"),(5,"divergent"),(6,"evaluation_limit"),(7,"unknown"),(-1,"unknown")] {
            // SAFETY: name exports return static NUL-terminated strings.
            assert_eq!(unsafe { CStr::from_ptr(rm_quad_status_name(status)) }.to_str().unwrap(), name);
        }
        // SAFETY: version is static and NUL-terminated.
        assert_eq!(unsafe { CStr::from_ptr(rm_quad_version()) }.to_str().unwrap(), ricemath_quad::VERSION);
        let bytes = reason_bytes(&"a".repeat(200));
        assert_eq!(&bytes[..95], &[b'a' as c_char; 95]);
        assert_eq!(bytes[95], 0);
    }
}
