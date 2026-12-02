//! Independent oracle replay and partition contracts for QAGP.
use ricemath_quad::{Error, Float, Options, Status, Workspace, qags::qagp};

fn integrand<T: Float>(kind: &str, x: T, c: T, p: T) -> T {
    match kind {
        "power" => (x - c).abs().powf(p),
        "log" => (x - c).abs().ln(),
        "jump" => {
            if x < c {
                T::ONE
            } else {
                T::from_u32(3)
            }
        }
        "nonfinite" => T::INFINITY,
        _ => x * x,
    }
}

pub(crate) fn replay<T: Float>() -> Option<(usize, usize, u32, f64)> {
    let data = if T::MANTISSA_DIGITS == 24 {
        include_str!("data/qagp_f32.tsv")
    } else {
        include_str!("data/qagp.tsv")
    };
    let mut report = (0, 0, 0, 0.0_f64);
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        replay_row::<T>(line, &mut report)?;
    }
    Some(report)
}

fn replay_row<T: Float>(line: &str, report: &mut (usize, usize, u32, f64)) -> Option<()> {
    let [_, kind, c, p, points, o, x, tol, ea, er, budget, expect]: [&str; 12] =
        line.split('\t').collect::<Vec<_>>().try_into().ok()?;
    let number = |s: &str| s.parse::<f64>().ok().map(T::from_f64);
    let (c, p) = (number(c)?, number(p)?);
    let points = points.split(',').map(number).collect::<Option<Vec<_>>>()?;
    let mut options = Options::default();
    options.epsabs = number(ea)?;
    options.epsrel = number(er)?;
    options.max_evaluations = budget.parse().ok()?;
    let mut calls = 0;
    let r = qagp(
        |x| {
            calls += 1;
            integrand(kind, x, c, p)
        },
        T::ZERO,
        T::ONE,
        &points,
        &options,
        &mut Workspace::<_, 50>::new(),
    );
    report.0 += 1;
    match expect {
        "points" => {
            assert!(matches!(r, Err(Error::InvalidInput { reason: "points" })));
        }
        "nonfinite" => {
            assert!(matches!(r, Err(Error::NonFiniteValue { .. })));
        }
        _ => {
            let r = r.ok()?;
            let (o, x, tol) = (number(o)?, number(x)?, number(tol)?);
            assert_eq!(r.status, Status::Converged, "{line}: {r:?}");
            assert!((r.value - o).abs() <= tol, "{line}: {r:?}");
            assert!((r.value - x).abs() <= tol + (x - o).abs());
            assert!(r.abserr <= options.tolerance(r.value));
            assert_eq!(r.evaluations, calls);
            assert_eq!(calls % 21, 0);
            assert!(calls <= options.max_evaluations);
            let reverse: Vec<_> = points.iter().rev().copied().collect();
            let back = qagp(
                |x| integrand(kind, x, c, p),
                T::ONE,
                T::ZERO,
                &reverse,
                &options,
                &mut Workspace::<_, 50>::new(),
            )
            .ok()?;
            assert_eq!(back.status, Status::Converged);
            assert!((r.value + back.value).abs() <= tol);
            report.1 += 1;
            report.2 += calls;
            report.3 = report.3.max(((r.value - o).abs() / tol).to_f64());
        }
    }
    Some(())
}

#[test]
fn oracle_routes() {
    assert!(replay::<f64>().is_some_and(|r| r.1 == 10));
    assert!(replay::<f32>().is_some_and(|r| r.1 == 10));
}

#[test]
fn input_and_budget_contracts() -> Result<(), Error<f64>> {
    let mut o = Options::default();
    let mut w = Workspace::<_, 50>::new();
    for points in [&[0.0][..], &[1.0], &[0.75, 0.25], &[f64::INFINITY]] {
        assert!(matches!(
            qagp(|x| x, 0.0, 1.0, points, &o, &mut w),
            Err(Error::InvalidInput { reason: "points" })
        ));
    }
    assert!(qagp(|x| x, 0.0, 1.0, &[0.5], &o, &mut Workspace::<_, 1>::new()).is_err());
    assert!(qagp(|x| x, 0.0, 1.0, &[], &o, &mut Workspace::<_, 0>::new()).is_err());
    assert!(qagp(|x| x, f64::NAN, 1.0, &[], &o, &mut w).is_err());
    let r = qagp(|_| f64::NAN, 1.0, 1.0, &[], &o, &mut w)?;
    assert_eq!(r.evaluations, 0);
    assert!(qagp(|x| x, 1.0, 1.0, &[0.5], &o, &mut w).is_err());
    let partition = qagp(|x| x * x, 0.0, 1.0, &[0.25], &o, &mut w)?;
    assert!(partition.is_converged());
    assert!((partition.value - 1.0 / 3.0).abs() <= o.tolerance(partition.value));
    assert_eq!(partition.evaluations, 42);
    let f = |x: f64| 1.0 / Float::sqrt(x);
    let plain = ricemath_quad::qags::qags(f, 0.0, 1.0, &o, &mut w)?;
    let empty = qagp(f, 0.0, 1.0, &[], &o, &mut w)?;
    assert_eq!(plain, empty);
    o.max_evaluations = 41;
    let r = qagp(|_| f64::NAN, 0.0, 1.0, &[0.25], &o, &mut w)?;
    assert_eq!((r.status, r.evaluations), (Status::EvaluationLimit, 0));
    o.max_evaluations = 42;
    let r = qagp(f, 0.0, 1.0, &[0.25], &o, &mut w)?;
    assert_eq!((r.status, r.evaluations), (Status::EvaluationLimit, 42));
    o.epsabs = -1.0;
    assert_eq!(
        qagp(f, f64::NAN, 1.0, &[0.0], &o, &mut w),
        o.validate().map(|()| plain)
    );
    Ok(())
}
