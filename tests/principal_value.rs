//! Replay of the independent mpmath rows for the principal value (route O) and property checks.
use ricemath_quad::principal_value::{cauchy_pv, cauchy_pv_infinite};
use ricemath_quad::{Error, Options, Status, Workspace};

fn integrand(kind: &str, n: i32, x: f64) -> f64 {
    match kind {
        "const" => 1.0,
        "pow" => x.powi(n),
        "exp" => x.exp(),
        _ => 1.0 / (1.0 + x * x),
    }
}

#[test]
fn rows_agree_with_the_oracle_and_the_error_estimate_is_honest() {
    let data = include_str!("fixtures/principal_value.tsv");
    let (mut valid, mut invalid) = (0, 0);
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let p: Vec<&str> = line.split('\t').collect();
        let n: i32 = p[2].parse().unwrap();
        let num = |i: usize| p[i].parse::<f64>().unwrap();
        let (a, b, c, o) = (num(3), num(4), num(5), num(6));
        let mut opt = Options::<f64>::default();
        opt.epsabs = num(7);
        opt.epsrel = num(8);
        let mut work = Workspace::<f64, 200>::new();
        let f = |x: f64| integrand(p[1], n, x);
        let r = if p[0] == "cpv" {
            cauchy_pv(f, a, b, c, &opt, &mut work)
        } else {
            cauchy_pv_infinite(f, c, &opt, &mut work)
        };
        if p[9] == "invalid" {
            assert!(matches!(r, Err(Error::InvalidInput { .. })), "{line}");
            invalid += 1;
            continue;
        }
        let r = r.unwrap();
        let err = (r.value - o).abs();
        assert_eq!(r.status, Status::Converged, "{line}");
        assert!(
            err <= 4.0 * opt.tolerance(o) + 1e-12 * o.abs().max(1.0),
            "{line}: err {err}"
        );
        assert!(
            r.abserr >= err,
            "{line}: abserr {} below error {err}",
            r.abserr
        );
        assert!(r.evaluations > 0, "{line}");
        valid += 1;
    }
    assert!(valid >= 30, "{valid} valid rows");
    assert_eq!(invalid, 5);
}

#[test]
fn limited_arguments_give_errors() {
    let opt = Options::<f64>::default();
    let mut w = Workspace::<f64, 50>::new();
    let one = |_x: f64| 1.0;
    for (a, b, c) in [
        (0.0, 1.0, 0.0),
        (0.0, 1.0, 1.0),
        (1.0, 0.0, 0.5),
        (0.0, 1.0, f64::NAN),
        (0.0, f64::INFINITY, 0.5),
        (f64::NAN, 1.0, 0.5),
    ] {
        assert!(matches!(
            cauchy_pv(one, a, b, c, &opt, &mut w),
            Err(Error::InvalidInput { .. })
        ));
    }
    let mut bad = opt;
    bad.epsabs = -1.0;
    assert!(cauchy_pv(one, 0.0, 1.0, 0.5, &bad, &mut w).is_err());
    assert!(cauchy_pv_infinite(one, f64::INFINITY, &opt, &mut w).is_err());
    assert!(cauchy_pv_infinite(one, 0.0, &bad, &mut w).is_err());
    assert!(matches!(
        cauchy_pv(|_x: f64| f64::NAN, 0.0, 1.0, 0.5, &opt, &mut w),
        Err(Error::NonFiniteValue { .. })
    ));
}

#[test]
fn constant_integrand_gives_the_log_and_the_midpoint_is_zero() {
    let opt = Options::<f64>::default();
    let mut w = Workspace::<f64, 50>::new();
    let r = cauchy_pv(|_x| 1.0, 0.0, 1.0, 0.5, &opt, &mut w).unwrap();
    assert!(r.value.abs() < 1e-12);
    let r = cauchy_pv(|_x| 1.0, 0.0, 4.0, 1.0, &opt, &mut w).unwrap();
    assert!((r.value - 3.0_f64.ln()).abs() < 1e-8);
}

#[test]
fn f32_works() {
    let opt = Options::<f32>::default();
    let mut w = Workspace::<f32, 50>::new();
    let r = cauchy_pv(|_x: f32| 1.0, 0.0, 1.0, 0.25, &opt, &mut w).unwrap();
    assert!((r.value - 3.0_f32.ln()).abs() < 1e-3);
}

#[test]
fn evaluation_budget_is_respected() {
    let mut opt = Options::<f64>::default();
    opt.max_evaluations = 40;
    let mut w = Workspace::<f64, 50>::new();
    let mut calls = 0_u32;
    let r = cauchy_pv(
        |x: f64| {
            calls += 1;
            x.exp()
        },
        0.0,
        1.0,
        0.3,
        &opt,
        &mut w,
    )
    .unwrap();
    assert!(calls <= 40, "{calls}");
    assert_eq!(r.evaluations, calls);
}
