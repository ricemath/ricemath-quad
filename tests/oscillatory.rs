//! Reference rows and API checks for `ooura_sin`, `ooura_cos`, `filon_sin` and `filon_cos`.
//! The reference values are in `tests/fixtures/oscillatory.tsv`, made by
//! `tools/oracle/gen_oscillatory.py` (mpmath, 60 digits; no crate code).

use ricemath_quad::{Error, Options, Status, filon_cos, filon_sin, ooura_cos, ooura_sin};

const ROWS: &str = include_str!("fixtures/oscillatory.tsv");

fn options() -> Options<f64> {
    let mut o = Options::<f64>::default();
    o.epsabs = 1e-11;
    o.epsrel = 1e-11;
    o.max_evaluations = 200_000;
    o
}

fn f(family: &str, x: f64) -> f64 {
    match family {
        "inv_x" => 1.0 / x,
        "inv_sqrt_x" => 1.0 / libm::sqrt(x),
        "rational" => 1.0 / (1.0 + x * x),
        "poly_x" => x,
        "poly_quartic" => 1.0 - 2.0 * x + 3.0 * x * x + 0.5 * x * x * x * x,
        "exp" => libm::exp(x),
        other => panic!("unknown family {other}"),
    }
}

/// Maximum of |value - o| / max(1, |o|) over the rows of one group, and the row count.
fn run(half_line: bool) -> (f64, usize, Vec<String>) {
    let (mut worst, mut count, mut bad) = (0.0_f64, 0, Vec::new());
    for line in ROWS.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let (family, kind, w) = (c[0], c[1], c[2].parse::<f64>().unwrap());
        if (c[4] == "inf") != half_line {
            continue;
        }
        let o: f64 = c[5].parse().unwrap();
        let (a, b) = (
            c[3].parse::<f64>().unwrap(),
            c[4].parse::<f64>().unwrap_or(0.0),
        );
        let g = |x: f64| f(family, x);
        let r = match (half_line, kind) {
            (true, "sin") => ooura_sin(g, w, &options()),
            (true, _) => ooura_cos(g, w, &options()),
            (false, "sin") => filon_sin(g, a, b, w, &options()),
            (false, _) => filon_cos(g, a, b, w, &options()),
        }
        .unwrap();
        let err = (r.value - o).abs() / o.abs().max(1.0);
        if r.status != Status::Converged || err > 1e-8 {
            bad.push(format!(
                "{family} {kind} w={w}: value {} o {o} status {:?}",
                r.value, r.status
            ));
        }
        worst = worst.max(err);
        count += 1;
    }
    (worst, count, bad)
}

#[test]
fn half_line_rows_match_mpmath() {
    let (worst, count, bad) = run(true);
    println!("ooura worst relative error {worst:e} over {count} rows");
    assert!(count >= 20 && bad.is_empty(), "{bad:#?}");
}

#[test]
fn finite_rows_match_mpmath() {
    let (worst, count, bad) = run(false);
    println!("filon worst relative error {worst:e} over {count} rows");
    assert!(count >= 30 && bad.is_empty(), "{bad:#?}");
}

#[test]
fn issue_check_integrals() {
    let o = Options::<f64>::default();
    let half_pi = core::f64::consts::FRAC_PI_2;
    let r = ooura_sin(|x| 1.0 / x, 1.0, &o).unwrap();
    assert!((r.value - half_pi).abs() < 2e-8 && r.is_converged());
    let r = ooura_sin(|x| 1.0 / libm::sqrt(x), 1.0, &o).unwrap();
    assert!((r.value - libm::sqrt(half_pi)).abs() < 2e-8);
    let r = ooura_cos(|x| 1.0 / (1.0 + x * x), 1.0, &o).unwrap();
    assert!((r.value - half_pi / core::f64::consts::E).abs() < 2e-8);
}

#[test]
fn finite_w0_is_plain_integral_and_reversed_limits() {
    let o = options();
    let r = filon_cos(|x| x * x, 0.0, 3.0, 0.0, &o).unwrap();
    assert!((r.value - 9.0).abs() < 1e-12);
    let r = filon_cos(|x| x * x, 3.0, 0.0, 0.0, &o).unwrap();
    assert!((r.value + 9.0).abs() < 1e-12);
    let r = filon_sin(|x| x, 1.0, 1.0, 5.0, &o).unwrap();
    assert_eq!((r.value, r.evaluations), (0.0, 0));
}

#[test]
fn f32_runs() {
    let o = Options::<f32>::default();
    let r = ooura_sin(|x: f32| 1.0 / x, 1.0, &o).unwrap();
    assert!(
        (r.value - core::f32::consts::FRAC_PI_2).abs() < 1e-3,
        "{r:?}"
    );
    let r = filon_sin(|x: f32| x, 0.0, 1.0, 10.0, &o).unwrap();
    let exact = libm::sinf(10.0) / 100.0 - libm::cosf(10.0) / 10.0;
    assert!((r.value - exact).abs() < 1e-5, "{r:?}");
}

#[test]
fn invalid_inputs() {
    let o = options();
    let bad = |r: Result<_, Error<f64>>| matches!(r, Err(Error::InvalidInput { .. }));
    for w in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(bad(ooura_sin(|_| panic!("called"), w, &o)), "{w}");
        assert!(bad(ooura_cos(|_| panic!("called"), w, &o)), "{w}");
    }
    for (a, b, w) in [
        (f64::NAN, 1.0, 1.0),
        (0.0, f64::INFINITY, 1.0),
        (0.0, 1.0, f64::NAN),
    ] {
        assert!(bad(filon_sin(|_| panic!("called"), a, b, w, &o)));
        assert!(bad(filon_cos(|_| panic!("called"), a, b, w, &o)));
    }
    let mut zero = o;
    zero.max_evaluations = 0;
    assert!(bad(ooura_sin(|x| x, 1.0, &zero)));
    assert!(bad(filon_sin(|x| x, 0.0, 1.0, 1.0, &zero)));
    assert!(matches!(
        filon_sin(|_| f64::NAN, 0.0, 1.0, 1.0, &o),
        Err(Error::NonFiniteValue { .. })
    ));
    assert!(matches!(
        ooura_sin(|_| f64::INFINITY, 1.0, &o),
        Err(Error::NonFiniteValue { .. })
    ));
}

#[test]
fn evaluation_budget_is_kept() {
    let mut o = options();
    o.max_evaluations = 40;
    let mut n = 0_u32;
    let r = filon_sin(
        |x| {
            n += 1;
            libm::sqrt(x)
        },
        0.0,
        1.0,
        50.0,
        &o,
    )
    .unwrap();
    assert_eq!(r.status, Status::EvaluationLimit);
    assert_eq!(r.evaluations, n);
    assert!(n <= 40 && r.value.is_finite());
    let mut n = 0_u32;
    let mut o30 = options();
    o30.max_evaluations = 30;
    let r = ooura_sin(
        |x| {
            n += 1;
            1.0 / x
        },
        1.0,
        &o30,
    )
    .unwrap();
    assert_eq!(r.status, Status::EvaluationLimit);
    assert_eq!(r.evaluations, n);
    assert!(n <= 30);
}
