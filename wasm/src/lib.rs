#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}};
    use ricemath_quad::{self as q, Options, Pair, Workspace};
    std::thread_local! { static LAST: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
    fn lorentz(h: u32, x: f64) -> f64 { LAST.set(h); 1.0 / (1.0 + x * x) }
    macro_rules! check {
        ($t:ty, $m:ident, $size:expr, $offsets:expr) => {{
            use $m::*;
            let o = Options::<$t>::default();
            let f = |x: $t| (1.0 / (1.0 + f64::from(x) * f64::from(x))) as $t;
            HOST.set(Some(lorentz));
            for routine in 0..8 {
                let b = if routine == 2 || routine == 4 { <$t>::INFINITY } else { 1.0 };
                assert_eq!(integrate(routine, 7, 0.0, b, 2, 50, o.epsabs, o.epsrel, o.max_evaluations), 0);
                let mut w = Workspace::<$t, 50>::new();
                let expected = match routine {
                    0 => q::qag(f, 0.0, b, Pair::Gk21, &o, &mut w),
                    1 => q::qags(f, 0.0, b, &o, &mut w),
                    2 => q::qagi(f, 0.0, b, &o, &mut w),
                    3 => q::tanh_sinh(f, 0.0, b, &o), 4 => q::exp_sinh(f, 0.0, b, &o),
                    5 => q::sinh_sinh(f, &o), 6 => q::romberg(f, 0.0, b, &o),
                    _ => q::adaptive_simpson(f, 0.0, b, &o),
                }.unwrap();
                assert_eq!(LAST.get(), 7);
                // SAFETY: this single test owns the buffers and copies them between calls.
                let got = unsafe { (*buffers()).integral };
                assert_eq!((got.value.to_bits(), got.abserr.to_bits(), got.evaluations, got.steps, got.status),
                    (expected.value.to_bits(), expected.abserr.to_bits(), expected.evaluations, expected.steps, RmQuadIntegral::from(expected).status));
            }
            // SAFETY: one test accesses the buffers; C strings are static and NUL terminated.
            unsafe {
                let saved = (*buffers()).integral;
                LAST.set(0);
                assert_eq!(integrate(8, 7, 0.0, 1.0, 2, 50, o.epsabs, o.epsrel, o.max_evaluations), 100);
                assert_eq!((LAST.get(), (*buffers()).error.status, (*buffers()).integral), (0, 100, saved));
                assert_eq!(integrate(1, 7, 0.0, 1.0, 2, 51, o.epsabs, o.epsrel, o.max_evaluations), 3);
                assert_eq!(((*buffers()).error.status, (*buffers()).integral), (3, saved));
                assert_eq!(CStr::from_ptr((*buffers()).error.reason.as_ptr()).to_str().unwrap(), "limit must be 50, 200 or 1000");
                HOST.set(Some(|_, _| f64::NAN));
                assert_eq!(integrate(1, 7, 0.0, 1.0, 2, 50, o.epsabs, o.epsrel, o.max_evaluations), 2);
                let q::Error::NonFiniteValue { x, .. } = q::qags(|_: $t| <$t>::NAN, 0.0, 1.0, &o, &mut Workspace::<$t, 50>::new()).unwrap_err() else { panic!() };
                assert_eq!((*buffers()).error.x.to_bits(), x.to_bits());
                HOST.set(Some(lorentz));
                assert_eq!(gl(7, 0.0, 1.0, 10), 0);
                assert_eq!((*buffers()).scalar[0].to_bits(), q::gauss_legendre(f, 0.0, 1.0, 10).unwrap().to_bits());
                assert_eq!(gk(7, 0.0, 1.0, 2), 0);
                let e = q::gauss_kronrod(f, 0.0, 1.0, Pair::Gk21).unwrap(); let r = (*buffers()).rule;
                assert_eq!((r.result.to_bits(), r.abserr.to_bits(), r.resabs.to_bits(), r.resasc.to_bits(), r.evaluations),
                    (e.result.to_bits(), e.abserr.to_bits(), e.resabs.to_bits(), e.resasc.to_bits(), e.evaluations));
                let x: [$t; 5] = [0.0, 0.5, 2.0, 3.0, 5.0]; let y = [1.0, 4.0, 9.0, 16.0, 25.0];
                let expected = [q::trapezoid(&y, 0.5).unwrap(), q::trapezoid_x(&x, &y).unwrap(), q::simpson(&y, 0.5).unwrap()];
                for (rule, e) in expected.into_iter().enumerate() {
                    assert_eq!(sampled(rule as u32, x.as_ptr(), y.as_ptr(), 5, 0.5), 0);
                    assert_eq!((*buffers()).scalar[0].to_bits(), e.to_bits());
                }
                let saved = (*buffers()).scalar;
                assert_eq!(sampled(3, x.as_ptr(), y.as_ptr(), 5, 0.5), 100);
                assert_eq!(((*buffers()).error.status, (*buffers()).scalar), (100, saved));
                let mut sum = 0.0; let terms: [$t; 10] = core::array::from_fn(|i| { sum += (if i % 2 == 0 { 1.0 } else { -1.0 }) / (i + 1) as $t; sum });
                let mut table = q::EpsilonTable::new(); let mut e = table.push(terms[0]);
                for &term in &terms[1..] { e = table.push(term); }
                assert_eq!(epsilon(terms.as_ptr(), 10), 0);
                assert_eq!((*buffers()).scalar.map(<$t>::to_bits), [e.value.to_bits(), e.abserr.to_bits()]);
                assert_eq!(defaults(), o.max_evaluations);
                assert_eq!((*buffers()).scalar.map(<$t>::to_bits), [o.epsabs.to_bits(), o.epsrel.to_bits()]);
            }
            assert_eq!(size_of::<RmQuadWasmBuffers<$t>>(), $size);
            assert_eq!([offset_of!(RmQuadWasmBuffers<$t>, integral), offset_of!(RmQuadWasmBuffers<$t>, rule), offset_of!(RmQuadWasmBuffers<$t>, scalar), offset_of!(RmQuadWasmBuffers<$t>, error)], $offsets);
        }};
    }
    #[test]
    fn native_contract() {
        check!(f64, double, 208, [0, 32, 72, 88]);
        check!(f32, single, 156, [0, 20, 40, 48]);
        // SAFETY: allocation is live for all reads/writes; metadata strings are static.
        unsafe {
            let p = rm_quad_wasm_alloc(64); assert!(!p.is_null()); assert_eq!(p.addr() % 8, 0);
            for i in 0..8 { p.cast::<f64>().add(i).write(i as f64); }
            for i in 0..8 { assert_eq!(p.cast::<f64>().add(i).read(), i as f64); }
            rm_quad_wasm_free(p, 64); assert!(rm_quad_wasm_alloc(0).is_null());
            rm_quad_wasm_free(core::ptr::null_mut(), 0);
            for (code, text) in [(0, "ok"), (3, "invalid_input"), (100, "unknown_routine")] {
                assert_eq!(CStr::from_ptr(rm_quad_wasm_code_name(code)).to_str().unwrap(), text);
            }
            assert_eq!(CStr::from_ptr(rm_quad_wasm_status_name(6)).to_str().unwrap(), "evaluation_limit");
            assert_eq!(CStr::from_ptr(rm_quad_wasm_version()).to_str().unwrap(), q::VERSION);
        }
        for i in 0..30 { assert_eq!(rm_quad_wasm_gauss_legendre_order(i), capi::rm_quad_gauss_legendre_order(i)); }
        for p in 0..8 { assert_eq!(rm_quad_wasm_pair_points(p), capi::rm_quad_pair_points(p)); }
    }
}
