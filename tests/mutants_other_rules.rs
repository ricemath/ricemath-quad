//! Boundary and observable-state checks for mutation survivors.
use ricemath_quad::{Error, Integral, Options, Pair, Status, Workspace, gauss_kronrod};
use ricemath_quad::{adaptive_simpson::adaptive_simpson, exp_sinh::exp_sinh};
use ricemath_quad::{extrapolation::EpsilonTable, romberg::romberg};
use ricemath_quad::{sampled::simpson, sinh_sinh::sinh_sinh};

fn options(budget: u32) -> Options<f64> {
    let mut o = Options::default();
    o.epsabs = 1e-12;
    o.epsrel = 0.0;
    o.max_evaluations = budget;
    o
}

#[test]
fn minimum_budgets_and_partial_simpson_partition() {
    let r = adaptive_simpson(|_| 2.0, 0.0, 1.0, &options(3)).unwrap();
    assert_eq!((r.value, r.evaluations, r.steps), (2.0, 3, 0));
    assert!(!r.is_converged());
    let r = adaptive_simpson(|_| 2.0, 0.0, 1.0, &options(5)).unwrap();
    assert_eq!((r.value, r.evaluations, r.steps), (2.0, 5, 1));
    assert!(r.is_converged());
    let r = romberg(|_| 2.0, 0.0, 1.0, &options(2)).unwrap();
    assert_eq!((r.value, r.evaluations, r.steps), (2.0, 2, 1));
    // A quartic needs subdivision: the budget stops with a pending right panel.
    for budget in [5, 7, 9, 11] {
        let r = adaptive_simpson(|x: f64| x.powi(4), 0.0, 1.0, &options(budget)).unwrap();
        assert_eq!(r.status, Status::EvaluationLimit);
        assert_eq!(r.evaluations, budget);
        assert!((r.value - 0.2).abs() < 0.01, "{r:?}");
    }
}

#[test]
fn simpson_refinement_and_error_are_additive() {
    let mut o = options(10000);
    o.epsabs = 1.0 / 1048576.0;
    let full = adaptive_simpson(|x: f64| x.powi(4), 0.0, 1.0, &o).unwrap();
    o.epsabs *= 0.5;
    let left = adaptive_simpson(|x: f64| x.powi(4), 0.0, 0.5, &o).unwrap();
    let right = adaptive_simpson(|x: f64| x.powi(4), 0.5, 1.0, &o).unwrap();
    assert_eq!(full.steps, left.steps + right.steps);
    assert_eq!(full.abserr, left.abserr + right.abserr);
    assert!((full.value - 0.2).abs() < 1e-15);
    assert!(full.is_converged());
    assert!(full.abserr > 0.0 && full.abserr <= 2.0 * o.epsabs);
}

#[test]
fn even_sample_correction_preserves_quadratics() {
    for n in [4, 6, 8] {
        let y: Vec<f64> = (0..n).map(|i| f64::from(i).powi(2)).collect();
        let end = f64::from(n - 1);
        assert!((simpson(&y, 1.0).unwrap() - end.powi(3) / 3.0).abs() < 1e-12);
    }
}

#[test]
fn populated_workspace_and_all_statuses() {
    let mut w = Workspace::<f64, 4>::new();
    assert!(w.is_empty());
    ricemath_quad::qag::qag(|x| x, 0.0, 1.0, Pair::Gk15, &options(100), &mut w).unwrap();
    assert!(!w.is_empty());
    w.clear();
    assert!(w.is_empty());
    for status in [
        Status::Converged,
        Status::EvaluationLimit,
        Status::SubdivisionLimit,
        Status::Roundoff,
        Status::BadIntegrand,
        Status::NoConvergence,
        Status::Divergent,
    ] {
        let r = Integral {
            value: 0.0,
            abserr: 0.0,
            evaluations: 0,
            steps: 0,
            status,
        };
        assert_eq!(r.is_converged(), status == Status::Converged);
    }
}

#[test]
fn epsilon_known_limits_and_error_history() {
    for ratio in [0.5_f64, -0.5, 0.25] {
        let mut t = EpsilonTable::<f64>::new();
        assert!(t.is_empty());
        let mut term = 1.0;
        for k in 0..12 {
            let e = t.push(2.0 + term);
            assert!(!t.is_empty());
            if k >= 2 {
                assert!((e.value - 2.0).abs() < 1e-13, "{ratio} {k}: {e:?}");
            }
            if k >= 6 {
                assert!(e.abserr < 1e-12, "{ratio} {k}: {e:?}");
            }
            term *= ratio;
        }
    }
    let mut t = EpsilonTable::<f64>::new();
    for _ in 0..8 {
        let e = t.push(8.0_f64);
        if t.len() == 1 && e.abserr != f64::MAX {
            assert_eq!(e.abserr, 40.0 * f64::EPSILON);
        }
    }
    let mut t = EpsilonTable::<f64>::new();
    t.push(1.0);
    t.push(2.0);
    let e = t.push(f64::INFINITY);
    assert!(!e.value.is_finite());
    assert!(t.len() <= 3);
}

#[test]
fn epsilon_error_respects_scaling_and_translation() {
    // Alternating harmonic partial sums converge to ln(2); no oracle formula is shared.
    let mut a = EpsilonTable::new();
    let mut b = EpsilonTable::new();
    let mut sum = 0.0;
    let factor = 2.0_f64.powi(100);
    for k in 1..=40 {
        sum += if k % 2 == 1 { 1.0 } else { -1.0 } / f64::from(k);
        let x = a.push(sum);
        let y = b.push(factor * sum);
        assert_eq!(a.len(), b.len());
        assert_eq!(y.value, factor * x.value);
        if x.abserr != f64::MAX {
            assert_eq!(y.abserr, factor * x.abserr);
        }
        if k >= 15 {
            assert!((x.value - libm::log(2.0)).abs() < 1e-9);
            assert!(x.abserr < 1e-7);
        }
    }
}

#[test]
fn infinite_zero_levels_at_exact_budget() {
    for budget in [13, 16, 17] {
        for half_line in [false, true] {
            let mut nodes = Vec::new();
            let mut f = |x: f64| {
                assert!(x.is_finite());
                nodes.push(x);
                0.0
            };
            let r = if half_line {
                exp_sinh(&mut f, 0.0, f64::INFINITY, &options(budget)).unwrap()
            } else {
                sinh_sinh(&mut f, &options(budget)).unwrap()
            };
            let (steps, calls, status) = if budget < 17 {
                (1, 3, Status::EvaluationLimit)
            } else {
                (2, 5, Status::Converged)
            };
            assert_eq!((r.steps, r.evaluations, r.status), (steps, calls, status));
            assert_eq!(nodes.len(), calls as usize);
            assert_eq!(r.value.to_bits(), 0.0_f64.to_bits());
            assert_eq!(r.abserr, if steps == 1 { f64::MAX } else { 0.0 });
            assert!(nodes[1] < nodes[0] && nodes[2] > nodes[0]);
            nodes.sort_by(f64::total_cmp);
            assert!(nodes.windows(2).all(|w| w[0] != w[1]));
        }
    }
}

#[test]
fn unrepresentable_half_line_nodes_are_not_evaluated() {
    let r = exp_sinh(
        |_| panic!("rounded or overflowing node"),
        1e308,
        f64::INFINITY,
        &options(100),
    )
    .unwrap();
    assert_eq!((r.value, r.evaluations), (0.0, 0));
    assert!(r.is_converged());
}

#[test]
fn kronrod_subnormal_error_is_not_rounded_up() {
    let tiny = f64::MIN_POSITIVE;
    let r = gauss_kronrod(|_| tiny, 0.0, 1.0, Pair::Gk15).unwrap();
    assert_eq!(r.abserr, 0.0, "{r:?}");
    let r = gauss_kronrod(|_| 0.0_f64, -1.0, 1.0, Pair::Gk15).unwrap();
    assert_eq!(r.abserr.to_bits(), 0.0_f64.to_bits());
    assert!(matches!(
        exp_sinh(|_| f64::INFINITY, 0.0, f64::INFINITY, &options(13)),
        Err(Error::NonFiniteValue { .. })
    ));
}

#[test]
fn epsilon_equal_neighbors_compact_and_large_errors_stay_finite() {
    for terms in [[1.0, 1.0, 2.0], [1.0, 2.0, 2.0], [2.0, 2.0, 2.0]] {
        let mut t = EpsilonTable::new();
        let mut last = None;
        for v in terms {
            last = Some(t.push(v));
        }
        assert_eq!(t.len(), 1);
        assert!(!t.is_empty());
        if terms[0] != terms[2] {
            assert_eq!(last.unwrap().abserr, f64::MAX);
        }
    }
    let mut t = EpsilonTable::new();
    let large = 2.0_f64.powi(600);
    t.push(large);
    t.push(f64::from_bits(large.to_bits() + 1));
    let e = t.push(f64::from_bits(large.to_bits() + 2));
    assert!(e.abserr.is_finite());
    assert!(e.abserr <= 8.0 * f64::EPSILON * large);
    assert_eq!(t.len(), 1);
}

#[test]
fn transform_tail_work_is_independent_of_integrand_scale() {
    for half_line in [false, true] {
        let run = |scale: f64| {
            let mut nodes = Vec::new();
            let mut o = options(4096);
            o.epsabs = scale * 1e-10;
            let mut f = |x: f64| {
                nodes.push(x.to_bits());
                scale
                    * if half_line {
                        libm::exp(-x)
                    } else {
                        libm::exp(-x * x)
                    }
            };
            let r = if half_line {
                exp_sinh(&mut f, 0.0, f64::INFINITY, &o).unwrap()
            } else {
                sinh_sinh(&mut f, &o).unwrap()
            };
            assert!(r.is_converged());
            (r, nodes)
        };
        let (a, na) = run(1.0);
        assert_eq!(
            (a.evaluations, a.steps),
            if half_line { (185, 6) } else { (91, 6) }
        );
        let (b, nb) = run(2.0_f64.powi(-40));
        assert_eq!(na, nb);
        assert_eq!(a.steps, b.steps);
        assert_eq!(a.value, b.value * 2.0_f64.powi(40));
    }
}

#[test]
fn simpson_quartic_one_panel_error() {
    let mut o = options(100);
    o.epsabs = 0.001;
    let r = adaptive_simpson(|x: f64| x.powi(4), 0.0, 1.0, &o).unwrap();
    // The refined quartic quadrature has error 1/1920 before correction.
    assert_eq!(
        (r.steps, r.evaluations, r.status),
        (1, 5, Status::Converged)
    );
    assert!((r.abserr - 1.0 / 1920.0).abs() < 1e-16);
}

#[test]
fn epsilon_error_is_unchanged_by_translation_after_history_fills() {
    let mut original = EpsilonTable::new();
    let mut shifted = EpsilonTable::new();
    let mut sum = 0.0;
    for k in 1..=20 {
        sum += if k % 2 == 1 { 1.0 } else { -1.0 } / f64::from(k);
        let a = original.push(sum);
        let b = shifted.push(sum + 8.0);
        assert!((b.value - a.value - 8.0).abs() < 1e-12);
        if k >= 6 {
            assert!((b.abserr - a.abserr).abs() < 1e-12, "{k}: {a:?} {b:?}");
        }
    }
}

#[test]
fn epsilon_linear_sequences_discard_irregular_diagonals() {
    for terms in [[1.0, 2.0, 3.0], [-1.0, 0.0, 1.0]] {
        let mut table = EpsilonTable::new();
        table.push(terms[0]);
        table.push(terms[1]);
        let e = table.push(terms[2]);
        assert_eq!(table.len(), 1);
        assert_eq!(e.value, terms[2]);
        assert_eq!(e.abserr, f64::MAX);
    }
}

#[test]
fn kronrod_error_floor_excludes_its_exact_underflow_boundary() {
    let boundary = f64::MIN_POSITIVE / (50.0 * f64::EPSILON);
    let mut hits = 0;
    for pair in [
        Pair::Gk15,
        Pair::Gk21,
        Pair::Gk31,
        Pair::Gk41,
        Pair::Gk51,
        Pair::Gk61,
    ] {
        for bits in boundary.to_bits() - 16..=boundary.to_bits() + 16 {
            let r = gauss_kronrod(|_| f64::from_bits(bits), 0.0, 1.0, pair).unwrap();
            if r.resabs == boundary {
                hits += 1;
                assert!(r.abserr < f64::MIN_POSITIVE, "{pair:?}: {r:?}");
            }
        }
    }
    assert!(hits > 0);
}

#[test]
fn shifted_half_line_budget_counts_both_distinct_tails() {
    let mut nodes = Vec::new();
    let r = exp_sinh(
        |x| {
            nodes.push(x);
            0.0
        },
        1.0,
        f64::INFINITY,
        &options(10),
    )
    .unwrap();
    assert_eq!(
        (r.steps, r.evaluations, r.status),
        (1, 3, Status::EvaluationLimit)
    );
    assert_eq!(nodes[0], 2.0);
    assert!(nodes[1] > 1.0 && nodes[1] < 2.0 && nodes[2] > 2.0);
}

#[test]
fn epsilon_candidate_selection_respects_binary_scaling() {
    for ratio in [0.25_f64, -0.25, -0.5, 0.75] {
        for coefficient in [-8.0, -1.0, 1.0, 8.0] {
            let mut table = EpsilonTable::new();
            let mut scaled = EpsilonTable::new();
            let factor = 2.0_f64.powi(100);
            for k in 0..12 {
                let term = 2.0 + 0.5_f64.powi(k) + coefficient * ratio.powi(k);
                let a = table.push(term);
                let b = scaled.push(factor * term);
                assert_eq!(a.value * factor, b.value, "{ratio} {coefficient} {k}");
                assert_eq!(table.len(), scaled.len());
            }
        }
    }
}

#[test]
fn infinite_rules_skip_overflowing_weights() {
    let mut o = options(20000);
    o.epsabs = f64::MIN_POSITIVE;
    let half = exp_sinh(|x: f64| 1.0 / (1.0 + x), 0.0, f64::INFINITY, &o).unwrap();
    let whole = sinh_sinh(
        |x: f64| {
            assert!(x.is_finite());
            1.0 / libm::hypot(1.0, x)
        },
        &o,
    )
    .unwrap();
    for r in [half, whole] {
        assert!(r.steps >= 8, "{r:?}");
        assert_ne!(r.status, Status::BadIntegrand);
        assert!(r.value.is_finite());
        assert!(r.evaluations <= o.max_evaluations);
    }
}

#[test]
fn infinite_rules_accept_the_maximum_evaluation_budget() {
    let o = options(u32::MAX);
    for r in [
        exp_sinh(|_: f64| 0.0, 0.0, f64::INFINITY, &o).unwrap(),
        sinh_sinh(|_: f64| 0.0, &o).unwrap(),
    ] {
        assert_eq!(
            (r.steps, r.evaluations, r.status),
            (2, 5, Status::Converged)
        );
    }
}
