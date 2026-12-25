//! C ABI replay of the sampled-data exports with the reference file of the Rust test
//! (`tests/data/sampled_cases.tsv`, read in place), tolerance 1e-13 as in `tests/sampled_data.rs`.
use ricemath_quad_capi::*;

macro_rules! ok {
    ($call:expr) => {
        // SAFETY: every pointer passed comes from a live vector or struct of the stated length.
        assert_eq!(unsafe { $call }, 0)
    };
}

const DATA: &str = include_str!("../../tests/data/sampled_cases.tsv");

fn list(s: &str) -> Vec<f64> {
    s.split(',')
        .map(|v| v.parse().unwrap_or(f64::NAN))
        .collect()
}
fn num(s: &str) -> f64 {
    s.parse().unwrap_or(f64::NAN)
}
fn close(got: f64, want: f64, scale: f64, what: &str) {
    assert!(
        (got - want).abs() <= 1e-13 * scale,
        "{what}: got {got:e}, want {want:e}"
    );
}
fn close_vec(got: &[f64], want: &[f64], scale: f64, what: &str) {
    assert_eq!(got.len(), want.len());
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        close(*g, *w, scale, &format!("{what}[{i}]"));
    }
}
fn max_abs(v: &[f64]) -> f64 {
    v.iter().fold(0.0_f64, |m, a| m.max(a.abs()))
}
fn f(r: &[&'static str], i: usize) -> &'static str {
    r.get(i).copied().unwrap_or("")
}
fn rows(kind: &str) -> Vec<Vec<&'static str>> {
    DATA.lines()
        .filter(|l| !l.starts_with('#') && l.split('\t').next() == Some(kind))
        .map(|l| l.split('\t').collect())
        .collect()
}
fn unc() -> RmQuadUncertain<f64> {
    RmQuadUncertain {
        value: 0.0,
        uncertainty: 0.0,
    }
}

#[test]
fn replay_of_the_generator_cases_through_c() {
    for r in rows("case") {
        replay_case(&r);
        replay_case_u(&r);
    }
    for r in rows("peak") {
        replay_peak(&r);
    }
    for r in rows("between") {
        replay_between(&r);
    }
}

fn replay_case(r: &[&'static str]) {
    {
        let (name, x, y) = (f(r, 1), list(f(r, 2)), list(f(r, 3)));
        let n = x.len();
        let (w_t, cum_t, w_s, cum_s) =
            (list(f(r, 7)), list(f(r, 8)), list(f(r, 9)), list(f(r, 11)));
        let scale = num(f(r, 12));
        let mut w = vec![0.0; n];
        ok!(rm_quad_weights_trapezoid_x(
            x.as_ptr(),
            n,
            w.as_mut_ptr(),
            core::ptr::null_mut()
        ));
        close_vec(&w, &w_t, max_abs(&w_t), name);
        ok!(rm_quad_weights_simpson_x(
            x.as_ptr(),
            n,
            w.as_mut_ptr(),
            core::ptr::null_mut()
        ));
        close_vec(&w, &w_s, max_abs(&w_s), name);
        let mut s = 0.0;
        ok!(rm_quad_simpson_x(
            x.as_ptr(),
            y.as_ptr(),
            n,
            &raw mut s,
            core::ptr::null_mut()
        ));
        close(s, num(f(r, 10)), scale, name);
        let mut out = vec![0.0; n];
        ok!(rm_quad_cumulative_trapezoid_x(
            x.as_ptr(),
            y.as_ptr(),
            n,
            out.as_mut_ptr(),
            core::ptr::null_mut()
        ));
        close_vec(&out, &cum_t, scale, name);
        ok!(rm_quad_cumulative_simpson_x(
            x.as_ptr(),
            y.as_ptr(),
            n,
            out.as_mut_ptr(),
            core::ptr::null_mut()
        ));
        close_vec(&out, &cum_s, scale, name);
    }
}

fn replay_case_u(r: &[&'static str]) {
    {
        let (name, x, y, uy, ux) = (
            f(r, 1),
            list(f(r, 2)),
            list(f(r, 3)),
            list(f(r, 4)),
            list(f(r, 5)),
        );
        let n = x.len();
        let scale = num(f(r, 12));
        let mut w = vec![0.0; n];
        let mut u = unc();
        ok!(rm_quad_trapezoid_x_u(
            x.as_ptr(),
            y.as_ptr(),
            uy.as_ptr(),
            n,
            &raw mut u,
            core::ptr::null_mut()
        ));
        close(u.uncertainty, num(f(r, 13)), num(f(r, 13)), name);
        ok!(rm_quad_simpson_x_u(
            x.as_ptr(),
            y.as_ptr(),
            uy.as_ptr(),
            n,
            w.as_mut_ptr(),
            &raw mut u,
            core::ptr::null_mut()
        ));
        close(u.value, num(f(r, 10)), scale, name);
        close(u.uncertainty, num(f(r, 14)), num(f(r, 14)), name);
        ok!(rm_quad_trapezoid_xy_u(
            x.as_ptr(),
            ux.as_ptr(),
            y.as_ptr(),
            uy.as_ptr(),
            n,
            &raw mut u,
            core::ptr::null_mut()
        ));
        close(u.uncertainty, num(f(r, 17)), num(f(r, 17)), name);
        ok!(rm_quad_weights_trapezoid_x(
            x.as_ptr(),
            n,
            w.as_mut_ptr(),
            core::ptr::null_mut()
        ));
        ok!(rm_quad_integral_u_with_common(
            w.as_ptr(),
            y.as_ptr(),
            uy.as_ptr(),
            n,
            0.05,
            &raw mut u,
            core::ptr::null_mut()
        ));
        close(u.uncertainty, num(f(r, 16)), num(f(r, 16)), name);
        if f(r, 6) != "-" {
            let cov = list(f(r, 6));
            ok!(rm_quad_integral_u_cov(
                w.as_ptr(),
                y.as_ptr(),
                cov.as_ptr(),
                n,
                &raw mut u,
                core::ptr::null_mut()
            ));
            let u_ref = num(f(r, 15));
            close(u.uncertainty, u_ref, u_ref.max(1e-3), name);
        }
    }
}

fn replay_peak(r: &[&'static str]) {
    {
        let (x, y, uy) = (list(f(r, 2)), list(f(r, 3)), list(f(r, 4)));
        let (a, b, nb): (usize, usize, usize) = (
            f(r, 5).parse().unwrap_or(usize::MAX),
            f(r, 6).parse().unwrap_or(usize::MAX),
            f(r, 7).parse().unwrap_or(usize::MAX),
        );
        let mut u = unc();
        ok!(rm_quad_peak_area_with_baseline(
            x.as_ptr(),
            y.as_ptr(),
            uy.as_ptr(),
            x.len(),
            a,
            b,
            nb,
            &raw mut u,
            core::ptr::null_mut()
        ));
        close(u.value, num(f(r, 8)), num(f(r, 9)), f(r, 1));
        close(u.uncertainty, num(f(r, 10)), num(f(r, 10)), f(r, 1));
    }
}

fn replay_between(r: &[&'static str]) {
    {
        let x = list(f(r, 2));
        let want = list(f(r, 5));
        let mut w = vec![0.0; x.len()];
        ok!(rm_quad_weights_between(
            x.as_ptr(),
            x.len(),
            num(f(r, 3)),
            num(f(r, 4)),
            w.as_mut_ptr(),
            core::ptr::null_mut()
        ));
        close_vec(&w, &want, max_abs(&want), f(r, 1));
    }
}

#[test]
fn invalid_input_returns_a_code_and_detail() {
    let x = [0.0, 1.0, 1.0]; // not increasing
    let y = [1.0; 3];
    let mut v = 0.0;
    // SAFETY: the detail record is plain integers and bytes; all zero is valid.
    let mut d: RmQuadErrorDetail = unsafe { core::mem::zeroed() };
    // SAFETY: pointers come from live arrays of length 3.
    let code = unsafe { rm_quad_simpson_x(x.as_ptr(), y.as_ptr(), 3, &raw mut v, &raw mut d) };
    assert_ne!(code, 0);
    assert_eq!(d.code, code);
    assert_eq!(v, 0.0);
    // A null array with n > 0 gives code kind 5.
    // SAFETY: x is null with n > 0; the export must reject it before reading.
    let code = unsafe {
        rm_quad_simpson_x(
            core::ptr::null(),
            y.as_ptr(),
            3,
            &raw mut v,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code & 0xff, 5);
}
