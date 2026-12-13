//! Boundary contracts for the double exponential and adaptive rules.
use ricemath_quad::{Options, Status, Workspace, exp_sinh, qags::qagp, sinh_sinh, tanh_sinh};

#[test]
fn sinh_preflight_requires_both_complete_representable_tails() {
    // Given a zero integrand, when the first grid cannot fit, no callback runs.
    // The first grid has the centre and six representable nodes on either side.
    let mut options = Options::<f64>::default();
    for budget in [11, 12, 13, 16, 17] {
        options.max_evaluations = budget;
        let mut calls = 0;
        let result = sinh_sinh(
            |_| {
                calls += 1;
                0.0
            },
            &options,
        )
        .unwrap();
        assert_eq!(result.evaluations, calls);
        assert_eq!(
            result.status,
            if budget == 17 {
                Status::Converged
            } else {
                Status::EvaluationLimit
            }
        );
        assert_eq!(result.value.to_bits(), 0.0_f64.to_bits());
        assert_eq!(
            result.steps,
            u32::from(budget >= 13) + u32::from(budget == 17)
        );
        assert_eq!(
            calls,
            if budget == 17 {
                5
            } else if budget >= 13 {
                3
            } else {
                0
            }
        );
    }
}

#[test]
fn reversed_tanh_has_the_same_error_at_an_exact_tolerance() {
    // Given the completed-level error, when tolerance equals it, that level converges.
    let mut options = Options::<f64>::default();
    options.epsabs = f64::MIN_POSITIVE;
    options.epsrel = 0.0;
    options.max_evaluations = 40;
    let partial = tanh_sinh(|x| x * x, 3.0, 1.0, &options).unwrap();
    assert_eq!(partial.status, Status::EvaluationLimit);
    assert!(partial.steps > 1 && partial.abserr < f64::MAX);
    options.epsabs = partial.abserr;
    let result = tanh_sinh(|x| x * x, 3.0, 1.0, &options).unwrap();
    assert_eq!(result.status, Status::Converged);
    assert_eq!(result.value.to_bits(), partial.value.to_bits());
    assert_eq!(result.abserr.to_bits(), partial.abserr.to_bits());
    assert_eq!(result.evaluations, partial.evaluations);
    assert_eq!(result.steps, partial.steps);
}

#[test]
fn equal_qagp_limits_accept_only_the_empty_partition() {
    // Given equal bounds, when interior points are supplied, reject before calling f.
    let options = Options::<f64>::default();
    for points in [&[][..], &[1.0][..]] {
        let result = qagp(
            |_| panic!("equal limits must not call f"),
            1.0,
            1.0,
            points,
            &options,
            &mut Workspace::<_, 4>::new(),
        );
        if points.is_empty() {
            let result = result.unwrap();
            assert_eq!(
                (result.value, result.evaluations, result.steps),
                (0.0, 0, 0)
            );
        } else {
            assert!(result.is_err());
        }
    }
}

#[test]
fn insufficient_exp_budget_reports_unknown_error_without_callbacks() {
    // Given no completed grid, when preflight exhausts the budget, error stays unknown.
    let mut options = Options::<f64>::default();
    options.max_evaluations = 1;
    let result = exp_sinh(
        |_| panic!("incomplete grid must not call f"),
        0.0,
        f64::INFINITY,
        &options,
    )
    .unwrap();
    assert_eq!(result.status, Status::EvaluationLimit);
    assert_eq!(result.abserr, f64::MAX);
    assert_eq!(
        (result.value, result.evaluations, result.steps),
        (0.0, 0, 0)
    );
}
