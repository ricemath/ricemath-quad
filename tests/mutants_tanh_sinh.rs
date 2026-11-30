//! Observable boundary contracts for finite-range double exponential integration.
use ricemath_quad::{Error, Options, Status, tanh_sinh::tanh_sinh};

#[test]
fn rounded_endpoints_are_never_called_or_charged() {
    for lo in [-1e300_f64, -1.0, 0.0, 1e-300, 1.0, 1e300] {
        for ulps in [1_u64, 2, 3, 4, 16, 1024, 1 << 26, 1 << 28] {
            let hi = f64::from_bits(if lo < 0.0 {
                lo.to_bits() - ulps
            } else {
                lo.to_bits() + ulps
            });
            let full = tanh_sinh(
                |x| {
                    assert!(x > lo && x < hi);
                    0.0
                },
                lo,
                hi,
                &Options::default(),
            )
            .unwrap();
            let mut options = Options::default();
            options.max_evaluations = full.evaluations.saturating_sub(1).max(1);
            let partial = tanh_sinh(|_| 0.0, lo, hi, &options).unwrap();
            for budget in [
                1,
                3,
                7,
                32,
                256,
                full.evaluations.max(1),
                partial.evaluations.max(1),
            ] {
                let mut options = Options::default();
                options.max_evaluations = budget;
                let mut calls = 0;
                let result = tanh_sinh(
                    |x| {
                        assert!(x > lo && x < hi, "endpoint: {lo:e} {hi:e} {x:e}");
                        calls += 1;
                        assert!(calls <= budget);
                        0.0
                    },
                    lo,
                    hi,
                    &options,
                )
                .unwrap();
                assert_eq!(result.evaluations, calls);
                if budget >= full.evaluations {
                    assert_eq!(result, full);
                } else if budget >= partial.evaluations {
                    assert_eq!(result, partial);
                }
                assert!(calls <= budget);
                assert_eq!(result.value.to_bits(), 0.0_f64.to_bits());
                if result.status == Status::Converged {
                    assert_eq!(result.abserr.to_bits(), 0.0_f64.to_bits());
                    assert_eq!(result.steps, 2);
                }
            }
        }
    }
}

#[test]
fn zero_integrand_has_exact_budget_and_level_contract() {
    for (a, b) in [(0.0, 1.0), (1.0, 2.0), (-2.0, -1.0)] {
        let mut options = Options::<f64>::default();
        let full = tanh_sinh(|_| 0.0, a, b, &options).unwrap();
        assert_eq!(full.value.to_bits(), 0.0_f64.to_bits());
        assert_eq!(full.abserr.to_bits(), 0.0_f64.to_bits());
        assert_eq!(full.status, Status::Converged);
        assert_eq!(full.steps, 2);
        options.max_evaluations = full.evaluations;
        assert_eq!(tanh_sinh(|_| 0.0, a, b, &options).unwrap(), full);
        options.max_evaluations -= 1;
        let partial = tanh_sinh(|_| 0.0, a, b, &options).unwrap();
        assert_eq!(partial.status, Status::EvaluationLimit);
        assert_eq!(partial.steps, 1);
        assert_eq!(partial.abserr, f64::MAX);
        assert_eq!(partial.value.to_bits(), 0.0_f64.to_bits());
        options.max_evaluations = partial.evaluations;
        assert_eq!(tanh_sinh(|_| 0.0, a, b, &options).unwrap(), partial);
    }
}

#[test]
fn singular_tails_reverse_without_changing_error_or_work() {
    for right in [false, true] {
        let mut options = Options::<f64>::default();
        options.epsabs = 1e-12;
        options.epsrel = 1e-10;
        let f = |x: f64| 1.0 / libm::sqrt(if right { 2.0 - x } else { x - 1.0 });
        let forward = tanh_sinh(f, 1.0, 2.0, &options).unwrap();
        let reverse = tanh_sinh(f, 2.0, 1.0, &options).unwrap();
        assert_eq!(forward.evaluations, 51);
        assert_eq!(forward.steps, 4);
        assert!((forward.value - 2.0).abs() < 1e-10);
        assert!(forward.abserr <= options.tolerance(forward.value));
        assert_eq!(reverse.value.to_bits(), (-forward.value).to_bits());
        assert_eq!(reverse.abserr.to_bits(), forward.abserr.to_bits());
        assert_eq!(reverse.evaluations, forward.evaluations);
        assert_eq!(reverse.steps, forward.steps);
        assert_eq!(reverse.status, Status::Converged);
    }
}

#[test]
fn strict_tolerance_stops_at_completed_level() {
    let mut options = Options::<f64>::default();
    options.epsabs = f64::MIN_POSITIVE;
    options.epsrel = 0.0;
    options.max_evaluations = 256;
    let mut calls = 0;
    let result = tanh_sinh(
        |x| {
            calls += 1;
            libm::sin(123.0 * x)
        },
        1.0,
        2.0,
        &options,
    )
    .unwrap();
    assert_eq!(result.status, Status::EvaluationLimit);
    assert_eq!(result.evaluations, calls);
    assert!(result.steps > 1);
    assert!(result.abserr > options.epsabs);
    options.max_evaluations = calls;
    assert_eq!(
        tanh_sinh(|x| libm::sin(123.0 * x), 1.0, 2.0, &options).unwrap(),
        result
    );
}

#[test]
fn nonfinite_anchor_reports_exact_argument_and_value() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut called = None;
        let result = tanh_sinh(
            |x| {
                called = Some(x);
                bad
            },
            1.0,
            2.0,
            &Options::default(),
        );
        match result {
            Err(Error::NonFiniteValue { x, value }) => {
                assert_eq!(Some(x), called);
                assert_eq!(value.to_bits(), bad.to_bits());
            }
            other => panic!("unexpected result: {other:?}"),
        }
    }
}

#[test]
fn single_precision_rounded_anchors_stay_inside() {
    for lo in [-1.0_f32, 0.0, 1.0] {
        for ulps in [1_u32, 2, 3, 16, 2047, 2048, 2049, 4095, 4096, 4097, 8192] {
            let hi = f32::from_bits(if lo < 0.0 {
                lo.to_bits() - ulps
            } else {
                lo.to_bits() + ulps
            });
            let full = tanh_sinh(
                |x| {
                    assert!(x > lo && x < hi);
                    0.0
                },
                lo,
                hi,
                &Options::default(),
            )
            .unwrap();
            let mut options = Options::default();
            options.max_evaluations = full.evaluations.saturating_sub(1).max(1);
            let partial = tanh_sinh(|_| 0.0, lo, hi, &options).unwrap();
            for budget in [
                1,
                3,
                7,
                32,
                256,
                full.evaluations.max(1),
                partial.evaluations.max(1),
            ] {
                let mut options = Options::default();
                options.max_evaluations = budget;
                let mut calls = 0;
                let result = tanh_sinh(
                    |x| {
                        assert!(x > lo && x < hi);
                        calls += 1;
                        assert!(calls <= budget);
                        0.0
                    },
                    lo,
                    hi,
                    &options,
                )
                .unwrap();
                assert_eq!(result.evaluations, calls);
                if budget >= full.evaluations {
                    assert_eq!(result, full);
                } else if budget >= partial.evaluations {
                    assert_eq!(result, partial);
                }
                assert_eq!(result.value.to_bits(), 0.0_f32.to_bits());
                assert!(calls <= budget);
            }
        }
    }
}

#[test]
fn nonfinite_second_anchor_is_reported() {
    let anchor = 1.0 + 1.0 / ((1_u64 << 26) as f64);
    assert_eq!(
        tanh_sinh(
            |x| if x == anchor { f64::INFINITY } else { 0.0 },
            1.0,
            2.0,
            &Options::default()
        ),
        Err(Error::NonFiniteValue {
            x: anchor,
            value: f64::INFINITY
        })
    );
}
