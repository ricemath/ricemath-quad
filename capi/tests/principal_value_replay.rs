//! C ABI replay of `tests/fixtures/principal_value.tsv` through the principal value exports,
//! with the tolerance of `tests/principal_value.rs`, plus invalid input and callback checks.
use core::ffi::c_void;
use ricemath_quad_capi::*;

const ROWS: &str = include_str!("../../tests/fixtures/principal_value.tsv");

struct Family {
    kind: String,
    n: i32,
}

unsafe extern "C" fn family(x: f64, ctx: *mut c_void) -> f64 {
    // SAFETY: the tests pass a pointer to a live Family.
    let fam = unsafe { &*ctx.cast::<Family>() };
    match fam.kind.as_str() {
        "const" => 1.0,
        "pow" => x.powi(fam.n),
        "exp" => x.exp(),
        _ => 1.0 / (1.0 + x * x),
    }
}
unsafe extern "C" fn nan(_: f64, _: *mut c_void) -> f64 {
    f64::NAN
}
unsafe extern "C" fn one32(_: f32, _: *mut c_void) -> f32 {
    1.0
}

fn detail() -> RmQuadErrorDetail {
    // SAFETY: the detail struct is plain integers and text bytes; zero is a valid value.
    unsafe { core::mem::zeroed() }
}

fn run(
    f: RmQuadFn<f64>,
    ctx: *mut c_void,
    args: Option<(f64, f64)>,
    c: f64,
    eps: (f64, f64),
) -> (i32, RmQuadIntegral<f64>) {
    let o = RmQuadOptions {
        epsabs: eps.0,
        epsrel: eps.1,
        max_evaluations: 200_000,
    };
    let mut out = RmQuadIntegral {
        value: 0.0,
        abserr: 0.0,
        evaluations: 0,
        steps: 0,
        status: -1,
    };
    let mut d = detail();
    let (po, pout, pd) = (&raw const o, &raw mut out, &raw mut d);
    let code = match args {
        // SAFETY: all pointers are live and valid for the call.
        Some((a, b)) => unsafe { rm_quad_cauchy_pv(f, ctx, a, b, c, 200, po, pout, pd) },
        // SAFETY: all pointers are live and valid for the call.
        None => unsafe { rm_quad_cauchy_pv_infinite(f, ctx, c, 200, po, pout, pd) },
    };
    (code, out)
}

#[test]
fn rows_match_reference() {
    // Given the mpmath rows, when each export runs, then it returns 0 within the Rust tolerance.
    let (mut valid, mut invalid) = (0, 0);
    for line in ROWS.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let p: Vec<&str> = line.split('\t').collect();
        let num = |i: usize| p[i].parse::<f64>().unwrap();
        let mut fam = Family {
            kind: p[1].to_string(),
            n: p[2].parse().unwrap(),
        };
        let ctx = (&raw mut fam).cast::<c_void>();
        let args = (p[0] == "cpv").then(|| (num(3), num(4)));
        let (code, out) = run(Some(family), ctx, args, num(5), (num(7), num(8)));
        if p[9] == "invalid" {
            assert_ne!(code, 0, "{line}");
            invalid += 1;
            continue;
        }
        let want = num(6);
        let tol = 4.0 * num(7).max(num(8) * want.abs()) + 1e-12 * want.abs().max(1.0);
        assert_eq!(code, 0, "{line}");
        assert!((out.value - want).abs() <= tol, "{line}: {}", out.value);
        assert!(out.abserr >= (out.value - want).abs(), "{line}");
        valid += 1;
    }
    assert!(valid >= 30);
    assert_eq!(invalid, 5);
}

#[test]
fn invalid_inputs_and_bad_callback() {
    // Given bad arguments, when each export runs, then it returns a nonzero code and does not unwind.
    let mut fam = Family {
        kind: "const".into(),
        n: 0,
    };
    let ctx = (&raw mut fam).cast::<c_void>();
    assert_ne!(
        run(Some(family), ctx, Some((0.0, 1.0)), 0.0, (1e-9, 1e-9)).0,
        0
    );
    assert_ne!(
        run(Some(family), ctx, Some((1.0, 0.0)), 0.5, (1e-9, 1e-9)).0,
        0
    );
    assert_ne!(run(None, ctx, Some((0.0, 1.0)), 0.5, (1e-9, 1e-9)).0, 0);
    assert_ne!(run(Some(nan), ctx, None, 0.5, (1e-9, 1e-9)).0, 0);
    assert_ne!(
        run(Some(family), ctx, Some((0.0, 1.0)), 0.5, (-1.0, -1.0)).0,
        0
    );
}

#[test]
fn f32_exports_run() {
    // Given f = 1 on [0, 1] with c = 0.25, then the float export gives ln 3 within 1e-4.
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
    let null = core::ptr::null_mut();
    // SAFETY: all pointers are live and valid for the call.
    let code =
        unsafe { rm_quad_cauchy_pv_f32(Some(one32), null, 0.0, 1.0, 0.25, 200, po, pout, pd) };
    assert_eq!(code, 0);
    assert!((out.value - 3.0f32.ln()).abs() < 1e-4, "{}", out.value);
    // SAFETY: all pointers are live and valid for the call.
    let bad = unsafe { rm_quad_cauchy_pv_f32(Some(one32), null, 0.0, 1.0, 0.0, 200, po, pout, pd) };
    assert_ne!(bad, 0);
    // SAFETY: all pointers are live and valid for the call.
    let _inf = unsafe { rm_quad_cauchy_pv_infinite_f32(Some(one32), null, 0.0, 200, po, pout, pd) };
}
