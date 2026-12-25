//! C ABI replay of the sampled-data exports with the reference file of the Rust test
//! (`tests/data/sampled_cases.tsv`, read in place), tolerance 1e-13 as in `tests/sampled_data.rs`.
#![allow(
    clippy::unwrap_used,
    clippy::too_many_lines,
    clippy::borrow_as_ptr,
    clippy::multiple_unsafe_ops_per_block,
    clippy::undocumented_unsafe_blocks,
    reason = "test replay of C exports; panics are the failure signal"
)]
use ricemath_quad_capi::*;

const DATA: &str = include_str!("../../tests/data/sampled_cases.tsv");

fn list(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}
fn num(s: &str) -> f64 {
    s.parse().unwrap()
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
    // SAFETY: every pointer below comes from a live vector or struct of the stated length.
    unsafe {
        for r in rows("case") {
            let (name, x, y, uy, ux) = (r[1], list(r[2]), list(r[3]), list(r[4]), list(r[5]));
            let n = x.len();
            let (w_t, cum_t, w_s, cum_s) = (list(r[7]), list(r[8]), list(r[9]), list(r[11]));
            let scale = num(r[12]);
            let mut w = vec![0.0; n];
            assert_eq!(
                rm_quad_weights_trapezoid_x(x.as_ptr(), n, w.as_mut_ptr(), core::ptr::null_mut()),
                0
            );
            close_vec(&w, &w_t, max_abs(&w_t), name);
            assert_eq!(
                rm_quad_weights_simpson_x(x.as_ptr(), n, w.as_mut_ptr(), core::ptr::null_mut()),
                0
            );
            close_vec(&w, &w_s, max_abs(&w_s), name);
            let mut s = 0.0;
            assert_eq!(
                rm_quad_simpson_x(x.as_ptr(), y.as_ptr(), n, &mut s, core::ptr::null_mut()),
                0
            );
            close(s, num(r[10]), scale, name);
            let mut out = vec![0.0; n];
            assert_eq!(
                rm_quad_cumulative_trapezoid_x(
                    x.as_ptr(),
                    y.as_ptr(),
                    n,
                    out.as_mut_ptr(),
                    core::ptr::null_mut()
                ),
                0
            );
            close_vec(&out, &cum_t, scale, name);
            assert_eq!(
                rm_quad_cumulative_simpson_x(
                    x.as_ptr(),
                    y.as_ptr(),
                    n,
                    out.as_mut_ptr(),
                    core::ptr::null_mut()
                ),
                0
            );
            close_vec(&out, &cum_s, scale, name);
            let mut u = unc();
            assert_eq!(
                rm_quad_trapezoid_x_u(
                    x.as_ptr(),
                    y.as_ptr(),
                    uy.as_ptr(),
                    n,
                    &mut u,
                    core::ptr::null_mut()
                ),
                0
            );
            close(u.uncertainty, num(r[13]), num(r[13]), name);
            assert_eq!(
                rm_quad_simpson_x_u(
                    x.as_ptr(),
                    y.as_ptr(),
                    uy.as_ptr(),
                    n,
                    w.as_mut_ptr(),
                    &mut u,
                    core::ptr::null_mut()
                ),
                0
            );
            close(u.value, num(r[10]), scale, name);
            close(u.uncertainty, num(r[14]), num(r[14]), name);
            assert_eq!(
                rm_quad_trapezoid_xy_u(
                    x.as_ptr(),
                    ux.as_ptr(),
                    y.as_ptr(),
                    uy.as_ptr(),
                    n,
                    &mut u,
                    core::ptr::null_mut()
                ),
                0
            );
            close(u.uncertainty, num(r[17]), num(r[17]), name);
            assert_eq!(
                rm_quad_weights_trapezoid_x(x.as_ptr(), n, w.as_mut_ptr(), core::ptr::null_mut()),
                0
            );
            assert_eq!(
                rm_quad_integral_u_with_common(
                    w.as_ptr(),
                    y.as_ptr(),
                    uy.as_ptr(),
                    n,
                    0.05,
                    &mut u,
                    core::ptr::null_mut()
                ),
                0
            );
            close(u.uncertainty, num(r[16]), num(r[16]), name);
            if r[6] != "-" {
                let cov = list(r[6]);
                assert_eq!(
                    rm_quad_integral_u_cov(
                        w.as_ptr(),
                        y.as_ptr(),
                        cov.as_ptr(),
                        n,
                        &mut u,
                        core::ptr::null_mut()
                    ),
                    0
                );
                let u_ref = num(r[15]);
                close(u.uncertainty, u_ref, u_ref.max(1e-3), name);
            }
        }
        for r in rows("peak") {
            let (x, y, uy) = (list(r[2]), list(r[3]), list(r[4]));
            let (a, b, nb): (usize, usize, usize) = (
                r[5].parse().unwrap(),
                r[6].parse().unwrap(),
                r[7].parse().unwrap(),
            );
            let mut u = unc();
            assert_eq!(
                rm_quad_peak_area_with_baseline(
                    x.as_ptr(),
                    y.as_ptr(),
                    uy.as_ptr(),
                    x.len(),
                    a,
                    b,
                    nb,
                    &mut u,
                    core::ptr::null_mut()
                ),
                0
            );
            close(u.value, num(r[8]), num(r[9]), r[1]);
            close(u.uncertainty, num(r[10]), num(r[10]), r[1]);
        }
        for r in rows("between") {
            let x = list(r[2]);
            let want = list(r[5]);
            let mut w = vec![0.0; x.len()];
            assert_eq!(
                rm_quad_weights_between(
                    x.as_ptr(),
                    x.len(),
                    num(r[3]),
                    num(r[4]),
                    w.as_mut_ptr(),
                    core::ptr::null_mut()
                ),
                0
            );
            close_vec(&w, &want, max_abs(&want), r[1]);
        }
    }
}

#[test]
fn invalid_input_returns_a_code_and_detail() {
    let x = [0.0, 1.0, 1.0]; // not increasing
    let y = [1.0; 3];
    let mut v = 0.0;
    let mut d: RmQuadErrorDetail = unsafe { core::mem::zeroed() };
    // SAFETY: pointers come from live arrays of length 3.
    let code = unsafe { rm_quad_simpson_x(x.as_ptr(), y.as_ptr(), 3, &mut v, &mut d) };
    assert_ne!(code, 0);
    assert_eq!(d.code, code);
    assert_eq!(v, 0.0);
    // A null array with n > 0 gives code kind 5.
    let code = unsafe {
        rm_quad_simpson_x(
            core::ptr::null(),
            y.as_ptr(),
            3,
            &mut v,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code & 0xff, 5);
}
