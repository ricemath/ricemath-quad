//! WebAssembly C ABI: one instance, one thread. A callback may call the module again.
//! Only alloc allocates. A Rust panic is a trap (WebAssembly.RuntimeError).
use core::{
    cell::UnsafeCell,
    ffi::{c_char, c_void},
};
use ricemath_quad_capi::{
    self as capi, RmQuadError, RmQuadExtrapolation, RmQuadIntegral, RmQuadOptions, RmQuadRule,
};
/// Return code for an unsupported routine or sampled rule.
pub const RM_QUAD_WASM_UNKNOWN_ROUTINE: i32 = 100;
/// Shared results; read them before another call overwrites them.
#[repr(C)]
pub struct RmQuadWasmBuffers<T> {
    /// Adaptive result, written only on success.
    pub integral: RmQuadIntegral<T>,
    /// Fixed rule result, written only on success.
    pub rule: RmQuadRule<T>,
    /// Scalar results or default tolerances.
    pub scalar: [T; 2],
    /// Error detail, written on every computational return.
    pub error: RmQuadError<T>,
}
struct Storage(UnsafeCell<(RmQuadWasmBuffers<f64>, RmQuadWasmBuffers<f32>)>);
// SAFETY: the module ABI requires a single thread; no references survive host calls.
unsafe impl Sync for Storage {}
macro_rules! initial {
    () => {
        RmQuadWasmBuffers {
            integral: RmQuadIntegral {
                value: 0.0,
                abserr: 0.0,
                evaluations: 0,
                steps: 0,
                status: 0,
            },
            rule: RmQuadRule {
                result: 0.0,
                abserr: 0.0,
                resabs: 0.0,
                resasc: 0.0,
                evaluations: 0,
            },
            scalar: [0.0; 2],
            error: RmQuadError {
                status: 0,
                x: 0.0,
                value: 0.0,
                reason: [0; 96],
            },
        }
    };
}
static BUFFERS: Storage = Storage(UnsafeCell::new((initial!(), initial!())));
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn rm_quad_host(handle: u32, x: f64) -> f64;
}
#[cfg(not(target_arch = "wasm32"))]
std::thread_local! { static HOST: core::cell::Cell<Option<fn(u32, f64) -> f64>> = const { core::cell::Cell::new(None) }; }
fn host_call(handle: u32, x: f64) -> f64 {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: the host provides the declared function and must not invalidate module memory.
    unsafe {
        rm_quad_host(handle, x)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        HOST.get().map_or(f64::NAN, |f| f(handle, x))
    }
}
macro_rules! typed {
    ($t:ty, $index:tt, $trampoline:ident, $buffers:ident, $defaults:ident, $integrate:ident, $gl:ident, $gk:ident, $sampled:ident, $epsilon:ident,
     $default:ident, $qag:ident, $qags:ident, $qagi:ident, $tanh:ident, $exp:ident, $sinh:ident, $romberg:ident, $simpson:ident, $legendre:ident, $kronrod:ident, $trap:ident, $trapx:ident, $simp:ident, $eps:ident) => {
        unsafe extern "C" fn $trampoline(x: $t, ctx: *mut c_void) -> $t {
            host_call(ctx.addr() as u32, f64::from(x)) as $t
        }
        /// Returns the stable address of this precision's result buffers.
        #[unsafe(no_mangle)]
        pub extern "C" fn $buffers() -> *const RmQuadWasmBuffers<$t> {
            // SAFETY: address calculation creates no reference to static storage.
            unsafe { core::ptr::addr_of!((*BUFFERS.0.get()).$index) }
        }
        /// Writes default epsabs and epsrel to scalar; returns the evaluation budget.
        #[unsafe(no_mangle)]
        pub extern "C" fn $defaults() -> u32 {
            let mut o = RmQuadOptions::default();
            // SAFETY: local output is exclusive; shared storage is accessed only after the call.
            unsafe {
                capi::$default(&mut o);
                (*($buffers() as *mut RmQuadWasmBuffers<$t>)).scalar = [o.epsabs, o.epsrel];
            }
            o.max_evaluations
        }
        /// Runs routine 0 through 7; writes integral on success and error on every return.
        #[unsafe(no_mangle)]
        pub extern "C" fn $integrate(
            routine: u32,
            handle: u32,
            a: $t,
            b: $t,
            pair: u32,
            limit: u32,
            epsabs: $t,
            epsrel: $t,
            max_evaluations: u32,
        ) -> i32 {
            let options = RmQuadOptions {
                epsabs,
                epsrel,
                max_evaluations,
            };
            let ctx = core::ptr::without_provenance_mut::<c_void>(handle as usize);
            let mut out = RmQuadIntegral::default();
            let mut detail = detail();
            // SAFETY: C calls receive only local, disjoint outputs and a non-unwinding trampoline.
            let code = unsafe {
                match routine {
                    0 => capi::$qag(
                        Some($trampoline),
                        ctx,
                        a,
                        b,
                        pair,
                        limit,
                        &options,
                        &mut out,
                        &mut detail,
                    ),
                    1 => capi::$qags(
                        Some($trampoline),
                        ctx,
                        a,
                        b,
                        limit,
                        &options,
                        &mut out,
                        &mut detail,
                    ),
                    2 => capi::$qagi(
                        Some($trampoline),
                        ctx,
                        a,
                        b,
                        limit,
                        &options,
                        &mut out,
                        &mut detail,
                    ),
                    3 => capi::$tanh(
                        Some($trampoline),
                        ctx,
                        a,
                        b,
                        &options,
                        &mut out,
                        &mut detail,
                    ),
                    4 => capi::$exp(
                        Some($trampoline),
                        ctx,
                        a,
                        b,
                        &options,
                        &mut out,
                        &mut detail,
                    ),
                    5 => capi::$sinh(Some($trampoline), ctx, &options, &mut out, &mut detail),
                    6 => capi::$romberg(
                        Some($trampoline),
                        ctx,
                        a,
                        b,
                        &options,
                        &mut out,
                        &mut detail,
                    ),
                    7 => capi::$simpson(
                        Some($trampoline),
                        ctx,
                        a,
                        b,
                        &options,
                        &mut out,
                        &mut detail,
                    ),
                    _ => RM_QUAD_WASM_UNKNOWN_ROUTINE,
                }
            };
            // SAFETY: no reference into shared storage exists during callbacks.
            unsafe {
                let p = $buffers() as *mut RmQuadWasmBuffers<$t>;
                detail.status = code;
                (*p).error = detail;
                if code == 0 {
                    (*p).integral = out;
                }
            }
            code
        }
        /// Applies Gauss-Legendre, writing scalar[0] on success.
        #[unsafe(no_mangle)]
        pub extern "C" fn $gl(handle: u32, a: $t, b: $t, n: u32) -> i32 {
            let mut out = 0.0;
            let mut detail = detail();
            // SAFETY: local outputs are exclusive and the trampoline accepts the opaque handle.
            unsafe {
                let code = capi::$legendre(
                    Some($trampoline),
                    core::ptr::without_provenance_mut(handle as usize),
                    a,
                    b,
                    n,
                    &mut out,
                    &mut detail,
                );
                let p = $buffers() as *mut RmQuadWasmBuffers<$t>;
                (*p).error = detail;
                if code == 0 {
                    (*p).scalar[0] = out;
                }
                code
            }
        }
        /// Applies Gauss-Kronrod, writing rule on success.
        #[unsafe(no_mangle)]
        pub extern "C" fn $gk(handle: u32, a: $t, b: $t, pair: u32) -> i32 {
            let mut out = RmQuadRule::default();
            let mut detail = detail();
            // SAFETY: local outputs are exclusive and the trampoline accepts the opaque handle.
            unsafe {
                let code = capi::$kronrod(
                    Some($trampoline),
                    core::ptr::without_provenance_mut(handle as usize),
                    a,
                    b,
                    pair,
                    &mut out,
                    &mut detail,
                );
                let p = $buffers() as *mut RmQuadWasmBuffers<$t>;
                (*p).error = detail;
                if code == 0 {
                    (*p).rule = out;
                }
                code
            }
        }
        /// Applies sampled rule 0 (trapezoid), 1 (trapezoid_x), or 2 (Simpson).
        /// # Safety
        /// Required arrays must contain n aligned readable elements for the entire call.
        /// Arrays must not overlap result buffers. Null arrays are accepted when n is zero.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $sampled(
            rule: u32,
            x: *const $t,
            y: *const $t,
            n: u32,
            dx: $t,
        ) -> i32 {
            let mut out = 0.0;
            let mut detail = detail();
            // SAFETY: caller supplies valid arrays; all C outputs are local and disjoint.
            unsafe {
                let code = match rule {
                    0 => capi::$trap(y, n as usize, dx, &mut out, &mut detail),
                    1 => capi::$trapx(x, y, n as usize, &mut out, &mut detail),
                    2 => capi::$simp(y, n as usize, dx, &mut out, &mut detail),
                    _ => RM_QUAD_WASM_UNKNOWN_ROUTINE,
                };
                let p = $buffers() as *mut RmQuadWasmBuffers<$t>;
                detail.status = code;
                (*p).error = detail;
                if code == 0 {
                    (*p).scalar[0] = out;
                }
                code
            }
        }
        /// Extrapolates terms, writing value and abserr to scalar on success.
        /// # Safety
        /// Terms must contain n aligned readable elements, disjoint from result buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $epsilon(terms: *const $t, n: u32) -> i32 {
            let mut out = RmQuadExtrapolation::default();
            let mut detail = detail();
            // SAFETY: caller supplies valid terms; all C outputs are local and disjoint.
            unsafe {
                let code = capi::$eps(terms, n as usize, &mut out, &mut detail);
                let p = $buffers() as *mut RmQuadWasmBuffers<$t>;
                (*p).error = detail;
                if code == 0 {
                    (*p).scalar = [out.value, out.abserr];
                }
                code
            }
        }
    };
}
fn detail<T: ricemath_quad::Float>() -> RmQuadError<T> {
    RmQuadError {
        status: 0,
        x: T::from_f64(f64::NAN),
        value: T::from_f64(f64::NAN),
        reason: [0; 96],
    }
}
typed!(
    f64,
    0,
    trampoline,
    rm_quad_wasm_buffers,
    rm_quad_wasm_defaults,
    rm_quad_wasm_integrate,
    rm_quad_wasm_gauss_legendre,
    rm_quad_wasm_gauss_kronrod,
    rm_quad_wasm_sampled,
    rm_quad_wasm_epsilon_limit,
    rm_quad_options_default,
    rm_quad_qag,
    rm_quad_qags,
    rm_quad_qagi,
    rm_quad_tanh_sinh,
    rm_quad_exp_sinh,
    rm_quad_sinh_sinh,
    rm_quad_romberg,
    rm_quad_adaptive_simpson,
    rm_quad_gauss_legendre,
    rm_quad_gauss_kronrod,
    rm_quad_trapezoid,
    rm_quad_trapezoid_x,
    rm_quad_simpson,
    rm_quad_epsilon_limit
);
typed!(
    f32,
    1,
    trampoline_f32,
    rm_quad_wasm_buffers_f32,
    rm_quad_wasm_defaults_f32,
    rm_quad_wasm_integrate_f32,
    rm_quad_wasm_gauss_legendre_f32,
    rm_quad_wasm_gauss_kronrod_f32,
    rm_quad_wasm_sampled_f32,
    rm_quad_wasm_epsilon_limit_f32,
    rm_quad_options_default_f32,
    rm_quad_qag_f32,
    rm_quad_qags_f32,
    rm_quad_qagi_f32,
    rm_quad_tanh_sinh_f32,
    rm_quad_exp_sinh_f32,
    rm_quad_sinh_sinh_f32,
    rm_quad_romberg_f32,
    rm_quad_adaptive_simpson_f32,
    rm_quad_gauss_legendre_f32,
    rm_quad_gauss_kronrod_f32,
    rm_quad_trapezoid_f32,
    rm_quad_trapezoid_x_f32,
    rm_quad_simpson_f32,
    rm_quad_epsilon_limit_f32
);
/// Allocates bytes with alignment 8; zero or invalid size returns null.
/// # Safety
/// The returned allocation must be freed exactly once with the same byte count.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_quad_wasm_alloc(bytes: u32) -> *mut u8 {
    if bytes == 0 {
        return core::ptr::null_mut();
    }
    let Ok(layout) = std::alloc::Layout::from_size_align(bytes as usize, 8) else {
        return core::ptr::null_mut();
    };
    // SAFETY: layout is nonzero and valid.
    unsafe { std::alloc::alloc(layout) }
}
/// Frees an allocation; null is ignored.
/// # Safety
/// A non-null pointer must be a live alloc result with exactly this byte count.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_quad_wasm_free(ptr: *mut u8, bytes: u32) {
    if ptr.is_null() {
        return;
    }
    let layout =
        std::alloc::Layout::from_size_align(bytes as usize, 8).expect("matching allocation layout");
    // SAFETY: caller guarantees pointer and layout match a live allocation.
    unsafe {
        std::alloc::dealloc(ptr, layout);
    }
}
/// Returns a static NUL-terminated code name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_wasm_code_name(code: i32) -> *const c_char {
    if code == RM_QUAD_WASM_UNKNOWN_ROUTINE {
        c"unknown_routine".as_ptr()
    } else {
        capi::rm_quad_code_name(code)
    }
}
/// Returns the C ABI status name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_wasm_status_name(status: i32) -> *const c_char {
    capi::rm_quad_status_name(status)
}
/// Returns the C ABI version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_wasm_version() -> *const c_char {
    capi::rm_quad_version()
}
/// Returns the C ABI gauss legendre order.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_wasm_gauss_legendre_order(index: u32) -> u32 {
    capi::rm_quad_gauss_legendre_order(index)
}
/// Returns the C ABI pair points.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_wasm_pair_points(pair: u32) -> u32 {
    capi::rm_quad_pair_points(pair)
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
    };
    use ricemath_quad::{self as q, Options, Pair, Workspace};
    std::thread_local! { static LAST: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
    fn lorentz(h: u32, x: f64) -> f64 {
        LAST.set(h);
        1.0 / (1.0 + x * x)
    }
    mod double {
        pub use crate::{
            rm_quad_wasm_buffers as buffers, rm_quad_wasm_defaults as defaults,
            rm_quad_wasm_epsilon_limit as epsilon, rm_quad_wasm_gauss_kronrod as gk,
            rm_quad_wasm_gauss_legendre as gl, rm_quad_wasm_integrate as integrate,
            rm_quad_wasm_sampled as sampled,
        };
    }
    mod single {
        pub use crate::{
            rm_quad_wasm_buffers_f32 as buffers, rm_quad_wasm_defaults_f32 as defaults,
            rm_quad_wasm_epsilon_limit_f32 as epsilon, rm_quad_wasm_gauss_kronrod_f32 as gk,
            rm_quad_wasm_gauss_legendre_f32 as gl, rm_quad_wasm_integrate_f32 as integrate,
            rm_quad_wasm_sampled_f32 as sampled,
        };
    }
    macro_rules! check {
        ($t:ty, $m:ident, $size:expr, $offsets:expr) => {{
            use $m::*;
            let o = Options::<$t>::default();
            let f = |x: $t| (1.0 / (1.0 + f64::from(x) * f64::from(x))) as $t;
            HOST.set(Some(lorentz));
            for routine in 0..8 {
                let b = if routine == 2 || routine == 4 {
                    <$t>::INFINITY
                } else {
                    1.0
                };
                assert_eq!(
                    integrate(
                        routine,
                        7,
                        0.0,
                        b,
                        2,
                        50,
                        o.epsabs,
                        o.epsrel,
                        o.max_evaluations
                    ),
                    0
                );
                let mut w = Workspace::<$t, 50>::new();
                let expected = match routine {
                    0 => q::qag(f, 0.0, b, Pair::Gk21, &o, &mut w),
                    1 => q::qags(f, 0.0, b, &o, &mut w),
                    2 => q::qagi(f, 0.0, b, &o, &mut w),
                    3 => q::tanh_sinh(f, 0.0, b, &o),
                    4 => q::exp_sinh(f, 0.0, b, &o),
                    5 => q::sinh_sinh(f, &o),
                    6 => q::romberg(f, 0.0, b, &o),
                    _ => q::adaptive_simpson(f, 0.0, b, &o),
                }
                .unwrap();
                assert_eq!(LAST.get(), 7);
                // SAFETY: this single test owns the buffers and copies them between calls.
                let got = unsafe { (*buffers()).integral };
                assert_eq!(
                    (
                        got.value.to_bits(),
                        got.abserr.to_bits(),
                        got.evaluations,
                        got.steps,
                        got.status
                    ),
                    (
                        expected.value.to_bits(),
                        expected.abserr.to_bits(),
                        expected.evaluations,
                        expected.steps,
                        RmQuadIntegral::from(expected).status
                    )
                );
            }
            // SAFETY: one test accesses the buffers; C strings are static and NUL terminated.
            unsafe {
                let saved = (*buffers()).integral;
                LAST.set(0);
                assert_eq!(
                    integrate(8, 7, 0.0, 1.0, 2, 50, o.epsabs, o.epsrel, o.max_evaluations),
                    100
                );
                assert_eq!(
                    (LAST.get(), (*buffers()).error.status, (*buffers()).integral),
                    (0, 100, saved)
                );
                assert_eq!(
                    integrate(1, 7, 0.0, 1.0, 2, 51, o.epsabs, o.epsrel, o.max_evaluations),
                    3
                );
                assert_eq!(
                    ((*buffers()).error.status, (*buffers()).integral),
                    (3, saved)
                );
                assert_eq!(
                    CStr::from_ptr((*buffers()).error.reason.as_ptr())
                        .to_str()
                        .unwrap(),
                    "limit must be 50, 200 or 1000"
                );
                HOST.set(Some(|_, _| f64::NAN));
                assert_eq!(
                    integrate(1, 7, 0.0, 1.0, 2, 50, o.epsabs, o.epsrel, o.max_evaluations),
                    2
                );
                let q::Error::NonFiniteValue { x, .. } = q::qags(
                    |_: $t| <$t>::NAN,
                    0.0,
                    1.0,
                    &o,
                    &mut Workspace::<$t, 50>::new(),
                )
                .unwrap_err() else {
                    panic!()
                };
                assert_eq!((*buffers()).error.x.to_bits(), x.to_bits());
                HOST.set(Some(lorentz));
                assert_eq!(gl(7, 0.0, 1.0, 10), 0);
                assert_eq!(
                    (*buffers()).scalar[0].to_bits(),
                    q::gauss_legendre(f, 0.0, 1.0, 10).unwrap().to_bits()
                );
                assert_eq!(gk(7, 0.0, 1.0, 2), 0);
                let e = q::gauss_kronrod(f, 0.0, 1.0, Pair::Gk21).unwrap();
                let r = (*buffers()).rule;
                assert_eq!(
                    (
                        r.result.to_bits(),
                        r.abserr.to_bits(),
                        r.resabs.to_bits(),
                        r.resasc.to_bits(),
                        r.evaluations
                    ),
                    (
                        e.result.to_bits(),
                        e.abserr.to_bits(),
                        e.resabs.to_bits(),
                        e.resasc.to_bits(),
                        e.evaluations
                    )
                );
                let x: [$t; 5] = [0.0, 0.5, 2.0, 3.0, 5.0];
                let y = [1.0, 4.0, 9.0, 16.0, 25.0];
                let expected = [
                    q::trapezoid(&y, 0.5).unwrap(),
                    q::trapezoid_x(&x, &y).unwrap(),
                    q::simpson(&y, 0.5).unwrap(),
                ];
                for (rule, e) in expected.into_iter().enumerate() {
                    assert_eq!(sampled(rule as u32, x.as_ptr(), y.as_ptr(), 5, 0.5), 0);
                    assert_eq!((*buffers()).scalar[0].to_bits(), e.to_bits());
                }
                let saved = (*buffers()).scalar;
                assert_eq!(sampled(3, x.as_ptr(), y.as_ptr(), 5, 0.5), 100);
                assert_eq!(
                    ((*buffers()).error.status, (*buffers()).scalar),
                    (100, saved)
                );
                let mut sum = 0.0;
                let terms: [$t; 10] = core::array::from_fn(|i| {
                    sum += (if i % 2 == 0 { 1.0 } else { -1.0 }) / (i + 1) as $t;
                    sum
                });
                let mut table = q::EpsilonTable::new();
                let mut e = table.push(terms[0]);
                for &term in &terms[1..] {
                    e = table.push(term);
                }
                assert_eq!(epsilon(terms.as_ptr(), 10), 0);
                assert_eq!(
                    (*buffers()).scalar.map(<$t>::to_bits),
                    [e.value.to_bits(), e.abserr.to_bits()]
                );
                assert_eq!(defaults(), o.max_evaluations);
                assert_eq!(
                    (*buffers()).scalar.map(<$t>::to_bits),
                    [o.epsabs.to_bits(), o.epsrel.to_bits()]
                );
            }
            assert_eq!(size_of::<RmQuadWasmBuffers<$t>>(), $size);
            assert_eq!(
                [
                    offset_of!(RmQuadWasmBuffers<$t>, integral),
                    offset_of!(RmQuadWasmBuffers<$t>, rule),
                    offset_of!(RmQuadWasmBuffers<$t>, scalar),
                    offset_of!(RmQuadWasmBuffers<$t>, error)
                ],
                $offsets
            );
        }};
    }
    #[test]
    fn native_contract() {
        check!(f64, double, 208, [0, 32, 72, 88]);
        check!(f32, single, 156, [0, 20, 40, 48]);
        // SAFETY: allocation is live for all reads/writes; metadata strings are static.
        unsafe {
            let p = rm_quad_wasm_alloc(64);
            assert!(!p.is_null());
            assert_eq!(p.addr() % 8, 0);
            for i in 0..8 {
                p.cast::<f64>().add(i).write(i as f64);
            }
            for i in 0..8 {
                assert_eq!(p.cast::<f64>().add(i).read(), i as f64);
            }
            rm_quad_wasm_free(p, 64);
            assert!(rm_quad_wasm_alloc(0).is_null());
            rm_quad_wasm_free(core::ptr::null_mut(), 0);
            for (code, text) in [(0, "ok"), (3, "invalid_input"), (100, "unknown_routine")] {
                assert_eq!(
                    CStr::from_ptr(rm_quad_wasm_code_name(code))
                        .to_str()
                        .unwrap(),
                    text
                );
            }
            assert_eq!(
                CStr::from_ptr(rm_quad_wasm_status_name(6))
                    .to_str()
                    .unwrap(),
                "evaluation_limit"
            );
            assert_eq!(
                CStr::from_ptr(rm_quad_wasm_version()).to_str().unwrap(),
                q::VERSION
            );
        }
        for i in 0..30 {
            assert_eq!(
                rm_quad_wasm_gauss_legendre_order(i),
                capi::rm_quad_gauss_legendre_order(i)
            );
        }
        for p in 0..8 {
            assert_eq!(rm_quad_wasm_pair_points(p), capi::rm_quad_pair_points(p));
        }
    }
}
