//! C ABI replay of `tests/fixtures/oscillatory.tsv` through the four oscillating exports,
//! with the tolerance of `tests/oscillatory.rs`, plus invalid input and callback checks.
use core::ffi::c_void;
use ricemath_quad_capi::*;

const ROWS: &str = include_str!("../../tests/fixtures/oscillatory.tsv");
const NAMES: [&str; 6] = [
    "inv_x",
    "inv_sqrt_x",
    "rational",
    "poly_x",
    "poly_quartic",
    "exp",
];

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
unsafe extern "C" fn one(_: f32, _: *mut c_void) -> f32 {
    1.0
}

const OPTIONS: RmQuadOptions<f64> = RmQuadOptions {
    epsabs: 1e-11,
    epsrel: 1e-11,
    max_evaluations: 200_000,
};
const BLANK: RmQuadIntegral<f64> = RmQuadIntegral {
    value: 0.0,
    abserr: 0.0,
    evaluations: 0,
    steps: 0,
    status: -1,
};

fn detail() -> RmQuadErrorDetail {
    // SAFETY: the detail struct is plain integers and text bytes; zero is a valid value.
    unsafe { core::mem::zeroed() }
}

/// Which export to call: 0 Ooura sine, 1 Ooura cosine, 2 Filon sine, 3 Filon cosine.
fn call(which: u32, f: RmQuadFn<f64>, k: &mut u32, a: f64, b: f64, w: f64) -> (i32, f64) {
    let ctx = core::ptr::from_mut(k).cast::<c_void>();
    let (o, mut out, mut d) = (OPTIONS, BLANK, detail());
    let (po, pout, pd) = (&raw const o, &raw mut out, &raw mut d);
    let code = match which {
        // SAFETY: all pointers are live and valid for the call.
        0 => unsafe { rm_quad_ooura_sin(f, ctx, w, po, pout, pd) },
        // SAFETY: all pointers are live and valid for the call.
        1 => unsafe { rm_quad_ooura_cos(f, ctx, w, po, pout, pd) },
        // SAFETY: all pointers are live and valid for the call.
        2 => unsafe { rm_quad_filon_sin(f, ctx, a, b, w, po, pout, pd) },
        // SAFETY: all pointers are live and valid for the call.
        _ => unsafe { rm_quad_filon_cos(f, ctx, a, b, w, po, pout, pd) },
    };
    (code, out.value)
}

#[test]
fn rows_match_reference() {
    // Given the mpmath rows, when each export runs, then it returns 0 and is within 1e-8.
    let mut count = 0;
    for line in ROWS.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let mut k = u32::try_from(NAMES.iter().position(|n| *n == c[0]).unwrap()).unwrap();
        let w: f64 = c[2].parse().unwrap();
        let a: f64 = c[3].parse().unwrap();
        let b: f64 = c[4].parse().unwrap_or(0.0);
        let want: f64 = c[5].parse().unwrap();
        let which = u32::from(c[4] != "inf") * 2 + u32::from(c[1] != "sin");
        let (code, value) = call(which, Some(family), &mut k, a, b, w);
        assert_eq!(code, 0, "{line}");
        assert!(
            (value - want).abs() <= 1e-8 * want.abs().max(1.0),
            "{line}: {value}"
        );
        count += 1;
    }
    assert!(count >= 70);
}

#[test]
fn invalid_inputs_and_bad_callback() {
    // Given bad arguments, when each export runs, then it returns a nonzero code and does not unwind.
    let mut k = 0u32;
    assert_ne!(call(0, Some(family), &mut k, 0.0, 0.0, 0.0).0, 0);
    assert_ne!(call(2, None, &mut k, 0.0, 1.0, 1.0).0, 0);
    assert_ne!(call(3, Some(nan), &mut k, 0.0, 1.0, 1.0).0, 0);
}

#[test]
fn f32_exports_run() {
    // Given the float exports, when omega is 0, then Ooura fails and Filon gives the plain integral.
    let o = RmQuadOptions::<f32> {
        epsabs: 1e-5,
        epsrel: 1e-5,
        max_evaluations: 100_000,
    };
    let mut out = RmQuadIntegral::<f32> {
        value: 0.0,
        abserr: 0.0,
        evaluations: 0,
        steps: 0,
        status: -1,
    };
    let mut d = detail();
    let (po, pout, pd) = (&raw const o, &raw mut out, &raw mut d);
    // SAFETY: all pointers are live and valid for the call.
    let bad = unsafe { rm_quad_ooura_cos_f32(Some(one), core::ptr::null_mut(), 0.0, po, pout, pd) };
    assert_ne!(bad, 0);
    // SAFETY: all pointers are live and valid for the call.
    let good = unsafe {
        rm_quad_filon_sin_f32(
            Some(one),
            core::ptr::null_mut(),
            0.0,
            1.0,
            0.0,
            po,
            pout,
            pd,
        )
    };
    assert_eq!(good, 0);
}
