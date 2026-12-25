//! Tests of the weights, running integrals, Simpson rule for uneven spacing, uncertainty of an
//! integral and peak area of `ricemath_quad::sampled`.
//!
//! Reference values come from `tools/oracle/gen_sampled.py` (exact fractions) in
//! `tests/data/sampled_cases.tsv`; the hand cases are from the task text. Tolerance: 1e-13
//! relative to the stated scale of each case.

use ricemath_quad::Error;
use ricemath_quad::sampled::{
    cumulative_simpson_x, cumulative_trapezoid, cumulative_trapezoid_x, integral_u_cov,
    integral_u_with_common, peak_area_with_baseline, simpson_x, simpson_x_u, trapezoid_x_u,
    trapezoid_xy_u, weights_between, weights_simpson_x, weights_trapezoid_x,
};

const DATA: &str = include_str!("data/sampled_cases.tsv");
const TOL: f64 = 1e-13;

fn list(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}

fn num(s: &str) -> f64 {
    s.parse().unwrap()
}

fn rows(kind: &str) -> Vec<Vec<&'static str>> {
    DATA.lines()
        .filter(|l| !l.starts_with('#') && l.split('\t').next() == Some(kind))
        .map(|l| l.split('\t').collect())
        .collect()
}

fn close(got: f64, want: f64, scale: f64, what: &str) {
    assert!(
        (got - want).abs() <= TOL * scale,
        "{what}: got {got:e}, want {want:e}, scale {scale:e}"
    );
}

fn close_vec(got: &[f64], want: &[f64], scale: f64, what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: length");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        close(*g, *w, scale, &format!("{what}[{i}]"));
    }
}

fn max_abs(v: &[f64]) -> f64 {
    v.iter().fold(0.0_f64, |m, a| m.max(a.abs()))
}

fn is_invalid<T>(r: Result<T, Error<f64>>) -> bool {
    r.is_err_and(|e| matches!(e, Error::InvalidInput { .. }))
}

#[test]
fn hand_cases_from_the_task_text() {
    // Given x = (0, 1, 3), y = (1, 2, 4): the weights are (0.5, 1.5, 1.0) and I = 7.5.
    let x = [0.0, 1.0, 3.0];
    let mut w = [0.0; 3];
    weights_trapezoid_x(&x, &mut w).unwrap();
    assert_eq!(w, [0.5, 1.5, 1.0]);
    let (i, u) = trapezoid_x_u(&x, &[1.0, 2.0, 4.0], &[0.1; 3]).unwrap();
    assert_eq!(i, 7.5);
    close(u, 0.187_082_869_338_697_08, 1.0, "u");
    // y = x^2: Simpson gives 9 exactly, with the weights (0, 2.25, 0.75); the trapezoid 10.5.
    let y = [0.0, 1.0, 9.0];
    assert_eq!(simpson_x(&x, &y).unwrap(), 9.0);
    weights_simpson_x(&x, &mut w).unwrap();
    assert_eq!(w, [0.0, 2.25, 0.75]);
    let (t, _) = trapezoid_x_u(&x, &y, &[0.0; 3]).unwrap();
    assert_eq!(t, 10.5);
}

#[test]
fn replay_of_the_generator_cases() {
    let cases = rows("case");
    assert_eq!(cases.len(), 40);
    for r in cases {
        let (name, x, y, uy, ux) = (r[1], list(r[2]), list(r[3]), list(r[4]), list(r[5]));
        let n = x.len();
        let (w_t, cum_t, w_s, cum_s) = (list(r[7]), list(r[8]), list(r[9]), list(r[11]));
        let scale = num(r[12]);
        let mut w = vec![0.0; n];
        weights_trapezoid_x(&x, &mut w).unwrap();
        close_vec(
            &w,
            &w_t,
            max_abs(&w_t),
            &format!("{name} weights_trapezoid_x"),
        );
        weights_simpson_x(&x, &mut w).unwrap();
        close_vec(
            &w,
            &w_s,
            max_abs(&w_s),
            &format!("{name} weights_simpson_x"),
        );
        close(simpson_x(&x, &y).unwrap(), num(r[10]), scale, name);
        let mut out = vec![0.0; n];
        cumulative_trapezoid_x(&x, &y, &mut out).unwrap();
        close_vec(
            &out,
            &cum_t,
            scale,
            &format!("{name} cumulative_trapezoid_x"),
        );
        cumulative_simpson_x(&x, &y, &mut out).unwrap();
        close_vec(&out, &cum_s, scale, &format!("{name} cumulative_simpson_x"));
        let (_, u_t) = trapezoid_x_u(&x, &y, &uy).unwrap();
        close(
            u_t,
            num(r[13]),
            num(r[13]),
            &format!("{name} trapezoid_x_u"),
        );
        let (i_s, u_s) = simpson_x_u(&x, &y, &uy, &mut w).unwrap();
        close(i_s, num(r[10]), scale, name);
        close(u_s, num(r[14]), num(r[14]), &format!("{name} simpson_x_u"));
        let (_, u_xy) = trapezoid_xy_u(&x, &ux, &y, &uy).unwrap();
        close(
            u_xy,
            num(r[17]),
            num(r[17]),
            &format!("{name} trapezoid_xy_u"),
        );
        weights_trapezoid_x(&x, &mut w).unwrap();
        let (_, u_c) = integral_u_with_common(&w, &y, &uy, 0.05).unwrap();
        close(
            u_c,
            num(r[16]),
            num(r[16]),
            &format!("{name} integral_u_with_common"),
        );
        if r[6] != "-" {
            let (_, u_v) = integral_u_cov(&w, &y, &list(r[6])).unwrap();
            let u_ref = num(r[15]);
            close(
                u_v,
                u_ref,
                u_ref.max(1e-3),
                &format!("{name} integral_u_cov"),
            );
        }
    }
}

#[test]
fn polynomials_are_integrated_exactly() {
    // Given degree <= 2 on uneven grids (also the odd-interval last formula), and degree 3 on
    // even spacing with an even number of intervals, Simpson equals the exact integral.
    let polys = rows("poly");
    assert_eq!(polys.len(), 20);
    for r in polys {
        let (x, y) = (list(r[2]), list(r[3]));
        close(simpson_x(&x, &y).unwrap(), num(r[4]), num(r[5]), r[1]);
        let mut out = vec![0.0; x.len()];
        cumulative_simpson_x(&x, &y, &mut out).unwrap();
        if !r[1].ends_with("_d3") {
            close(out[x.len() - 1], num(r[4]), num(r[5]), r[1]);
        }
    }
}

#[test]
fn peak_areas_match_and_ignore_an_added_line() {
    let peaks = rows("peak");
    assert_eq!(peaks.len(), 10);
    for r in peaks {
        let (x, y, uy) = (list(r[2]), list(r[3]), list(r[4]));
        let (i_s, i_e, nb): (usize, usize, usize) = (
            r[5].parse().unwrap(),
            r[6].parse().unwrap(),
            r[7].parse().unwrap(),
        );
        let (area, u) = peak_area_with_baseline(&x, &y, &uy, i_s, i_e, nb).unwrap();
        close(area, num(r[8]), num(r[9]), r[1]);
        close(u, num(r[10]), num(r[10]), r[1]);
        // Given y + a + b x, when the area is computed again, then it does not change.
        let y2: Vec<f64> = x
            .iter()
            .zip(&y)
            .map(|(xv, yv)| yv + 0.75 - 0.5 * xv)
            .collect();
        let (area2, u2) = peak_area_with_baseline(&x, &y2, &uy, i_s, i_e, nb).unwrap();
        close(area2, area, num(r[9]) + 1.0, "line invariance");
        assert_eq!(u2, u, "the uncertainty does not depend on y");
    }
}

#[test]
fn weights_between_match_the_reference() {
    let rs = rows("between");
    assert_eq!(rs.len(), 10);
    for r in rs {
        let x = list(r[2]);
        let want = list(r[5]);
        let mut w = vec![0.0; x.len()];
        weights_between(&x, num(r[3]), num(r[4]), &mut w).unwrap();
        close_vec(&w, &want, max_abs(&want), r[1]);
    }
}

#[test]
fn running_integral_of_equal_spacing() {
    let mut out = [9.0; 4];
    cumulative_trapezoid(&[0.0, 1.0, 2.0, 3.0], 0.5, &mut out).unwrap();
    assert_eq!(out, [0.0, 0.25, 1.0, 2.25]);
    let mut one = [1.0];
    cumulative_trapezoid(&[5.0], 1.0, &mut one).unwrap();
    assert_eq!(one, [0.0]);
}

#[test]
fn common_and_covariance_uncertainty_hand_cases() {
    // Full correlation: V = s^2 J gives u = s |sum w|; independent samples give sqrt(sum w^2 u^2).
    let w = [0.5, 1.5, 1.0];
    let y = [1.0, 2.0, 4.0];
    let v = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
    let (i, u) = integral_u_cov(&w, &y, &v).unwrap();
    assert_eq!(i, 7.5);
    close(u, 3.0, 1.0, "full correlation");
    let (_, u2) = integral_u_with_common(&w, &y, &[0.0; 3], 1.0).unwrap();
    close(u2, 3.0, 1.0, "common");
}

#[test]
fn invalid_inputs_give_errors() {
    let x = [0.0, 1.0, 3.0];
    let y = [1.0, 2.0, 4.0];
    let u = [0.1; 3];
    let mut w = [0.0; 3];
    let mut short = [0.0; 2];
    // x not strictly rising, too short, not finite
    assert!(is_invalid(weights_trapezoid_x(&[0.0, 1.0, 1.0], &mut w)));
    assert!(is_invalid(weights_trapezoid_x(&[0.0, 2.0, 1.0], &mut w)));
    assert!(is_invalid(weights_trapezoid_x(&[0.0], &mut [0.0])));
    assert!(is_invalid(weights_simpson_x(&[0.0, f64::NAN, 2.0], &mut w)));
    // different lengths
    assert!(is_invalid(weights_trapezoid_x(&x, &mut short)));
    assert!(is_invalid(weights_simpson_x(&x, &mut short)));
    assert!(is_invalid(cumulative_trapezoid_x(&x, &y[..2], &mut w)));
    assert!(is_invalid(cumulative_trapezoid_x(&x, &y, &mut short)));
    assert!(is_invalid(cumulative_trapezoid(&y, 1.0, &mut short)));
    assert!(is_invalid(cumulative_trapezoid(&y, f64::INFINITY, &mut w)));
    assert!(is_invalid(cumulative_simpson_x(&x, &y, &mut short)));
    assert!(is_invalid(simpson_x(&x, &y[..2])));
    assert!(is_invalid(simpson_x(&x[..1], &y[..1])));
    assert!(is_invalid(simpson_x(&x, &[1.0, f64::NAN, 2.0])));
    assert!(is_invalid(trapezoid_x_u(&x, &y, &u[..2])));
    assert!(is_invalid(simpson_x_u(&x, &y, &u, &mut short)));
}

#[test]
fn invalid_uncertainties_give_errors() {
    let x = [0.0, 1.0, 3.0];
    let y = [1.0, 2.0, 4.0];
    let u = [0.1; 3];
    let mut w = [0.0; 3];
    assert!(is_invalid(trapezoid_x_u(&x, &y, &[0.1, -0.1, 0.1])));
    assert!(is_invalid(simpson_x_u(&x, &y, &[0.1, -0.1, 0.1], &mut w)));
    assert!(is_invalid(trapezoid_xy_u(&x, &[0.1, -0.1, 0.1], &y, &u)));
    assert!(is_invalid(trapezoid_xy_u(&x, &u, &y, &[0.1, -0.1, 0.1])));
    assert!(is_invalid(trapezoid_xy_u(&x, &u[..2], &y, &u)));
    assert!(is_invalid(integral_u_with_common(&w, &y, &u, -1.0)));
    assert!(is_invalid(integral_u_with_common(
        &w,
        &y,
        &[0.1, -0.1, 0.1],
        0.0
    )));
    assert!(is_invalid(integral_u_with_common(&w, &y[..2], &u, 0.0)));
    // covariance: wrong size, negative diagonal, not positive semidefinite
    assert!(is_invalid(integral_u_cov(&w, &y, &[1.0; 8])));
    let neg_diag = [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    assert!(is_invalid(integral_u_cov(&w, &y, &neg_diag)));
    let ones = [1.0; 3];
    let not_psd = [1.0, 2.0, 0.0, 2.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    assert!(is_invalid(integral_u_cov(
        &[1.0, -1.0, 0.0],
        &ones,
        &not_psd
    )));
}

#[test]
fn invalid_limits_give_errors() {
    let x = [0.0, 1.0, 3.0];
    let mut w = [0.0; 3];
    let mut short = [0.0; 2];
    assert!(is_invalid(weights_between(&x, -0.5, 2.0, &mut w)));
    assert!(is_invalid(weights_between(&x, 0.5, 3.5, &mut w)));
    assert!(is_invalid(weights_between(&x, 2.0, 2.0, &mut w)));
    assert!(is_invalid(weights_between(&x, 2.0, 1.0, &mut w)));
    assert!(is_invalid(weights_between(&x, f64::NAN, 1.0, &mut w)));
    assert!(is_invalid(weights_between(&x, 0.5, 2.0, &mut short)));
}

#[test]
fn invalid_peak_arguments_give_errors() {
    let px = [0.0, 1.0, 2.0, 3.0, 4.0];
    let py = [1.0; 5];
    let pu = [0.1; 5];
    assert!(is_invalid(peak_area_with_baseline(&px, &py, &pu, 2, 2, 1)));
    assert!(is_invalid(peak_area_with_baseline(&px, &py, &pu, 3, 2, 1)));
    assert!(is_invalid(peak_area_with_baseline(&px, &py, &pu, 1, 5, 1)));
    assert!(is_invalid(peak_area_with_baseline(&px, &py, &pu, 1, 3, 0)));
    assert!(is_invalid(peak_area_with_baseline(&px, &py, &pu, 1, 3, 3)));
    assert!(is_invalid(peak_area_with_baseline(&px, &py, &pu, 1, 4, 2)));
    assert!(is_invalid(peak_area_with_baseline(
        &px,
        &py,
        &[0.1, 0.1, -0.1, 0.1, 0.1],
        1,
        3,
        1
    )));
    assert!(is_invalid(peak_area_with_baseline(
        &px,
        &py,
        &pu[..4],
        1,
        3,
        1
    )));
}

#[test]
fn single_precision_works() {
    let x = [0.0_f32, 1.0, 3.0];
    let (i, u) = trapezoid_x_u(&x, &[1.0, 2.0, 4.0], &[0.1; 3]).unwrap();
    assert_eq!(i, 7.5);
    assert!((u - 0.187_082_87).abs() < 1e-6);
    assert_eq!(simpson_x(&x, &[0.0, 1.0, 9.0]).unwrap(), 9.0);
}
