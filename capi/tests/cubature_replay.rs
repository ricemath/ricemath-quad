//! C ABI check of the cubature exports: a known integral, and invalid input.
use core::ffi::c_void;
use ricemath_quad_capi::*;

unsafe extern "C" fn product(x: *const f64, n: usize, _: *mut c_void) -> f64 {
    // SAFETY: the export passes n valid values.
    unsafe { core::slice::from_raw_parts(x, n) }
        .iter()
        .sum::<f64>()
        .exp()
}
unsafe extern "C" fn one(x: *const f64, n: usize, _: *mut c_void) -> f64 {
    // SAFETY: the export passes n valid values.
    let _ = unsafe { core::slice::from_raw_parts(x, n) };
    1.0
}

fn detail() -> RmQuadErrorDetail {
    // SAFETY: plain integers and text bytes; zero is valid.
    unsafe { core::mem::zeroed() }
}

#[test]
fn cubature_exp_sum_matches_closed_form() {
    let o = RmQuadOptions {
        epsabs: 0.0,
        epsrel: 1e-8,
        max_evaluations: 1_000_000,
    };
    let mut out = RmQuadIntegral {
        value: 0.0,
        abserr: 0.0,
        evaluations: 0,
        steps: 0,
        status: -1,
    };
    let (lo, hi) = ([0.0; 3], [1.0; 3]);
    let mut d = detail();
    // SAFETY: all pointers are live and valid for the call.
    let code = unsafe {
        rm_quad_cubature(
            Some(product),
            core::ptr::null_mut(),
            3,
            lo.as_ptr(),
            hi.as_ptr(),
            100,
            &raw const o,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(code, 0);
    let exact = (1.0_f64.exp() - 1.0).powi(3);
    assert!((out.value - exact).abs() <= 1e-7 * exact);
}

#[test]
fn cubature_rejects_bad_dimension_and_limit() {
    let o = RmQuadOptions {
        epsabs: 0.0,
        epsrel: 1e-8,
        max_evaluations: 1_000_000,
    };
    let mut out = RmQuadIntegral {
        value: 0.0,
        abserr: 0.0,
        evaluations: 0,
        steps: 0,
        status: -1,
    };
    let (lo, hi) = ([0.0; 9], [1.0; 9]);
    for (dim, limit) in [(1_u32, 100_u32), (9, 100), (2, 7)] {
        let mut d = detail();
        // SAFETY: all pointers are live and valid for the call.
        let code = unsafe {
            rm_quad_cubature(
                Some(one),
                core::ptr::null_mut(),
                dim,
                lo.as_ptr(),
                hi.as_ptr(),
                limit,
                &raw const o,
                &raw mut out,
                &raw mut d,
            )
        };
        assert_eq!(rm_quad_error_kind(code), 3, "dim {dim} limit {limit}");
    }
}

#[test]
fn triangle_area_and_bad_order() {
    let v = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
    let (mut out, mut d) = (0.0_f64, detail());
    // SAFETY: all pointers are live and valid for the call.
    let code = unsafe {
        rm_quad_triangle_gauss(
            Some(one),
            core::ptr::null_mut(),
            v.as_ptr(),
            4,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(code, 0);
    assert!((out - 0.5).abs() < 1e-14);
    // SAFETY: as above.
    let code = unsafe {
        rm_quad_triangle_gauss(
            Some(one),
            core::ptr::null_mut(),
            v.as_ptr(),
            0,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_ne!(code, 0);
    // SAFETY: as above; a null callback is rejected before use.
    let code = unsafe {
        rm_quad_triangle_sym2(
            None,
            core::ptr::null_mut(),
            v.as_ptr(),
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(rm_quad_error_kind(code), 5);
}
