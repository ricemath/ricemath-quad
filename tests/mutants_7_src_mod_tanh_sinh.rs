//! Observable contracts that pin the mutants listed in
//! `docs/mutants/7-src-mod-tanh-sinh.md`: the budget stop of `exp_sinh`, the
//! full-workspace stop of `qags`, and the compaction of a full epsilon table.
use ricemath_quad::extrapolation::EpsilonTable;
use ricemath_quad::{Options, Status, Workspace, exp_sinh, qags};

#[test]
fn exp_sinh_budget_stop_reports_the_largest_error() {
    // Given a budget of one call, the first level does not fit, so no call is
    // made and the error estimate stays at its "unknown" value.
    let mut options = Options::default();
    options.max_evaluations = 1;
    for (a, b) in [(0.0, f64::INFINITY), (f64::NEG_INFINITY, 0.0)] {
        let r = exp_sinh(|_: f64| panic!("called"), a, b, &options).unwrap();
        assert_eq!(r.status, Status::EvaluationLimit);
        assert_eq!(r.abserr.to_bits(), f64::MAX.to_bits());
        assert_eq!(r.value.to_bits(), 0.0_f64.to_bits());
        assert_eq!((r.evaluations, r.steps), (0, 0));
        assert!(!r.is_converged());
    }
}

#[test]
fn qags_with_a_full_workspace_returns_a_result() {
    // Given an oscillating integrand that needs many subintervals, when the
    // workspace has room for only a few, then qags stops at the subdivision
    // limit with a result, and never writes past the end of the workspace.
    for n in 0..3 {
        let f = |x: f64| (50.0 * x + f64::from(n)).sin();
        let r = qags(
            f,
            0.0,
            3.0,
            &Options::default(),
            &mut Workspace::<f64, 3>::new(),
        )
        .expect("a full workspace is a status, not an error");
        assert_eq!(r.status, Status::SubdivisionLimit);
        let r = qags(
            f,
            0.0,
            3.0,
            &Options::default(),
            &mut Workspace::<f64, 8>::new(),
        )
        .expect("a full workspace is a status, not an error");
        assert_ne!(r.status, Status::Converged);
    }
}

#[test]
fn epsilon_table_keeps_extrapolating_when_the_table_is_full() {
    // Given a chaotic sequence (logistic map, r = 3.9) that never converges,
    // the table fills to its limit of 50 terms and is compacted. Every
    // estimate after the third term has a finite error from the last three
    // results; an out-of-range compaction would give the "unknown" error.
    for seed in [0.1, 0.2, 0.3, 0.7] {
        let mut table = EpsilonTable::<f64>::new();
        let mut x: f64 = seed;
        for k in 1..=120 {
            x = 3.9 * x * (1.0 - x);
            let e = table.push(x);
            if k > 3 {
                assert!(e.abserr < f64::MAX, "seed {seed} term {k}: {e:?}");
            }
        }
    }
}
