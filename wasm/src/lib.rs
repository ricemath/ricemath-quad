//! WebAssembly C ABI: one instance, one thread. A callback may call the module again.
//! Only alloc allocates. A Rust panic is a trap (WebAssembly.RuntimeError).
use core::{
    cell::UnsafeCell,
    ffi::{c_char, c_void},
};
use ricemath_quad_capi::{
    self as capi, RmQuadErrorDetail, RmQuadExtrapolation, RmQuadIntegral, RmQuadOptions, RmQuadRule,
};
/// Detail written once on every return when supplied, including success and null inputs.
/// Status is the return code; x and value are NaN and reason is zeroed by default.
/// Kind 2 records the offending x and value. Kind 3 records at most 95 reason bytes,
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
/// Return code for an unsupported routine or sampled rule.
pub const RM_QUAD_WASM_UNKNOWN_ROUTINE: i32 = 100;
/// Shared results; read them before another call overwrites them.
#[repr(C)]
#[derive(Debug)]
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
type HostFunction = fn(u32, f64) -> f64;
#[cfg(not(target_arch = "wasm32"))]
std::thread_local! { static HOST: core::cell::Cell<Option<HostFunction>> = const { core::cell::Cell::new(None) }; }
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
#[rustfmt::skip]
macro_rules! typed {
    ($t:ty, $index:tt, $trampoline:ident, $buffers:ident, $defaults:ident, $integrate:ident, $gl:ident, $gk:ident, $sampled:ident, $epsilon:ident,
    $default:ident, $qag:ident, $qags:ident, $qagi:ident, $tanh:ident, $exp:ident, $sinh:ident, $romberg:ident, $simpson:ident, $legendre:ident, $kronrod:ident, $trap:ident, $trapx:ident, $simp:ident, $eps:ident) => {
        unsafe extern "C" fn $trampoline(x: $t, ctx: *mut c_void) -> $t { <$t as ricemath_quad::Float>::from_f64(host_call(u32::try_from(ctx.addr()).unwrap_or(u32::MAX), f64::from(x))) }
        /// Returns the stable address of this precision's result buffers.
        #[unsafe(no_mangle)]
        pub extern "C" fn $buffers() -> *const RmQuadWasmBuffers<$t> {
            // SAFETY: address calculation creates no reference to static storage.
            unsafe { core::ptr::addr_of!((*BUFFERS.0.get()).$index) } }
        /// Writes default epsabs and epsrel to scalar; returns the evaluation budget.
        #[unsafe(no_mangle)]
        pub extern "C" fn $defaults() -> u32 { let mut o = RmQuadOptions::default();
            // SAFETY: local output is exclusive; shared storage is accessed only after the call.
            unsafe { capi::$default(&mut o); (*($buffers().cast_mut())).scalar = [o.epsabs, o.epsrel]; } o.max_evaluations }
        /// Runs routine 0 through 7; writes integral on success and error on every return.
        #[unsafe(no_mangle)]
        pub extern "C" fn $integrate( routine: u32, handle: u32, a: $t, b: $t, pair: u32, limit: u32, epsabs: $t, epsrel: $t, max_evaluations: u32,
        ) -> i32 { let options = RmQuadOptions { epsabs, epsrel, max_evaluations, };
            let ctx = core::ptr::without_provenance_mut::<c_void>(handle as usize); let mut out = RmQuadIntegral::default(); let mut detail = detail();
            // SAFETY: C calls receive only local, disjoint outputs and a non-unwinding trampoline.
            let code = unsafe { match routine { 0 => capi::$qag( Some($trampoline), ctx, a, b, pair, limit, &options, &mut out, &mut detail, ),
                    1 => capi::$qags( Some($trampoline), ctx, a, b, limit, &options, &mut out, &mut detail, ), 2 => capi::$qagi( Some($trampoline), ctx, a, b, limit,
                    &options, &mut out, &mut detail, ), 3 => capi::$tanh( Some($trampoline), ctx, a, b, &options, &mut out, &mut detail, ), 4 => capi::$exp(
                    Some($trampoline), ctx, a, b, &options, &mut out, &mut detail, ), 5 => capi::$sinh(Some($trampoline), ctx, &options, &mut out, &mut detail),
                    6 => capi::$romberg( Some($trampoline), ctx, a, b, &options, &mut out, &mut detail, ), 7 => capi::$simpson( Some($trampoline), ctx, a, b,
                    &options, &mut out, &mut detail, ), _ => RM_QUAD_WASM_UNKNOWN_ROUTINE, } };
            let code = capi::rm_quad_error_kind(code);
            // SAFETY: no reference into shared storage exists during callbacks.
            unsafe { let p = $buffers().cast_mut(); (*p).error = module_error(code, &detail); if code == 0 { (*p).integral = out; } }
            code }
        /// Applies Gauss-Legendre, writing `scalar[0]` on success.
        #[unsafe(no_mangle)]
        pub extern "C" fn $gl(handle: u32, a: $t, b: $t, n: u32) -> i32 { let mut out = 0.0; let mut detail = detail();
            // SAFETY: local outputs are exclusive and the trampoline accepts the opaque handle.
            unsafe { let code = capi::$legendre( Some($trampoline), core::ptr::without_provenance_mut(handle as usize), a, b, n, &mut out, &mut detail, );
                let code = capi::rm_quad_error_kind(code); let p = $buffers().cast_mut(); (*p).error = module_error(code, &detail); if code == 0 { (*p).scalar[0] = out; } code } }
        /// Applies Gauss-Kronrod, writing rule on success.
        #[unsafe(no_mangle)]
        pub extern "C" fn $gk(handle: u32, a: $t, b: $t, pair: u32) -> i32 { let mut out = RmQuadRule::default(); let mut detail = detail();
            // SAFETY: local outputs are exclusive and the trampoline accepts the opaque handle.
            unsafe { let code = capi::$kronrod( Some($trampoline), core::ptr::without_provenance_mut(handle as usize), a, b, pair, &mut out, &mut detail, );
                let code = capi::rm_quad_error_kind(code); let p = $buffers().cast_mut(); (*p).error = module_error(code, &detail); if code == 0 { (*p).rule = out; } code } }
        /// Applies sampled rule 0 (trapezoid), 1 (`trapezoid_x`), or 2 (Simpson).
        /// # Safety
        /// Required arrays must contain n aligned readable elements for the entire call.
        /// Arrays must not overlap result buffers. Null arrays are accepted when n is zero.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $sampled( rule: u32, x: *const $t, y: *const $t, n: u32, dx: $t, ) -> i32 { let mut out = 0.0;
            let mut detail = detail();
            // SAFETY: caller supplies valid arrays; all C outputs are local and disjoint.
            unsafe { let code = match rule { 0 => capi::$trap(y, n as usize, dx, &mut out, &mut detail),
                    1 => capi::$trapx(x, y, n as usize, &mut out, &mut detail), 2 => capi::$simp(y, n as usize, dx, &mut out, &mut detail),
                    _ => RM_QUAD_WASM_UNKNOWN_ROUTINE, }; let code = capi::rm_quad_error_kind(code); let p = $buffers().cast_mut(); (*p).error = module_error(code, &detail); if code == 0 {
                    (*p).scalar[0] = out; } code } }
        /// Extrapolates terms, writing value and abserr to scalar on success.
        /// # Safety
        /// Terms must contain n aligned readable elements, disjoint from result buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $epsilon(terms: *const $t, n: u32) -> i32 { let mut out = RmQuadExtrapolation::default(); let mut detail = detail();
            // SAFETY: caller supplies valid terms; all C outputs are local and disjoint.
            unsafe { let code = capi::$eps(terms, n as usize, &mut out, &mut detail); let code = capi::rm_quad_error_kind(code); let p = $buffers().cast_mut(); (*p).error = module_error(code, &detail);
                if code == 0 { (*p).scalar = [out.value, out.abserr]; } code } } }; }
fn detail() -> RmQuadErrorDetail {
    capi::fault_at(0, "", "", &[]).detail()
}
fn module_error<T: ricemath_quad::Float>(kind: i32, detail: &RmQuadErrorDetail) -> RmQuadError<T> {
    let mut error = RmQuadError {
        status: kind,
        x: T::from_f64(f64::NAN),
        value: T::from_f64(f64::NAN),
        reason: [0; 96],
    };
    if kind == 2 {
        error.x = T::from_f64(detail.expected_value);
        error.value = T::from_f64(detail.found_value);
    } else if kind == 3 {
        for (out, byte) in error.reason.iter_mut().take(95).zip(detail.reason) {
            *out = c_char::from_ne_bytes(byte.to_ne_bytes());
        }
    }
    error
}
#[rustfmt::skip]
typed!(f64, 0, trampoline, rm_quad_wasm_buffers, rm_quad_wasm_defaults, rm_quad_wasm_integrate, rm_quad_wasm_gauss_legendre, rm_quad_wasm_gauss_kronrod,
rm_quad_wasm_sampled, rm_quad_wasm_epsilon_limit, rm_quad_options_default, rm_quad_qag, rm_quad_qags, rm_quad_qagi, rm_quad_tanh_sinh,
rm_quad_exp_sinh, rm_quad_sinh_sinh, rm_quad_romberg, rm_quad_adaptive_simpson, rm_quad_gauss_legendre, rm_quad_gauss_kronrod, rm_quad_trapezoid,
rm_quad_trapezoid_x, rm_quad_simpson, rm_quad_epsilon_limit );
#[rustfmt::skip]
typed!(f32, 1, trampoline_f32, rm_quad_wasm_buffers_f32, rm_quad_wasm_defaults_f32, rm_quad_wasm_integrate_f32, rm_quad_wasm_gauss_legendre_f32,
rm_quad_wasm_gauss_kronrod_f32, rm_quad_wasm_sampled_f32, rm_quad_wasm_epsilon_limit_f32, rm_quad_options_default_f32, rm_quad_qag_f32,
rm_quad_qags_f32, rm_quad_qagi_f32, rm_quad_tanh_sinh_f32, rm_quad_exp_sinh_f32, rm_quad_sinh_sinh_f32, rm_quad_romberg_f32,
rm_quad_adaptive_simpson_f32, rm_quad_gauss_legendre_f32, rm_quad_gauss_kronrod_f32, rm_quad_trapezoid_f32, rm_quad_trapezoid_x_f32,
rm_quad_simpson_f32, rm_quad_epsilon_limit_f32 );
#[rustfmt::skip]
/// Runs sampled-data function `op` (0 to 12) of the `ricemath_quad::sampled` note, writing `scalar` (one value, or
/// value and uncertainty) or the array `out` on success, and the error on every return.
macro_rules! sampled_ext {
    ($t:ty, $buffers:ident, $name:ident, $wt:ident, $cte:ident, $ct:ident, $ws:ident, $sx:ident, $cs:ident, $wb:ident,
     $tu:ident, $su:ident, $cov:ident, $com:ident, $txy:ident, $peak:ident) => {
        /// Runs op 0 `weights_trapezoid_x`, 1 `cumulative_trapezoid_x`, 2 `cumulative_trapezoid`, 3 `weights_simpson_x`,
        /// 4 `simpson_x`, 5 `cumulative_simpson_x`, 6 `weights_between`, 7 `trapezoid_x_u`, 8 `simpson_x_u`,
        /// 9 `integral_u_cov`, 10 `integral_u_with_common`, 11 `trapezoid_xy_u` or 12 `peak_area_with_baseline`.
        /// Arrays a to d, `out` and the scalars s0, s1 and i0 to i2 are used as the function needs; `out` holds n values.
        /// # Safety
        /// Each array used holds n aligned readable values (cov holds n * n); `out` holds n writable values;
        /// no array overlaps the result buffers or `out`. Null is accepted when n is zero.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name( op: u32, a: *const $t, b: *const $t, c: *const $t, d: *const $t, out: *mut $t, n: u32, s0: $t, s1: $t,
            i0: u32, i1: u32, i2: u32, ) -> i32 {
            let n = n as usize; let mut detail = detail(); let mut one = 0.0; let mut pair = capi::RmQuadUncertain { value: 0.0, uncertainty: 0.0 };
            // SAFETY: caller supplies valid arrays; every C output other than `out` is local and disjoint.
            let code = unsafe { match op { 0 => capi::$wt(a, n, out, &mut detail), 1 => capi::$cte(a, b, n, out, &mut detail),
                2 => capi::$ct(a, n, s0, out, &mut detail), 3 => capi::$ws(a, n, out, &mut detail), 4 => capi::$sx(a, b, n, &mut one, &mut detail),
                5 => capi::$cs(a, b, n, out, &mut detail), 6 => capi::$wb(a, n, s0, s1, out, &mut detail),
                7 => capi::$tu(a, b, c, n, &mut pair, &mut detail), 8 => capi::$su(a, b, c, n, out, &mut pair, &mut detail),
                9 => capi::$cov(a, b, c, n, &mut pair, &mut detail), 10 => capi::$com(a, b, c, n, s0, &mut pair, &mut detail),
                11 => capi::$txy(a, b, c, d, n, &mut pair, &mut detail),
                12 => capi::$peak(a, b, c, n, i0 as usize, i1 as usize, i2 as usize, &mut pair, &mut detail),
                _ => RM_QUAD_WASM_UNKNOWN_ROUTINE, } };
            let code = capi::rm_quad_error_kind(code);
            // SAFETY: no reference into shared storage exists during the call.
            unsafe { let p = $buffers().cast_mut(); (*p).error = module_error(code, &detail);
                if code == 0 { (*p).scalar = if op == 4 { [one, 0.0] } else { [pair.value, pair.uncertainty] }; } }
            code } }; }
#[rustfmt::skip]
sampled_ext!(f64, rm_quad_wasm_buffers, rm_quad_wasm_sampled_ext, rm_quad_weights_trapezoid_x, rm_quad_cumulative_trapezoid_x, rm_quad_cumulative_trapezoid,
rm_quad_weights_simpson_x, rm_quad_simpson_x, rm_quad_cumulative_simpson_x, rm_quad_weights_between, rm_quad_trapezoid_x_u, rm_quad_simpson_x_u,
rm_quad_integral_u_cov, rm_quad_integral_u_with_common, rm_quad_trapezoid_xy_u, rm_quad_peak_area_with_baseline);
#[rustfmt::skip]
sampled_ext!(f32, rm_quad_wasm_buffers_f32, rm_quad_wasm_sampled_ext_f32, rm_quad_weights_trapezoid_x_f32, rm_quad_cumulative_trapezoid_x_f32,
rm_quad_cumulative_trapezoid_f32, rm_quad_weights_simpson_x_f32, rm_quad_simpson_x_f32, rm_quad_cumulative_simpson_x_f32, rm_quad_weights_between_f32,
rm_quad_trapezoid_x_u_f32, rm_quad_simpson_x_u_f32, rm_quad_integral_u_cov_f32, rm_quad_integral_u_with_common_f32, rm_quad_trapezoid_xy_u_f32,
rm_quad_peak_area_with_baseline_f32);
macro_rules! cauchy {
    ($t:ty, $trampoline:ident, $buffers:ident, $cauchy:ident, $cpv:ident, $cpvi:ident) => {
        /// Runs routine 0 (`cauchy_pv`) or 1 (`cauchy_pv_infinite`; `a` and `b` are ignored).
        /// Writes integral on success and error on every return.
        #[unsafe(no_mangle)]
        pub extern "C" fn $cauchy(
            routine: u32,
            handle: u32,
            a: $t,
            b: $t,
            c: $t,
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
                    0 => capi::$cpv(
                        Some($trampoline),
                        ctx,
                        a,
                        b,
                        c,
                        limit,
                        &options,
                        &mut out,
                        &mut detail,
                    ),
                    1 => capi::$cpvi(
                        Some($trampoline),
                        ctx,
                        c,
                        limit,
                        &options,
                        &mut out,
                        &mut detail,
                    ),
                    _ => RM_QUAD_WASM_UNKNOWN_ROUTINE,
                }
            };
            let code = capi::rm_quad_error_kind(code);
            // SAFETY: no reference into shared storage exists during callbacks.
            unsafe {
                let p = $buffers().cast_mut();
                (*p).error = module_error(code, &detail);
                if code == 0 {
                    (*p).integral = out;
                }
            }
            code
        }
    };
}
cauchy!(
    f64,
    trampoline,
    rm_quad_wasm_buffers,
    rm_quad_wasm_cauchy,
    rm_quad_cauchy_pv,
    rm_quad_cauchy_pv_infinite
);
cauchy!(
    f32,
    trampoline_f32,
    rm_quad_wasm_buffers_f32,
    rm_quad_wasm_cauchy_f32,
    rm_quad_cauchy_pv_f32,
    rm_quad_cauchy_pv_infinite_f32
);
macro_rules! oscillating {
    ($t:ty, $index:tt, $trampoline:ident, $trampoline_n:ident, $buffers:ident, $osc:ident, $cub:ident, $osin:ident, $ocos:ident, $fsin:ident, $fcos:ident, $cubature:ident) => {
        unsafe extern "C" fn $trampoline(x: $t, ctx: *mut c_void) -> $t {
            <$t as ricemath_quad::Float>::from_f64(host_call(
                u32::try_from(ctx.addr()).unwrap_or(u32::MAX),
                f64::from(x),
            ))
        }
        unsafe extern "C" fn $trampoline_n(x: *const $t, _n: usize, ctx: *mut c_void) -> $t {
            <$t as ricemath_quad::Float>::from_f64(host_call(
                u32::try_from(ctx.addr()).unwrap_or(u32::MAX),
                f64::from(u32::try_from(x.addr()).unwrap_or(u32::MAX)),
            ))
        }
        /// Runs routine 0 (`ooura_sin`), 1 (`ooura_cos`), 2 (`filon_sin`) or 3 (`filon_cos`); a and b are ignored by 0 and 1.
        /// Writes integral on success and error on every return.
        #[unsafe(no_mangle)]
        pub extern "C" fn $osc(
            routine: u32,
            handle: u32,
            a: $t,
            b: $t,
            omega: $t,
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
                    0 => capi::$osin(
                        Some($trampoline),
                        ctx,
                        omega,
                        &options,
                        &mut out,
                        &mut detail,
                    ),
                    1 => capi::$ocos(
                        Some($trampoline),
                        ctx,
                        omega,
                        &options,
                        &mut out,
                        &mut detail,
                    ),
                    2 => capi::$fsin(
                        Some($trampoline),
                        ctx,
                        a,
                        b,
                        omega,
                        &options,
                        &mut out,
                        &mut detail,
                    ),
                    3 => capi::$fcos(
                        Some($trampoline),
                        ctx,
                        a,
                        b,
                        omega,
                        &options,
                        &mut out,
                        &mut detail,
                    ),
                    _ => RM_QUAD_WASM_UNKNOWN_ROUTINE,
                }
            };
            let code = capi::rm_quad_error_kind(code);
            // SAFETY: no reference into shared storage exists during callbacks.
            unsafe {
                let p = $buffers().cast_mut();
                (*p).error = module_error(code, &detail);
                if code == 0 {
                    (*p).integral = out;
                }
            }
            code
        }
        /// Adaptive cubature on a box of `dimension` values; `lower` and `upper` point to that many values.
        /// # Safety
        /// `lower` and `upper` must be readable for `dimension` aligned values, disjoint from result buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $cub(
            handle: u32,
            dimension: u32,
            lower: *const $t,
            upper: *const $t,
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
            // SAFETY: the caller supplies valid bounds; outputs are local and the trampoline does not unwind.
            let code = unsafe {
                capi::$cubature(
                    Some($trampoline_n),
                    ctx,
                    dimension,
                    lower,
                    upper,
                    limit,
                    &options,
                    &mut out,
                    &mut detail,
                )
            };
            let code = capi::rm_quad_error_kind(code);
            // SAFETY: no reference into shared storage exists during callbacks.
            unsafe {
                let p = $buffers().cast_mut();
                (*p).error = module_error(code, &detail);
                if code == 0 {
                    (*p).integral = out;
                }
            }
            code
        }
    };
}
oscillating!(
    f64,
    0,
    osc_trampoline,
    osc_trampoline_n,
    rm_quad_wasm_buffers,
    rm_quad_wasm_oscillating,
    rm_quad_wasm_cubature,
    rm_quad_ooura_sin,
    rm_quad_ooura_cos,
    rm_quad_filon_sin,
    rm_quad_filon_cos,
    rm_quad_cubature
);
oscillating!(
    f32,
    1,
    osc_trampoline_f32,
    osc_trampoline_n_f32,
    rm_quad_wasm_buffers_f32,
    rm_quad_wasm_oscillating_f32,
    rm_quad_wasm_cubature_f32,
    rm_quad_ooura_sin_f32,
    rm_quad_ooura_cos_f32,
    rm_quad_filon_sin_f32,
    rm_quad_filon_cos_f32,
    rm_quad_cubature_f32
);
macro_rules! simplex {
    ($t:ty, $trampoline_n:ident, $buffers:ident, $export:ident, $tri_sym2:ident, $tet_sym2:ident, $tri_gauss:ident, $tet_gauss:ident) => {
        /// Runs routine 0 (`triangle_sym2`), 1 (`tetrahedron_sym2`), 2 (`triangle_gauss`) or 3 (`tetrahedron_gauss`)
        /// on the corners at `vertices` (3 corners of 2 values or 4 corners of 3 values); `order` is used by 2 and 3.
        /// Writes `scalar[0]` on success.
        /// # Safety
        /// `vertices` must be readable for the corner values of the routine and disjoint from result buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $export(
            routine: u32,
            handle: u32,
            vertices: *const $t,
            order: u32,
        ) -> i32 {
            let ctx = core::ptr::without_provenance_mut::<c_void>(handle as usize);
            let mut out: $t = 0.0;
            let mut detail = detail();
            // SAFETY: the caller supplies valid corners; outputs are local and the trampoline does not unwind.
            let code = unsafe {
                match routine {
                    0 => capi::$tri_sym2(Some($trampoline_n), ctx, vertices, &mut out, &mut detail),
                    1 => capi::$tet_sym2(Some($trampoline_n), ctx, vertices, &mut out, &mut detail),
                    2 => capi::$tri_gauss(
                        Some($trampoline_n),
                        ctx,
                        vertices,
                        order,
                        &mut out,
                        &mut detail,
                    ),
                    3 => capi::$tet_gauss(
                        Some($trampoline_n),
                        ctx,
                        vertices,
                        order,
                        &mut out,
                        &mut detail,
                    ),
                    _ => RM_QUAD_WASM_UNKNOWN_ROUTINE,
                }
            };
            let code = capi::rm_quad_error_kind(code);
            // SAFETY: no reference into shared storage exists during callbacks.
            unsafe {
                let p = $buffers().cast_mut();
                (*p).error = module_error(code, &detail);
                if code == 0 {
                    (*p).scalar[0] = out;
                }
            }
            code
        }
    };
}
simplex!(
    f64,
    osc_trampoline_n,
    rm_quad_wasm_buffers,
    rm_quad_wasm_simplex,
    rm_quad_triangle_sym2,
    rm_quad_tetrahedron_sym2,
    rm_quad_triangle_gauss,
    rm_quad_tetrahedron_gauss
);
simplex!(
    f32,
    osc_trampoline_n_f32,
    rm_quad_wasm_buffers_f32,
    rm_quad_wasm_simplex_f32,
    rm_quad_triangle_sym2_f32,
    rm_quad_tetrahedron_sym2_f32,
    rm_quad_triangle_gauss_f32,
    rm_quad_tetrahedron_gauss_f32
);
/// Allocates bytes with alignment 8; zero or invalid size returns null.
/// # Safety
/// The returned allocation must be freed exactly once with the same byte count.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_quad_wasm_alloc(bytes: u32) -> *mut u8 {
    if bytes == 0 {
        return core::ptr::null_mut();
    }
    let Ok(layout) = core::alloc::Layout::from_size_align(bytes as usize, 8) else {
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
    // SAFETY: the caller guarantees a live alloc result with this byte count, and alloc
    // returns non-null only after from_size_align accepted the same size and alignment.
    let layout = unsafe { core::alloc::Layout::from_size_align_unchecked(bytes as usize, 8) };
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
    std::thread_local! { static LAST: core::cell::Cell<u32> = const { core::cell::Cell::new(0) }; }
    fn lorentz(h: u32, x: f64) -> f64 {
        LAST.set(h);
        1.0 / (1.0 + x * x)
    }
    mod double {
        pub(super) use crate::{
            rm_quad_wasm_buffers as buffers, rm_quad_wasm_defaults as defaults,
            rm_quad_wasm_epsilon_limit as epsilon, rm_quad_wasm_gauss_kronrod as gk,
            rm_quad_wasm_gauss_legendre as gl, rm_quad_wasm_integrate as integrate,
            rm_quad_wasm_sampled as sampled,
        };
    }
    mod single {
        pub(super) use crate::{
            rm_quad_wasm_buffers_f32 as buffers, rm_quad_wasm_defaults_f32 as defaults,
            rm_quad_wasm_epsilon_limit_f32 as epsilon, rm_quad_wasm_gauss_kronrod_f32 as gk,
            rm_quad_wasm_gauss_legendre_f32 as gl, rm_quad_wasm_integrate_f32 as integrate,
            rm_quad_wasm_sampled_f32 as sampled,
        };
    }
    trait Narrow {
        fn narrow(v: f64) -> Self;
    }
    impl Narrow for f64 {
        fn narrow(v: f64) -> Self {
            v
        }
    }
    impl Narrow for f32 {
        fn narrow(v: f64) -> Self {
            <Self as q::Float>::from_f64(v)
        }
    }
    fn text(p: *const c_char) -> &'static str {
        // SAFETY: callers pass static NUL terminated strings of this crate.
        unsafe { CStr::from_ptr(p) }.to_str().unwrap()
    }
    #[rustfmt::skip]
    macro_rules! check { ($t:ty, $m:ident, $tests:ident, $size:expr, $offsets:expr) => {
        mod $tests {
            use super::*;
            use $m::*;
            fn b() -> &'static RmQuadWasmBuffers<$t> {
                // SAFETY: this single test owns the buffers and reads them between calls.
                unsafe { &*buffers() }
            }
            fn f(x: $t) -> $t { <$t as Narrow>::narrow(1.0 / (1.0 + f64::from(x) * f64::from(x))) }
            fn routines() {
                let o = Options::<$t>::default();
                HOST.set(Some(lorentz));
                for routine in 0..8 {
                    let bound = if routine == 2 || routine == 4 { <$t>::INFINITY } else { 1.0 };
                    assert_eq!(integrate(routine, 7, 0.0, bound, 2, 50, o.epsabs, o.epsrel, o.max_evaluations), 0);
                    let mut w = Workspace::<$t, 50>::new();
                    let expected = match routine {
                        0 => q::qag(f, 0.0, bound, Pair::Gk21, &o, &mut w), 1 => q::qags(f, 0.0, bound, &o, &mut w),
                        2 => q::qagi(f, 0.0, bound, &o, &mut w), 3 => q::tanh_sinh(f, 0.0, bound, &o),
                        4 => q::exp_sinh(f, 0.0, bound, &o), 5 => q::sinh_sinh(f, &o),
                        6 => q::romberg(f, 0.0, bound, &o), _ => q::adaptive_simpson(f, 0.0, bound, &o),
                    }.unwrap();
                    assert_eq!(LAST.get(), 7);
                    let got = b().integral;
                    assert_eq!((got.value.to_bits(), got.abserr.to_bits(), got.evaluations, got.steps, got.status),
                        (expected.value.to_bits(), expected.abserr.to_bits(), expected.evaluations, expected.steps, RmQuadIntegral::from(expected).status));
                }
            }
            fn errors() {
                let o = Options::<$t>::default();
                let saved = b().integral;
                LAST.set(0);
                assert_eq!(integrate(8, 7, 0.0, 1.0, 2, 50, o.epsabs, o.epsrel, o.max_evaluations), 100);
                assert_eq!((LAST.get(), b().error.status, b().integral), (0, 100, saved));
                assert_eq!(integrate(1, 7, 0.0, 1.0, 2, 51, o.epsabs, o.epsrel, o.max_evaluations), 3);
                assert_eq!((b().error.status, b().integral), (3, saved));
                assert_eq!(text(b().error.reason.as_ptr()), "limit must be 50, 200 or 1000");
                HOST.set(Some(|_, _| f64::NAN));
                assert_eq!(integrate(1, 7, 0.0, 1.0, 2, 50, o.epsabs, o.epsrel, o.max_evaluations), 2);
                let q::Error::NonFiniteValue { x, .. } = q::qags(|_: $t| <$t>::NAN, 0.0, 1.0, &o, &mut Workspace::<$t, 50>::new()).unwrap_err() else { panic!() };
                assert_eq!(b().error.x.to_bits(), x.to_bits());
                HOST.set(Some(lorentz));
            }
            fn rules() {
                assert_eq!(gl(7, 0.0, 1.0, 10), 0);
                assert_eq!(b().scalar[0].to_bits(), q::gauss_legendre(f, 0.0, 1.0, 10).unwrap().to_bits());
                assert_eq!(gk(7, 0.0, 1.0, 2), 0);
                let e = q::gauss_kronrod(f, 0.0, 1.0, Pair::Gk21).unwrap();
                let r = b().rule;
                assert_eq!((r.result.to_bits(), r.abserr.to_bits(), r.resabs.to_bits(), r.resasc.to_bits(), r.evaluations),
                    (e.result.to_bits(), e.abserr.to_bits(), e.resabs.to_bits(), e.resasc.to_bits(), e.evaluations));
            }
            fn samples() {
                let x: [$t; 5] = [0.0, 0.5, 2.0, 3.0, 5.0];
                let y = [1.0, 4.0, 9.0, 16.0, 25.0];
                let expected = [q::trapezoid(&y, 0.5).unwrap(), q::trapezoid_x(&x, &y).unwrap(), q::simpson(&y, 0.5).unwrap()];
                for (rule, e) in expected.into_iter().enumerate() {
                    // SAFETY: `x` and `y` hold 5 values.
                    let status = unsafe { sampled(u32::try_from(rule).unwrap(), x.as_ptr(), y.as_ptr(), 5, 0.5) };
                    assert_eq!(status, 0);
                    assert_eq!(b().scalar[0].to_bits(), e.to_bits());
                }
                let saved = b().scalar;
                // SAFETY: `x` and `y` hold 5 values.
                let status = unsafe { sampled(3, x.as_ptr(), y.as_ptr(), 5, 0.5) };
                assert_eq!(status, 100);
                assert_eq!((b().error.status, b().scalar), (100, saved));
            }
            fn tables() {
                let o = Options::<$t>::default();
                let mut sum = 0.0;
                let terms: [$t; 10] = core::array::from_fn(|i| { sum += (if i % 2 == 0 { 1.0 } else { -1.0 }) / <$t>::from(u8::try_from(i + 1).unwrap()); sum });
                let mut table = q::EpsilonTable::new();
                let mut e = table.push(terms[0]);
                for &term in &terms[1..] { e = table.push(term); }
                // SAFETY: `terms` holds 10 values.
                let status = unsafe { epsilon(terms.as_ptr(), 10) };
                assert_eq!(status, 0);
                assert_eq!(b().scalar.map(<$t>::to_bits), [e.value.to_bits(), e.abserr.to_bits()]);
                assert_eq!(defaults(), o.max_evaluations);
                assert_eq!(b().scalar.map(<$t>::to_bits), [o.epsabs.to_bits(), o.epsrel.to_bits()]);
            }
            pub(super) fn all() {
                routines(); errors(); rules(); samples(); tables();
                assert_eq!(size_of::<RmQuadWasmBuffers<$t>>(), $size);
                assert_eq!([offset_of!(RmQuadWasmBuffers<$t>, integral), offset_of!(RmQuadWasmBuffers<$t>, rule),
                    offset_of!(RmQuadWasmBuffers<$t>, scalar), offset_of!(RmQuadWasmBuffers<$t>, error)], $offsets);
            }
        }
    }; }
    check!(f64, double, double_tests, 208, [0, 32, 72, 88]);
    check!(f32, single, single_tests, 156, [0, 20, 40, 48]);
    fn alloc_roundtrip() {
        // SAFETY: the allocator accepts any size.
        let p = unsafe { rm_quad_wasm_alloc(64) };
        assert!(!p.is_null());
        assert_eq!(p.addr() % 8, 0);
        for i in 0..8_usize {
            let bytes = f64::from(u8::try_from(i).unwrap()).to_ne_bytes();
            // SAFETY: the allocation holds 64 bytes and `i * 8 + 8 <= 64`.
            unsafe { core::ptr::copy_nonoverlapping(bytes.as_ptr(), p.wrapping_add(i * 8), 8) };
        }
        for i in 0..8_usize {
            let mut bytes = [0_u8; 8];
            // SAFETY: the allocation holds 64 bytes and `i * 8 + 8 <= 64`.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    p.wrapping_add(i * 8).cast_const(),
                    bytes.as_mut_ptr(),
                    8,
                );
            }
            assert_eq!(
                f64::from_ne_bytes(bytes),
                f64::from(u8::try_from(i).unwrap())
            );
        }
        // SAFETY: `p` came from the allocator with 64 bytes.
        unsafe { rm_quad_wasm_free(p, 64) };
        // SAFETY: the allocator accepts any size.
        assert!(unsafe { rm_quad_wasm_alloc(0) }.is_null());
        // SAFETY: a null pointer with zero bytes is the documented no-op.
        unsafe { rm_quad_wasm_free(core::ptr::null_mut(), 0) };
    }
    fn names() {
        for (code, name) in [(0, "ok"), (3, "invalid_input"), (100, "unknown_routine")] {
            assert_eq!(text(rm_quad_wasm_code_name(code)), name);
        }
        assert_eq!(text(rm_quad_wasm_status_name(6)), "evaluation_limit");
        assert_eq!(text(rm_quad_wasm_version()), q::VERSION);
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
    #[test]
    fn native_contract() {
        double_tests::all();
        single_tests::all();
        alloc_roundtrip();
        names();
    }
}

#[cfg(feature = "catalog")]
#[path = "../../tests/common/catalog.rs"]
mod catalog_problems;
/// Alias that keeps the `common::catalog::PROBLEMS` paths of this file.
#[cfg(feature = "catalog")]
mod common {
    pub(super) use super::catalog_problems as catalog;
}
/// Number of embedded fixture problems (available only with `catalog`).
#[cfg(feature = "catalog")]
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_wasm_catalog_len() -> u32 {
    let _ = (common::catalog::Family::name, common::catalog::problem);
    u32::try_from(common::catalog::PROBLEMS.len()).unwrap_or(u32::MAX)
}
/// Evaluate a fixture integrand using libm; an out-of-range index returns NaN.
#[cfg(feature = "catalog")]
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_wasm_catalog_eval(index: u32, x: f64) -> f64 {
    common::catalog::PROBLEMS
        .get(index as usize)
        .map_or(f64::NAN, |p| p.f(x))
}
