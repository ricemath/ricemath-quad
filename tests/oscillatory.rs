//! Reference rows and API checks for `ooura_sin`, `ooura_cos`, `filon_sin` and `filon_cos`.
//! The reference values are in `tests/fixtures/oscillatory.tsv`, made by
//! `tools/oracle/gen_oscillatory.py` (mpmath, 60 digits; no crate code).

use ricemath_quad::filon::{filon_cos, filon_sin};
use ricemath_quad::ooura::{ooura_cos, ooura_sin};
use ricemath_quad::{Error, Options, Status};
#[path = "common/oscillatory.rs"]
mod osc;

use osc::options;

#[test]
fn rows_match_mpmath() {
    // Given the mpmath rows, when each rule runs, then it converges within the documented tolerance.
    for (name, least) in [
        ("ooura_sin", 14),
        ("ooura_cos", 7),
        ("filon_sin", 20),
        ("filon_cos", 25),
    ] {
        let cases = osc::cases(name);
        let worst = cases.iter().map(osc::Case::ratio).fold(0.0, f64::max);
        println!(
            "{name}: {} rows, worst error / tolerance {worst:e}",
            cases.len()
        );
        assert!(cases.len() >= least, "{name}: {} rows", cases.len());
        for c in &cases {
            assert!(
                c.converged && c.ratio() <= 1.0,
                "{name} {}: {} vs {}",
                c.label,
                c.value,
                c.o
            );
        }
    }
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
