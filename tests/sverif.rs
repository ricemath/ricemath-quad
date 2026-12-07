//! Independent fresh points and explicit regression witnesses for the verification report.
#[path = "sampled.rs"]
mod sampled_validation;
use ricemath_quad::{
    EpsilonTable, Float, Options, Pair, Status, Workspace, adaptive_simpson, exp_sinh,
    gauss_kronrod, gauss_legendre, qag, qagi, qags, romberg, simpson, sinh_sinh, tanh_sinh,
    trapezoid, trapezoid_x,
};
type TestResult<T = ()> = Result<T, Box<dyn core::error::Error>>;
fn fresh<T: Float + 'static>(kind: &str) -> TestResult {
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(3)
    {
        let fields: Vec<_> = line.split('\t').collect();
        let [ty, name, a, b, p, n, oracle, upstream, tol] = fields.as_slice() else {
            return Err("invalid fresh row".into());
        };
        if *ty != kind || name.contains(":nodesum:") {
            continue;
        }
        let (a, b, p) = (
            T::from_f64(a.parse()?),
            T::from_f64(b.parse()?),
            T::from_f64(p.parse()?),
        );
        let (name, regime) = name.split_once(':').unwrap_or((name, "linear"));
        let n: u32 = n.parse()?;
        let oracle: f64 = oracle.parse()?;
        let tol: f64 = tol.parse()?;
        let pair = match n {
            15 => Pair::Gk15,
            31 => Pair::Gk31,
            41 => Pair::Gk41,
            51 => Pair::Gk51,
            61 => Pair::Gk61,
            _ => Pair::Gk21,
        };
        let mut o = Options::<T>::default();
        let (ea, er) = if T::MANTISSA_DIGITS == 53 {
            (1e-12, 1e-10)
        } else {
            (1e-5, 1e-4)
        };
        o.epsabs = T::from_f64(ea);
        o.epsrel = T::from_f64(er);
        if regime == "cusp" {
            o.max_evaluations = 1_000_000;
        }
        let integral = integrate(name, regime, (a, b, p, pair), &o)?;
        let value = if let Some(r) = integral {
            assert_eq!(r.status, Status::Converged, "{line}: {r:?}");
            assert!(
                r.abserr <= T::from_f64(2.0) * o.tolerance(r.value),
                "{line}"
            );
            r.value
        } else {
            scalar(name, regime, (a, b, p, n, pair))?
        }
        .to_f64();
        assert!((value - oracle).abs() <= tol, "{line}: actual {value:.17e}");
        if *upstream != "-" {
            let upstream: f64 = upstream.parse()?;
            assert!((value - upstream).abs() <= tol + (upstream - oracle).abs());
        }
    }
    Ok(())
}
fn integrate<T: Float + 'static>(
    name: &str,
    regime: &str,
    point: (T, T, T, Pair),
    o: &Options<T>,
) -> TestResult<Option<ricemath_quad::Integral<T>>> {
    let (a, b, p, pair) = point;
    let f = |x: T| match regime {
        "exp" => x.exp(),
        "cusp" => (x - p).abs(),
        "jump" => {
            if x < p {
                T::ONE
            } else {
                T::from_u32(3)
            }
        }
        "sqrt" => T::ONE / (x - a).sqrt(),
        _ => x + p,
    };
    let mut w = Workspace::<T, 50>::new();
    Ok(match name {
        "qag" => Some(qag(f, a, b, pair, o, &mut w)?),
        "qags" => Some(qags(f, a, b, o, &mut w)?),
        "qagp" => Some(qags::qagp(
            f,
            a,
            b,
            &[if regime == "jump" || regime == "cusp" {
                p
            } else {
                (a + b) * T::HALF
            }],
            o,
            &mut w,
        )?),
        "tanh_sinh" => Some(tanh_sinh(f, a, b, o)?),
        "romberg" => Some(romberg(f, a, b, o)?),
        "adaptive_simpson" => Some(adaptive_simpson(f, a, b, o)?),
        "qagi" | "exp_sinh" => {
            let bound = if a.is_finite() { a } else { b };
            let tail =
                |x: T| T::ONE / ((T::ONE + (x - bound).abs()) * (T::ONE + (x - bound).abs()));
            Some(if name == "qagi" {
                qagi(tail, a, b, o, &mut w)?
            } else {
                exp_sinh(tail, a, b, o)?
            })
        }
        "sinh_sinh" => Some(sinh_sinh(|x: T| T::ONE / (T::ONE + (x - p) * (x - p)), o)?),
        _ => None,
    })
}
fn scalar<T: Float + 'static>(
    name: &str,
    regime: &str,
    point: (T, T, T, u32, Pair),
) -> TestResult<T> {
    let (a, b, p, n, pair) = point;
    let f = |x: T| x + p;
    let y: Vec<T> = (0..n)
        .map(|i| {
            if regime == "cubic" {
                T::from_u32(i * i * i) + T::HALF
            } else {
                T::from_u32(i + 1)
            }
        })
        .collect();
    let x: Vec<T> = (0..n)
        .map(|i| T::from_u32(if regime == "cubic" { i * i } else { i }) * p)
        .collect();
    Ok(match name {
        "gauss_legendre" => gauss_legendre(f, a, b, n)?,
        "gauss_kronrod" => gauss_kronrod(f, a, b, pair)?.result,
        "trapezoid" => trapezoid(&y, p)?,
        "trapezoid_x" => trapezoid_x(&x, &y)?,
        "simpson" => simpson(&y, p)?,
        "epsilon_table" if regime.starts_with("zero_") || regime.starts_with("precision_") => {
            epsilon_boundary(regime, (a, b, p, n))?
        }
        "epsilon_table" => {
            let mut table = EpsilonTable::<T>::new();
            let mut value = T::ZERO;
            for i in 0..12 {
                let r = table.push(
                    p + (if regime == "alternating" {
                        T::from_f64(-0.5)
                    } else {
                        T::from_f64(0.75)
                    })
                    .powf(T::from_u32(i)),
                );
                assert!(r.abserr >= T::ZERO && !r.abserr.is_nan());
                value = r.value;
            }
            value
        }
        _ => return Err("unknown routine".into()),
    })
}
// D2.1, D2.2: each rule result (and the Kronrod resabs, resasc and abserr) agrees with the
// mpmath 60-digit weighted sum at the actual typed float nodes, within the generator tolerance.
fn node_sums<T: Float + 'static>(kind: &str) -> TestResult<(usize, usize)> {
    let (mut legendre, mut kronrod) = (0, 0);
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(3)
    {
        let fields: Vec<_> = line.split('\t').collect();
        let [ty, name, a, b, p, n, oracle, _, tol] = fields.as_slice() else {
            return Err("invalid fresh row".into());
        };
        let Some((routine, rest)) = name.split_once(":nodesum:") else {
            continue;
        };
        if *ty != kind {
            continue;
        }
        let (a, b, p) = (
            T::from_f64(a.parse()?),
            T::from_f64(b.parse()?),
            T::from_f64(p.parse()?),
        );
        let (regime, field) = rest.split_once(':').unwrap_or((rest, "result"));
        let f = |x: T| match regime {
            "poly" => x * x * x + p,
            "exp" => x.exp(),
            _ => T::from_f64(f64::NAN),
        };
        let n: u32 = n.parse()?;
        let value = match routine {
            "gauss_legendre" => {
                legendre += 1;
                gauss_legendre(f, a, b, n)?
            }
            "gauss_kronrod" => {
                kronrod += 1;
                let pair = match n {
                    15 => Pair::Gk15,
                    21 => Pair::Gk21,
                    31 => Pair::Gk31,
                    41 => Pair::Gk41,
                    51 => Pair::Gk51,
                    61 => Pair::Gk61,
                    _ => return Err("unknown pair".into()),
                };
                let r = gauss_kronrod(f, a, b, pair)?;
                match field {
                    "result" => r.result,
                    "abserr" => r.abserr,
                    "resabs" => r.resabs,
                    "resasc" => r.resasc,
                    _ => return Err("unknown field".into()),
                }
            }
            _ => return Err("unknown node-sum routine".into()),
        }
        .to_f64();
        let (oracle, tol): (f64, f64) = (oracle.parse()?, tol.parse()?);
        assert!(
            value.is_finite() && (value - oracle).abs() <= tol,
            "{line}: actual {value:.17e}"
        );
    }
    Ok((legendre, kronrod))
}
#[test]
fn node_sums_f64() -> TestResult {
    // 27 orders and 6 pairs (x 4 fields), each at 2 points and 2 regimes.
    assert_eq!(node_sums::<f64>("f64")?, (27 * 4, 6 * 4 * 4));
    Ok(())
}
#[test]
fn node_sums_f32() -> TestResult {
    assert_eq!(node_sums::<f32>("f32")?, (27 * 4, 6 * 4 * 4));
    Ok(())
}
/// Pushes `t_i = p + a*b^i` (powers and terms rounded in T, in the generator's order) and
/// checks the dqelg error rules of `spec/epsilon_table.yaml` at every step.
fn epsilon_boundary<T: Float>(regime: &str, point: (T, T, T, u32)) -> TestResult<T> {
    let (a, b, p, n) = point;
    let mut table = EpsilonTable::<T>::new();
    let (mut power, mut last, mut known) = (T::ONE, None, 0);
    for i in 0..n {
        let r = table.push(p + a * power);
        power *= b;
        // Route P: never negative or NaN; T::MAX until three results exist.
        assert!(
            r.abserr >= T::ZERO && !r.abserr.is_nan(),
            "{regime} {i}: {r:?}"
        );
        if i < 2 {
            assert_eq!(r.abserr, T::MAX, "{regime} {i}");
        }
        // dqelg ends every abserr with max(abserr, 5*epmach*|result|).
        assert!(r.abserr >= T::from_u32(5) * T::EPSILON * r.value.abs());
        if regime == "zero_constant" {
            // Zero delta2 and delta3: dqelg takes the converged branch (abserr = 0 + 0, then
            // the 5*epmach*|result| floor) and sets n = 1. The next term makes n = 2 < 3,
            // so dqelg returns the term with abserr = oflow. The two cases alternate.
            assert_eq!(r.value, p, "{regime} {i}");
            let floor = T::from_u32(5) * T::EPSILON * p.abs();
            let expected = if i >= 2 && i % 2 == 0 { floor } else { T::MAX };
            assert_eq!(r.abserr, expected, "{regime} {i}");
        }
        if r.abserr < T::MAX {
            known += 1;
        }
        last = Some(r);
    }
    let r = last.ok_or("empty epsilon row")?;
    assert!(known > 0, "{regime}: error never known: {r:?}");
    Ok(r.value)
}
/// Runs only the `epsilon_table` rows whose regime starts with `prefix`, through `fresh` checks.
fn epsilon_rows<T: Float + 'static>(kind: &str, prefix: &str) -> TestResult {
    let mut count = 0;
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(3)
    {
        let f: Vec<_> = line.split('\t').collect();
        let Some(regime) = f[1].strip_prefix("epsilon_table:") else {
            continue;
        };
        if f[0] != kind || !regime.starts_with(prefix) {
            continue;
        }
        let parse = |s: &str| s.parse::<f64>().map(T::from_f64);
        let value = epsilon_boundary(
            regime,
            (parse(f[2])?, parse(f[3])?, parse(f[4])?, f[5].parse()?),
        )?
        .to_f64();
        let (oracle, upstream, tol): (f64, f64, f64) =
            (f[6].parse()?, f[7].parse()?, f[8].parse()?);
        assert!(
            (value - oracle).abs() <= tol,
            "O {line}: actual {value:.17e}"
        );
        assert!(
            (value - upstream).abs() <= tol + (upstream - oracle).abs(),
            "X mpmath.shanks {line}: actual {value:.17e}"
        );
        count += 1;
    }
    assert!(count >= 3, "{kind} {prefix}: too few rows ({count})");
    Ok(())
}
// Given epsilon sequences with zero table denominators, the result and error follow dqelg.
#[test]
fn epsilon_zero_denominator_f64() -> TestResult {
    epsilon_rows::<f64>("f64", "zero_")
}
#[test]
fn epsilon_zero_denominator_f32() -> TestResult {
    epsilon_rows::<f32>("f32", "zero_")
}
// Given sequences at the precision-loss limit, the result is within O and X tolerances.
#[test]
fn epsilon_precision_loss_f64() -> TestResult {
    epsilon_rows::<f64>("f64", "precision_")
}
#[test]
fn epsilon_precision_loss_f32() -> TestResult {
    epsilon_rows::<f32>("f32", "precision_")
}
#[test]
fn fresh_f64() -> TestResult {
    fresh::<f64>("f64")
}
#[test]
fn fresh_f32() -> TestResult {
    fresh::<f32>("f32")
}
#[test]
fn large_finite_midpoint() -> TestResult {
    let a = f64::MAX * 0.75;
    let b = f64::MAX * 0.875;
    let r = gauss_legendre(
        |x| {
            assert!((a..=b).contains(&x), "sample outside finite interval: {x}");
            x / f64::MAX
        },
        a,
        b,
        1,
    )?;
    // Integral of x/MAX is (b-a)*(a/MAX+b/MAX)/2, without overflow.
    let expected = (b - a) * (a / f64::MAX + b / f64::MAX) * 0.5;
    assert!((r - expected).abs() <= 64.0 * f64::EPSILON * expected);
    Ok(())
}
#[test]
fn later_nonfinite_callback_payload() {
    let mut calls = 0;
    let result = gauss_kronrod(
        |x: f64| {
            calls += 1;
            if calls == 3 { f64::INFINITY } else { x }
        },
        0.3125,
        1.6875,
        Pair::Gk21,
    );
    assert_eq!(calls, 3);
    assert!(
        matches!(result, Err(ricemath_quad::Error::NonFiniteValue { x, value })
        if x.is_finite() && value == f64::INFINITY)
    );
}

#[test]
fn documented_current_inventory() {
    // Given Scope, when compared with specs and stubs, then present surfaces are classified.
    let plan = include_str!("../PLAN.md");
    let scope = plan
        .split("## Scope of release 0.1")
        .nth(1)
        .unwrap()
        .split("## Design points")
        .next()
        .unwrap();
    let (present, later) = scope.split_once("Later, not in 0.1:").unwrap();
    for name in ["qagp", "Python", "ctypes", "pyo3"] {
        assert!(present.contains(name), "present surface: {name}");
        assert!(!later.contains(name), "incorrectly deferred: {name}");
    }
    let spec = include_str!("../spec/qagp.yaml");
    assert!(spec.contains("status: implemented"));
    assert!(present.contains("qags::qagp"));
    for stub in [
        include_str!("../python/ricemath_quad/__init__.pyi"),
        include_str!("../python/pyo3/ricemath_quad_pyo3.pyi"),
    ] {
        assert!(stub.contains("def qags("));
        assert!(!stub.contains("def qagp("));
    }
    assert!(present.contains("Python does not expose `qagp`"));
    for deferred in ["qawo", "qawf", "qaws", "qawc", "qng"] {
        assert!(
            later.contains(deferred),
            "missing deferred family: {deferred}"
        );
    }
}

// Given each callback routine and precision, a later nonfinite value retains its exact payload.
fn later_payload_matrix<T: Float>() {
    for routine in 0..11 {
        for bad in [T::INFINITY, -T::INFINITY, T::from_f64(f64::NAN)] {
            let (mut calls, mut at) = (0, T::ZERO);
            let mut f = |x: T| {
                calls += 1;
                at = x;
                if calls == 3 { bad } else { T::ONE }
            };
            let (a, b) = (T::from_f64(0.21875), T::from_f64(1.59375));
            let o = Options::default();
            let mut w = Workspace::<T, 50>::new();
            let result = match routine {
                0 => gauss_legendre(&mut f, a, b, 3).map(|_| ()),
                1 => gauss_kronrod(&mut f, a, b, Pair::Gk21).map(|_| ()),
                2 => qag(&mut f, a, b, Pair::Gk21, &o, &mut w).map(|_| ()),
                3 => qags(&mut f, a, b, &o, &mut w).map(|_| ()),
                4 => qags::qagp(&mut f, a, b, &[(a + b) * T::HALF], &o, &mut w).map(|_| ()),
                5 => qagi(&mut f, a, T::INFINITY, &o, &mut w).map(|_| ()),
                6 => tanh_sinh(&mut f, a, b, &o).map(|_| ()),
                7 => exp_sinh(&mut f, a, T::INFINITY, &o).map(|_| ()),
                8 => sinh_sinh(&mut f, &o).map(|_| ()),
                9 => romberg(&mut f, a, b, &o).map(|_| ()),
                _ => adaptive_simpson(&mut f, a, b, &o).map(|_| ()),
            };
            assert_eq!(calls, 3, "routine {routine}");
            let Err(ricemath_quad::Error::NonFiniteValue { x, value }) = result else {
                panic!("routine {routine}: {result:?}");
            };
            assert_eq!(x, at, "routine {routine}");
            assert!(value == bad || value.is_nan() && bad.is_nan());
        }
    }
}

#[test]
fn later_payloads_f64() {
    later_payload_matrix::<f64>();
}

#[test]
fn later_payloads_f32() {
    later_payload_matrix::<f32>();
}

// Given adjacent representable relative tolerances, validation includes the exact typed floor.
#[test]
fn adjacent_tolerance_floor() {
    macro_rules! check {
        ($ty:ty) => {{
            let floor = (50.0 * <$ty>::EPSILON).max(0.5e-28);
            let mut o = Options::<$ty>::default();
            o.epsabs = 0.0;
            o.epsrel = <$ty>::from_bits(floor.to_bits() - 1);
            assert!(o.validate().is_err());
            o.epsrel = floor;
            assert_eq!(o.validate(), Ok(()));
            o.epsrel = <$ty>::from_bits(floor.to_bits() + 1);
            assert_eq!(o.validate(), Ok(()));
            o.epsabs = <$ty>::from_bits(1);
            o.epsrel = 0.0;
            assert_eq!(o.validate(), Ok(()));
        }};
    }
    check!(f64);
    check!(f32);
}

#[test]
fn every_finite_routine_has_scipy_evidence() {
    let table = include_str!("sverif/generated/fresh_points.tsv");
    assert!(
        table
            .lines()
            .next()
            .is_some_and(|l| l.contains("mpmath 1.3.0 scipy 1.16.3"))
    );
    for name in [
        "qag",
        "qags",
        "qagp",
        "tanh_sinh",
        "romberg",
        "adaptive_simpson",
        "trapezoid",
        "trapezoid_x",
        "simpson",
    ] {
        let rows = table.lines().skip(3).filter(|l| {
            let f: Vec<_> = l.split('\t').collect();
            f[1].split(':').next() == Some(name) && f[7] != "-"
        });
        assert!(rows.count() >= 6, "{name}: too few SciPy rows");
    }
}
