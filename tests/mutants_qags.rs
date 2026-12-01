#![expect(
    clippy::cast_possible_wrap,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Observable adaptive-loop regressions, with independent fixture references.
#[expect(
    clippy::elidable_lifetime_names,
    clippy::float_cmp,
    clippy::std_instead_of_core,
    clippy::too_many_lines,
    clippy::unreadable_literal,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_quad::{Error, Options, Status, Workspace, qags::qags};

#[test]
fn fixture_evaluation_counts() {
    let columns = "routine\tid\tepsabs\tepsrel\ttol\tmax_evals\texpect\tx\tx_neval\tx_ier";
    for row in common::replay::read_table("cases.tsv", columns) {
        if row[0] != "qags" {
            continue;
        }
        let p = common::catalog::problem(&row[1]);
        let reference = common::replay::read_problems::<f64>()
            .into_iter()
            .find(|p| p.id == row[1])
            .unwrap();
        let mut o = Options::default();
        o.epsabs = row[2].parse().unwrap();
        o.epsrel = row[3].parse().unwrap();
        o.max_evaluations = row[5].parse().unwrap();
        let mut w = Workspace::<_, 50>::new();
        let r = qags(|x| p.f(x), reference.a, reference.b, &o, &mut w).unwrap();
        assert_eq!(r.evaluations, row[8].parse::<u32>().unwrap(), "{}", row[1]);
        assert_eq!(r.status.ier(), row[9].parse::<u32>().unwrap(), "{}", row[1]);
        if row[1].starts_with("power.k") && row[7] != "-" {
            assert_eq!(
                r.value.to_bits(),
                row[7].parse::<f64>().unwrap().to_bits(),
                "{} value bits",
                row[1]
            );
        }
        for budget in [105, 651, 2079] {
            let mut strict = o;
            strict.epsabs = 1e-30;
            strict.epsrel = 0.0;
            strict.max_evaluations = budget;
            let mut partition = Workspace::<_, 50>::new();
            let best = qags(
                |x| p.f(x),
                reference.a,
                reference.b,
                &strict,
                &mut partition,
            )
            .unwrap();
            let (area, error) = partition.sums();
            if (1..=4).contains(&best.status.ier()) && best.value != 0.0 && area != 0.0 {
                assert!(
                    best.abserr / best.value.abs()
                        <= (error + 64.0 * f64::EPSILON * reference.l1) / area.abs(),
                    "{} fallback",
                    row[1]
                );
            }
        }
        assert_eq!(r.steps as usize, w.len());
        for s in w.segments() {
            assert_eq!(
                (s.b - s.a).abs(),
                (reference.b - reference.a).abs() / 2.0_f64.powi(s.level as i32)
            );
        }
    }
}

#[test]
fn initial_rule_and_exact_roundoff_boundary() {
    let mut o = Options::<f64>::default();
    let mut w = Workspace::<_, 50>::new();
    let r = qags(|_| 1.0, 0.0, 1.0, &o, &mut w).unwrap();
    assert_eq!(r.value.to_bits(), 1.0_f64.to_bits());
    assert_eq!(r.abserr, 50.0 * f64::EPSILON);
    assert_eq!(
        (r.status, r.evaluations, r.steps, w.len()),
        (Status::Converged, 21, 1, 1)
    );
    o.epsrel = 0.0;
    o.epsabs = r.abserr;
    assert_eq!(qags(|_| 1.0, 0.0, 1.0, &o, &mut w).unwrap(), r);
    o.epsabs = f64::from_bits(r.abserr.to_bits() - 1);
    let rounded = qags(|_| 1.0, 0.0, 1.0, &o, &mut w).unwrap();
    assert_eq!(rounded.status, Status::Roundoff);
    let mut expected = r;
    expected.status = Status::Roundoff;
    assert_eq!(rounded, expected);
}

#[test]
fn budgets_and_small_oscillatory_partition() {
    let mut o = Options::<f64>::default();
    o.epsabs = 1e-14;
    o.epsrel = 0.0;
    for budget in [1, 20, 21, 62, 63, 104, 105] {
        o.max_evaluations = budget;
        let mut calls = 0;
        let mut w = Workspace::<_, 3>::new();
        let r = qags(
            |x| {
                calls += 1;
                libm::sin(1000.0 * x)
            },
            0.0,
            1.0,
            &o,
            &mut w,
        )
        .unwrap();
        let (evaluations, steps) = match budget {
            1 | 20 => (0, 0),
            21 | 62 => (21, 1),
            63 | 104 => (63, 2),
            _ => (105, 3),
        };
        assert_eq!(
            (r.evaluations, r.steps, calls, w.len()),
            (evaluations, steps, evaluations, steps as usize)
        );
        assert_eq!(
            r.status,
            if steps == 3 {
                Status::SubdivisionLimit
            } else {
                Status::EvaluationLimit
            }
        );
        assert!(r.abserr > o.epsabs);
        if steps == 0 {
            assert_eq!(r.value.to_bits(), 0.0_f64.to_bits());
        } else {
            assert_eq!(r.value.to_bits(), w.sums().0.to_bits());
        }
    }
}

#[test]
fn nonfinite_during_bisection_stops_at_sample() {
    let mut calls = 0;
    let mut w = Workspace::<_, 50>::new();
    let e = qags(
        |x| {
            calls += 1;
            if calls == 22 {
                f64::INFINITY
            } else {
                libm::sin(1000.0 * x)
            }
        },
        0.0,
        1.0,
        &Options::default(),
        &mut w,
    );
    assert_eq!(
        e,
        Err(Error::NonFiniteValue {
            x: 0.25,
            value: f64::INFINITY
        })
    );
    assert_eq!((calls, w.len()), (22, 1));
}
