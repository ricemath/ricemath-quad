//! C ABI replay of `tests/fixtures/oscillatory.tsv` through the four oscillating exports,
//! with the tolerance of `tests/oscillatory.rs`, plus invalid input and callback checks.
#![allow(
    clippy::borrow_as_ptr,
    clippy::cast_possible_truncation,
    clippy::items_after_statements,
    clippy::multiple_unsafe_ops_per_block,
    clippy::undocumented_unsafe_blocks,
    reason = "test code calls C exports with local valid pointers"
)]
use core::ffi::c_void;
use ricemath_quad_capi::*;

const ROWS: &str = include_str!("../../tests/fixtures/oscillatory.tsv");

unsafe extern "C" fn family(x: f64, ctx: *mut c_void) -> f64 {
    // SAFETY: the tests pass a pointer to a live u32 family index.
    let k = unsafe { *ctx.cast::<u32>() };
    match k {
        0 => 1.0 / x,
        1 => 1.0 / x.sqrt(),
        2 => 1.0 / (1.0 + x * x),
        3 => x,
        4 => 1.0 - 2.0 * x + 3.0 * x * x + 0.5 * x * x * x * x,
        _ => x.exp(),
    }
}
unsafe extern "C" fn nan(_: f64, _: *mut c_void) -> f64 {
    f64::NAN
}

fn options() -> RmQuadOptions<f64> {
    RmQuadOptions {
        epsabs: 1e-11,
        epsrel: 1e-11,
        max_evaluations: 200_000,
    }
}
fn blank() -> RmQuadIntegral<f64> {
    RmQuadIntegral {
        value: 0.0,
        abserr: 0.0,
        evaluations: 0,
        steps: 0,
        status: -1,
    }
}

#[test]
fn rows_match_reference() {
    // Given the mpmath rows, when each export runs, then it returns 0, converges and is within 1e-8.
    let names = [
        "inv_x",
        "inv_sqrt_x",
        "rational",
        "poly_x",
        "poly_quartic",
        "exp",
    ];
    let mut count = 0;
    for line in ROWS.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let mut k = names.iter().position(|n| *n == c[0]).unwrap() as u32;
        let ctx = core::ptr::from_mut(&mut k).cast::<c_void>();
        let w: f64 = c[2].parse().unwrap();
        let a: f64 = c[3].parse().unwrap();
        let b: f64 = c[4].parse().unwrap_or(0.0);
        let want: f64 = c[5].parse().unwrap();
        let (o, mut out, mut d) = (options(), blank(), unsafe {
            core::mem::zeroed::<RmQuadErrorDetail>()
        });
        // SAFETY: all pointers are valid for the call.
        let code = unsafe {
            match (c[4] == "inf", c[1]) {
                (true, "sin") => rm_quad_ooura_sin(Some(family), ctx, w, &o, &mut out, &mut d),
                (true, _) => rm_quad_ooura_cos(Some(family), ctx, w, &o, &mut out, &mut d),
                (false, "sin") => {
                    rm_quad_filon_sin(Some(family), ctx, a, b, w, &o, &mut out, &mut d)
                }
                (false, _) => rm_quad_filon_cos(Some(family), ctx, a, b, w, &o, &mut out, &mut d),
            }
        };
        assert_eq!(code, 0, "{line}");
        assert!(
            (out.value - want).abs() <= 1e-8 * want.abs().max(1.0),
            "{line}: {}",
            out.value
        );
        count += 1;
    }
    assert!(count >= 70);
}

#[test]
fn invalid_inputs_and_bad_callback() {
    let (o, mut out, mut d) = (options(), blank(), unsafe {
        core::mem::zeroed::<RmQuadErrorDetail>()
    });
    let mut k = 0u32;
    let ctx = core::ptr::from_mut(&mut k).cast::<c_void>();
    // SAFETY: all pointers are valid for the call.
    unsafe {
        // omega 0 is invalid for Ooura.
        assert_ne!(
            rm_quad_ooura_sin(Some(family), ctx, 0.0, &o, &mut out, &mut d),
            0
        );
        // null callback
        assert_ne!(
            rm_quad_filon_sin(None, ctx, 0.0, 1.0, 1.0, &o, &mut out, &mut d),
            0
        );
        // NaN from the callback returns a code, no unwinding.
        assert_ne!(
            rm_quad_filon_cos(Some(nan), ctx, 0.0, 1.0, 1.0, &o, &mut out, &mut d),
            0
        );
        // f32 export is reachable and rejects omega 0.
        unsafe extern "C" fn one(_: f32, _: *mut c_void) -> f32 {
            1.0
        }
        let o32 = RmQuadOptions::<f32> {
            epsabs: 1e-5,
            epsrel: 1e-5,
            max_evaluations: 100_000,
        };
        let mut out32 = RmQuadIntegral::<f32> {
            value: 0.0,
            abserr: 0.0,
            evaluations: 0,
            steps: 0,
            status: -1,
        };
        assert_ne!(
            rm_quad_ooura_cos_f32(Some(one), ctx, 0.0, &o32, &mut out32, &mut d),
            0
        );
        assert_eq!(
            rm_quad_filon_sin_f32(Some(one), ctx, 0.0, 1.0, 0.0, &o32, &mut out32, &mut d),
            0
        );
    }
}
