//! Boundary contracts for the listed double exponential and dispatch mutants.
use ricemath_quad::{EpsilonTable, Options, Status, sinh_sinh};

#[test]
fn whole_line_single_precision_preflight_matches_completed_levels() {
    // Given nonvanishing transformed tails, when a level first fits the budget,
    // then every counted node is called exactly once, including odd refinement nodes.
    let mut previous_steps = 0;
    let mut transitions = 0;
    for budget in 1..=256 {
        let mut options = Options::<f32>::default();
        options.max_evaluations = budget;
        let mut calls = 0;
        let result = sinh_sinh(
            |x: f32| {
                calls += 1;
                assert!(calls <= budget);
                1.0 / (1.0 + x.abs())
            },
            &options,
        )
        .unwrap();
        assert_eq!(result.status, Status::EvaluationLimit);
        assert_eq!(result.evaluations, calls);
        if result.steps > previous_steps {
            assert_eq!(result.evaluations, budget, "{result:?}");
            transitions += 1;
        }
        previous_steps = result.steps;
    }
    assert!(transitions >= 3);
}

#[test]
fn converged_diagonal_error_is_the_public_roundoff_floor() {
    // Given three adjacent values, when the diagonal converges, then the public
    // error remains at the roundoff floor, even near the normal/subnormal boundary.
    for exponent in [-1022, -1000, -10, 0, 500, 1000] {
        let value = libm::scalbn(1.0, exponent);
        let mut table = EpsilonTable::new();
        table.push(f64::from_bits(value.to_bits() - 1));
        table.push(value);
        let last = f64::from_bits(value.to_bits() + 1);
        let result = table.push(last);
        assert_eq!(result.value.to_bits(), last.to_bits());
        assert_eq!(
            result.abserr.to_bits(),
            (5.0 * f64::EPSILON * last).to_bits()
        );
        assert_eq!(table.len(), 1);
    }
}

#[cfg(all(feature = "simd", feature = "std"))]
#[test]
fn dispatch_override_is_checked_in_a_fresh_process() {
    // Given a fresh process, when the scalar override is set, then the cached
    // dispatch reports scalar even on a CPU that supports vector instructions.
    const CHILD: &str = "RICEMATH_QUAD_MUTANTS_11_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let expected = if std::env::var("RICEMATH_QUAD_BATCH_KERNEL").unwrap() == "scalar" {
            "scalar"
        } else {
            expected_kernel()
        };
        for _ in 0..2 {
            assert_eq!(ricemath_quad::batch::batch_kernel(), expected);
        }
        return;
    }
    for requested in ["scalar", "auto"] {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "dispatch_override_is_checked_in_a_fresh_process"])
            .env(CHILD, "1")
            .env("RICEMATH_QUAD_BATCH_KERNEL", requested)
            .status()
            .unwrap();
        assert!(status.success(), "override {requested}");
    }
}

#[cfg(all(feature = "simd", feature = "std"))]
fn expected_kernel() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    if std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") {
        return "x86-64-v3 avx2";
    }
    if cfg!(all(target_arch = "aarch64", target_feature = "neon")) {
        "aarch64 neon"
    } else {
        "scalar"
    }
}
