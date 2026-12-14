//! Observable boundaries for double exponential and breakpoint integration.
use ricemath_quad::{Error, Options, Status, Workspace, qags::qagp, sinh_sinh, tanh_sinh};

#[test]
fn whole_line_zero_obeys_the_complete_first_level_budget() {
    // Given zero on the whole line, when a complete level fits, then both sides
    // are counted and convergence requires two completed levels.
    let mut options = Options::<f64>::default();
    options.epsabs = 1e-12;
    options.epsrel = 0.0;
    let complete = sinh_sinh(|_| 0.0, &options).unwrap();
    assert_eq!(complete.status, Status::Converged);
    assert_eq!(complete.steps, 2);
    options.max_evaluations = 1;
    let empty = sinh_sinh(|_| panic!("unexpected callback"), &options).unwrap();
    assert_eq!((empty.evaluations, empty.steps), (0, 0));
    // Preflight counts representable nodes before tail stopping; the required
    // budget can exceed the calls made for an identically zero function.
    let first_budget = (1..128)
        .find(|&budget| {
            options.max_evaluations = budget;
            sinh_sinh(|_| 0.0, &options).unwrap().steps == 1
        })
        .unwrap();
    let complete_budget = (first_budget..128)
        .find(|&budget| {
            options.max_evaluations = budget;
            sinh_sinh(|_| 0.0, &options).unwrap().steps == 2
        })
        .unwrap();
    assert_eq!((first_budget, complete_budget), (13, 17));
    options.max_evaluations = first_budget;
    let partial = sinh_sinh(|_| 0.0, &options).unwrap();
    assert_eq!(partial.status, Status::EvaluationLimit);
    assert_eq!(partial.steps, 1);
    assert_eq!(partial.evaluations, 3);
    options.max_evaluations = complete_budget;
    assert_eq!(sinh_sinh(|_| 0.0, &options).unwrap(), complete);
}

#[test]
fn adjacent_limits_never_spend_calls_on_an_endpoint() {
    // Given adjacent floats, when the midpoint rounds to an endpoint, then
    // even a one-call budget suffices for two empty levels.
    for lo in [1.0_f64, -1.0] {
        let hi = f64::from_bits(if lo.is_sign_positive() {
            lo.to_bits() + 1
        } else {
            lo.to_bits() - 1
        });
        let mut options = Options::default();
        options.max_evaluations = 1;
        for (a, b) in [(lo, hi), (hi, lo)] {
            let result = tanh_sinh(|_| panic!("unexpected callback"), a, b, &options).unwrap();
            assert_eq!(result.status, Status::Converged);
            assert_eq!((result.evaluations, result.steps), (0, 2));
            assert_eq!(result.value.abs().to_bits(), 0.0_f64.to_bits());
        }
    }
}

#[test]
fn equal_limits_reject_breakpoints_without_calling_the_integrand() {
    // Given equal limits, when any breakpoint is supplied, then input fails
    // before evaluating the callback, in either floating precision.
    for point in [-1.0, 0.0, 1.0] {
        assert!(matches!(
            qagp(
                |_: f64| panic!("unexpected callback"),
                0.0,
                0.0,
                &[point],
                &Options::default(),
                &mut Workspace::<_, 4>::new()
            ),
            Err(Error::InvalidInput { reason: "points" })
        ));
    }
}

#[test]
fn finite_linear_area_and_reversal_preserve_work() {
    // Given an affine integrand, when limits reverse, then its exact area
    // changes sign while error, callback count and completed levels agree.
    let options = Options::<f64>::default();
    let forward = tanh_sinh(|x| x, 1.0, 3.0, &options).unwrap();
    let reverse = tanh_sinh(|x| x, 3.0, 1.0, &options).unwrap();
    assert_eq!(forward.status, Status::Converged);
    assert!((forward.value - 4.0).abs() <= options.tolerance(4.0));
    assert_eq!(reverse.value.to_bits(), (-forward.value).to_bits());
    assert_eq!(reverse.abserr.to_bits(), forward.abserr.to_bits());
    assert_eq!(reverse.evaluations, forward.evaluations);
    assert_eq!(reverse.steps, forward.steps);
}

#[test]
fn half_line_budget_stop_reports_no_completed_work() {
    // Given a budget too small for one level, when either infinite direction
    // is requested, then no callback runs and the error remains unknown.
    let mut options = Options::<f64>::default();
    options.max_evaluations = 1;
    for (a, b) in [
        (0.0, f64::INFINITY),
        (f64::INFINITY, 0.0),
        (f64::NEG_INFINITY, 0.0),
        (0.0, f64::NEG_INFINITY),
    ] {
        let result =
            ricemath_quad::exp_sinh(|_| panic!("unexpected callback"), a, b, &options).unwrap();
        assert_eq!(result.value.to_bits(), 0.0_f64.to_bits());
        assert_eq!(result.abserr, f64::MAX);
        assert_eq!(result.status, Status::EvaluationLimit);
        assert_eq!((result.evaluations, result.steps), (0, 0));
    }
}
