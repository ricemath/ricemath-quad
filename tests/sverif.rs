//! Independent fresh points and explicit regression witnesses for the verification report.
#[path = "sampled.rs"]
mod sampled_validation;
use ricemath_quad::{
    EpsilonTable, Float, GAUSS_LEGENDRE_ORDERS, Options, Pair, Status, Workspace, adaptive_simpson,
    exp_sinh, gauss_kronrod, gauss_legendre, qag, qagi, qags, romberg, simpson, sinh_sinh,
    tanh_sinh, trapezoid, trapezoid_x,
};
type TestResult<T = ()> = Result<T, Box<dyn core::error::Error>>;
fn fresh_table() -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/sverif/generated/fresh_points.tsv"),
    )
    .expect("fresh verification table")
}
fn repository_text(path: &str, folder: &str) -> Option<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(folder).is_dir() {
        println!("SKIPPED: repository folder {folder} is absent");
        return None;
    }
    Some(std::fs::read_to_string(root.join(path)).expect("repository verification input"))
}
fn fresh<T: Float + 'static>(kind: &str) -> TestResult {
    for line in fresh_table().lines().skip(3) {
        let fields: Vec<_> = line.split('\t').collect();
        let [ty, name, a, b, p, n, oracle, upstream, mp, tol] = fields.as_slice() else {
            return Err("invalid fresh row".into());
        };
        if *ty != kind || name.starts_with("source_") || name.contains(":nodesum:") {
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
        // Route O by mpmath: the two 60-digit oracles agree to the 17-digit rounding
        // (2 ulp of f64), and the typed result meets the unchanged row allowance.
        let mp: f64 = mp.parse()?;
        assert!(
            (mp - oracle).abs() <= 2.0 * f64::EPSILON * oracle.abs(),
            "{line}"
        );
        assert!((value - mp).abs() <= tol + (mp - oracle).abs(), "{line}");
    }
    Ok(())
}
#[test]
fn every_fresh_row_has_mpmath_oracle() {
    // Given the fresh table, when read, then each row carries a route O mpmath value.
    let table = fresh_table();
    assert!(
        table
            .lines()
            .nth(2)
            .is_some_and(|l| l.contains("\tmpmath\ttol"))
    );
    let mut rows = 0;
    for line in table.lines().skip(3) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10, "{line}");
        assert!(f[8].parse::<f64>().is_ok_and(f64::is_finite), "{line}");
        rows += 1;
    }
    assert!(rows >= 300);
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
        "peak" => T::ONE / (T::from_f64(1.0 / 64.0) + (x - p) * (x - p)),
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
    for line in fresh_table().lines().skip(3) {
        let fields: Vec<_> = line.split('\t').collect();
        let [ty, name, a, b, p, n, oracle, _, _, tol] = fields.as_slice() else {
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
    for line in fresh_table().lines().skip(3) {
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
        let (oracle, upstream, mp, tol): (f64, f64, f64, f64) =
            (f[6].parse()?, f[7].parse()?, f[8].parse()?, f[9].parse()?);
        assert!(
            (value - oracle).abs() <= tol,
            "O {line}: actual {value:.17e}"
        );
        assert!(
            (value - mp).abs() <= tol + (mp - oracle).abs(),
            "O mpmath {line}: actual {value:.17e}"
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
    let Some(plan) = repository_text("PLAN.md", "python") else {
        return;
    };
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
    let Some(spec) = repository_text("spec/qagp.yaml", "spec") else {
        return;
    };
    assert!(spec.contains("status: implemented"));
    assert!(present.contains("qags::qagp"));
    for stub in [
        repository_text("python/pyrmathquad/__init__.pyi", "python").unwrap(),
        repository_text("python/pyrmathquad/_native_pyo3.pyi", "python").unwrap(),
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
    let table = fresh_table();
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

/// One `source_gk` row: (array, 1-based DATA index, Kronrod points, value, tolerance).
type SourceRow = (String, usize, u32, f64, f64);

/// The pinned-source rows of `fresh_points.py --upstream-src` for one float type.
fn source_gk_rows(kind: &str) -> TestResult<Vec<SourceRow>> {
    let mut rows = Vec::new();
    for line in fresh_table().lines().skip(3) {
        let f: Vec<_> = line.split('\t').collect();
        let [ty, name, a, _, _, n, oracle, _, _, tol] = f.as_slice() else {
            return Err("invalid fresh row".into());
        };
        if let Some(array) = name.strip_prefix("source_gk:")
            && *ty == kind
        {
            rows.push((
                array.to_owned(),
                a.parse()?,
                n.parse()?,
                oracle.parse()?,
                tol.parse()?,
            ));
        }
    }
    Ok(rows)
}

fn upstream_pinned() -> bool {
    fresh_table()
        .lines()
        .next()
        .is_some_and(|l| !l.ends_with("upstream none"))
}

/// D1.10: each crate Gauss-Kronrod table and its evaluation order agree with the DATA
/// statements of the pinned dqkNN.f file. The callback sees the nodes on [-1, 1]
/// (centr = 0, hlgth = 1); a one-hot callback returns one weight.
fn source_rule_tables<T: Float + 'static>(kind: &str) -> TestResult {
    let rows = source_gk_rows(kind)?;
    if !upstream_pinned() {
        assert!(rows.is_empty(), "source rows without pinned sources");
        return Ok(());
    }
    for pair in Pair::ALL {
        let n = pair.kronrod_points();
        let get = |array: &str| -> Vec<(f64, f64)> {
            let mut v: Vec<_> = rows
                .iter()
                .filter(|r| r.0 == array && r.2 == n)
                .map(|r| (r.1, r.3, r.4))
                .collect();
            v.sort_by_key(|r| r.0);
            assert!(
                v.iter().enumerate().all(|(i, r)| r.0 == i + 1),
                "{array} {n}"
            );
            v.into_iter().map(|r| (r.1, r.2)).collect()
        };
        let (xgk, wgk, wg) = (get("xgk"), get("wgk"), get("wg"));
        let m = xgk.len();
        assert_eq!(2 * m - 1, n as usize, "{kind} {n}: xgk count");
        assert_eq!(wgk.len(), m, "{kind} {n}: wgk count");
        assert_eq!(wg.len(), pair.gauss_points().div_ceil(2) as usize);
        // Source order: centre, then the Gauss nodes xgk(2), xgk(4), ..., then xgk(1), xgk(3), ...
        let order: Vec<usize> = core::iter::once(m - 1)
            .chain((1..m - 1).step_by(2))
            .chain((0..m - 1).step_by(2))
            .collect();
        let mut seen = Vec::new();
        gauss_kronrod(
            |x: T| {
                seen.push(x.to_f64());
                T::ZERO
            },
            -T::ONE,
            T::ONE,
            pair,
        )?;
        assert_eq!(seen.len(), n as usize, "{kind} {n}: calls");
        let close =
            |got: f64, (want, tol): (f64, f64)| (got - T::from_f64(want).to_f64()).abs() <= tol;
        assert!(close(seen[0], xgk[m - 1]), "{kind} {n}: centre");
        for (k, &j) in order.iter().enumerate().skip(1) {
            let (minus, plus) = (seen[2 * k - 1], seen[2 * k]);
            assert!(
                close(-minus, xgk[j]) && close(plus, xgk[j]),
                "{kind} {n}: xgk({})",
                j + 1
            );
        }
        for (k, &j) in order.iter().enumerate() {
            let target = if k == 0 { 0 } else { 2 * k };
            let mut call = 0;
            let r = gauss_kronrod(
                |_: T| {
                    call += 1;
                    if call - 1 == target { T::ONE } else { T::ZERO }
                },
                -T::ONE,
                T::ONE,
                pair,
            )?;
            assert!(
                close(r.result.to_f64(), wgk[j]),
                "{kind} {n}: wgk({})",
                j + 1
            );
        }
        source_gauss_weights::<T>(kind, pair, &xgk, &wg)?;
    }
    Ok(())
}

/// The wg check of [`source_rule_tables`]: the pair's own wg table is private, so the
/// public n-point Gauss rule is the observable route; it exists for n = 7, 10, 15, 20
/// only (not 25, 30). A one-hot callback at xgk(2i) returns wg(i).
fn source_gauss_weights<T: Float + 'static>(
    kind: &str,
    pair: Pair,
    xgk: &[(f64, f64)],
    wg: &[(f64, f64)],
) -> TestResult {
    let n = pair.gauss_points();
    if !GAUSS_LEGENDRE_ORDERS.contains(&n) {
        return Ok(());
    }
    for (i, &(w, tol)) in wg.iter().enumerate() {
        let node = T::from_f64(xgk[2 * i + 1].0);
        let near = T::from_f64(xgk[2 * i + 1].1);
        let one_hot = |x: T| {
            if (x - node).abs() <= near {
                T::ONE
            } else {
                T::ZERO
            }
        };
        let g = gauss_legendre(one_hot, -T::ONE, T::ONE, n)?.to_f64();
        assert!(
            (g - T::from_f64(w).to_f64()).abs() <= tol,
            "{kind} {n}: wg({})",
            i + 1
        );
    }
    Ok(())
}

/// Adjacent representable values of a test float, for the acceptance-threshold matrix.
trait Adjacent: Float + 'static {
    fn down(self) -> Self;
    fn midpoint_bits(lo: Self, hi: Self) -> Self;
}
impl Adjacent for f64 {
    fn down(self) -> Self {
        f64::from_bits(self.to_bits() - 1)
    }
    fn midpoint_bits(lo: Self, hi: Self) -> Self {
        f64::from_bits(lo.to_bits() + (hi.to_bits() - lo.to_bits()) / 2)
    }
}
impl Adjacent for f32 {
    fn down(self) -> Self {
        f32::from_bits(self.to_bits() - 1)
    }
    fn midpoint_bits(lo: Self, hi: Self) -> Self {
        f32::from_bits(lo.to_bits() + (hi.to_bits() - lo.to_bits()) / 2)
    }
}

/// Run one transition-matrix routine on its fresh integrand.
fn transition_run<T: Float + 'static>(
    name: &str,
    a: T,
    b: T,
    o: &Options<T>,
) -> TestResult<ricemath_quad::Integral<T>> {
    let mut w = Workspace::<T, 50>::new();
    // Fresh Lorentzian peak at 1 with half-width 1/8: no rule resolves it in one step.
    let peak = |x: T| T::ONE / (T::from_f64(0.015_625) + (x - T::ONE) * (x - T::ONE));
    Ok(match name {
        "romberg" => romberg(peak, a, b, o)?,
        "adaptive_simpson" => adaptive_simpson(peak, a, b, o)?,
        "qag" => qag(peak, a, b, Pair::Gk21, o, &mut w)?,
        "qags" => qags(|x: T| T::ONE / (x - a).sqrt(), a, b, o, &mut w)?,
        "qagi" => qagi(
            |x: T| T::ONE / (T::ONE + (x - a) * (x - a)),
            a,
            b,
            o,
            &mut w,
        )?,
        _ => return Err("unknown transition routine".into()),
    })
}

/// Route tolerance of the fresh rows: 4 max(epsabs, epsrel |v|) + 64 eps max(|v|, 1).
fn route_tol<T: Float>(o: &Options<T>, v: f64) -> f64 {
    4.0 * o.epsabs.to_f64().max(o.epsrel.to_f64() * v.abs())
        + 64.0 * T::EPSILON.to_f64() * v.abs().max(1.0)
}

// Given fresh integrands and the adjacent pair of absolute tolerances around the first
// acceptance of each adaptive routine, the inside value accepts at the first test and the
// outside value refines; each converged value meets the mpmath route-O reference.
fn transition_matrix<T: Adjacent>(kind: &str) -> TestResult {
    let (ea, er) = if T::MANTISSA_DIGITS == 53 {
        (1e-12, 1e-10)
    } else {
        (1e-5, 1e-4)
    };
    let mut seen = Vec::new();
    let table = fresh_table();
    for line in table.lines() {
        let f: Vec<_> = line.split('\t').collect();
        if f[0] != format!("trans_{kind}") {
            continue;
        }
        let name = f[1].split(':').next().ok_or("routine")?;
        let a = T::from_f64(f[2].parse()?);
        let b = if f[3] == "inf" {
            T::INFINITY
        } else {
            T::from_f64(f[3].parse()?)
        };
        let reference: f64 = f[6].parse()?;
        let check = |r: &ricemath_quad::Integral<T>, o: &Options<T>, what: &str| {
            assert_eq!(r.status, Status::Converged, "{line} {what}: {r:?}");
            assert!(r.value.is_finite() && r.abserr.is_finite(), "{line} {what}");
            let err = (r.value.to_f64() - reference).abs();
            assert!(err <= route_tol(o, reference), "{line} {what}: {r:?}");
        };
        let mut o = Options::<T>::default();
        (o.epsabs, o.epsrel) = (T::from_f64(ea), T::from_f64(er));
        let fine = transition_run(name, a, b, &o)?;
        check(&fine, &o, "fresh tolerance");
        assert_eq!(f.len(), 10, "{line}");
        assert!(f[9].parse::<f64>()? >= route_tol(&o, reference) * 0.999);
        // The first acceptance test: its evaluation count at a loose tolerance.
        o.epsrel = T::ZERO;
        o.epsabs = T::ONE;
        let first = transition_run(name, a, b, &o)?.evaluations;
        let accepts = |t: T| -> TestResult<bool> {
            let mut o = o;
            o.epsabs = t;
            Ok(transition_run(name, a, b, &o)?.evaluations == first)
        };
        let (mut lo, mut hi) = (T::from_f64(1e-30), T::ONE);
        assert!(!accepts(lo)?, "{line}: tight tolerance accepts at once");
        while hi.down() != lo {
            let mid = T::midpoint_bits(lo, hi);
            if accepts(mid)? {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        // Just inside: accepted by the first test, with abserr at or under the threshold.
        o.epsabs = hi;
        let inside = transition_run(name, a, b, &o)?;
        assert_eq!(inside.evaluations, first, "{line}");
        assert!(inside.abserr <= hi, "{line}: {inside:?}");
        check(&inside, &o, "inside");
        // Just outside: the adjacent smaller tolerance refines and converges later.
        o.epsabs = lo;
        let outside = transition_run(name, a, b, &o)?;
        assert!(outside.evaluations > first, "{line}: {outside:?}");
        check(&outside, &o, "outside");
        seen.push(name);
    }
    assert_eq!(seen, ["romberg", "adaptive_simpson", "qag", "qags", "qagi"]);
    Ok(())
}

#[test]
fn acceptance_transition_matrix_f64() -> TestResult {
    transition_matrix::<f64>("f64")
}

#[test]
fn acceptance_transition_matrix_f32() -> TestResult {
    transition_matrix::<f32>("f32")
}

// Given forced endpoint, tail and storage-exhaustion cases, each routine returns its stated
// nonconverged status with a finite value and abserr.
fn forced_status_matrix<T: Float + 'static>() -> TestResult {
    let (a, b, p) = (
        T::from_f64(0.40625),
        T::from_f64(1.78125),
        T::from_f64(0.96875),
    );
    let mut o = Options::<T>::default();
    o.epsrel = T::ZERO;
    o.epsabs = T::from_f64(1e-30);
    let mut big = o;
    big.max_evaluations = 1_000_000;
    let mut small = o;
    small.max_evaluations = 7;
    let mut w2 = Workspace::<T, 2>::new();
    let mut w = Workspace::<T, 50>::new();
    let cusp = |x: T| (x - p).abs().sqrt();
    let endpoint = qags(|x: T| T::ONE / (x - a + T::EPSILON), a, b, &o, &mut w)?;
    let tail = qagi(
        |x: T| T::ONE / (T::ONE + (x - a).abs()),
        a,
        T::INFINITY,
        &o,
        &mut w,
    )?;
    let cases = [
        // Endpoint: a pole one epsilon outside the left endpoint.
        ("qags endpoint", endpoint, None),
        // Tail: the half-line integral of 1/(1+x) diverges.
        ("qagi tail", tail, None),
        // Storage: two subintervals of workspace for an interior cusp.
        (
            "qag storage",
            qag(cusp, a, b, Pair::Gk21, &o, &mut w2)?,
            Some(Status::SubdivisionLimit),
        ),
        (
            "qags storage",
            qags(cusp, a, b, &o, &mut w2)?,
            Some(Status::SubdivisionLimit),
        ),
        (
            "qagi storage",
            qagi(
                |x: T| (x - p).abs().sqrt() / (T::ONE + x * x * x),
                a,
                T::INFINITY,
                &o,
                &mut w2,
            )?,
            Some(Status::SubdivisionLimit),
        ),
        // Romberg evaluation budget, then its fixed 20-row table with a larger budget.
        (
            "romberg budget",
            romberg(cusp, a, b, &o)?,
            Some(Status::EvaluationLimit),
        ),
        (
            "romberg table",
            romberg(cusp, a, b, &big)?,
            Some(Status::NoConvergence),
        ),
        // Evaluation budget of adaptive Simpson: seven calls cannot finish the cusp.
        (
            "adaptive_simpson budget",
            adaptive_simpson(cusp, a, b, &small)?,
            Some(Status::EvaluationLimit),
        ),
    ];
    for (what, r, stated) in cases {
        assert_ne!(r.status, Status::Converged, "{what}: {r:?}");
        if let Some(s) = stated {
            assert_eq!(r.status, s, "{what}: {r:?}");
        }
        assert!(r.value.is_finite() && r.abserr.is_finite(), "{what}: {r:?}");
    }
    Ok(())
}

#[test]
fn source_rule_tables_f64() -> TestResult {
    source_rule_tables::<f64>("f64")
}

#[test]
fn source_rule_tables_f32() -> TestResult {
    source_rule_tables::<f32>("f32")
}

/// D1.10: every subroutine declared in the pinned files maps to a crate routine (or is the
/// internal dqpsrt); without pinned sources the report keeps D1.10 SKIPPED.
#[test]
fn source_declarations_map_or_skipped() {
    let table = fresh_table();
    let Some(report) = repository_text("docs/sverif/report.md", "docs/sverif") else {
        return;
    };
    if !upstream_pinned() {
        let line = report.lines().find(|l| l.starts_with("| D1.10 |"));
        assert!(
            line.is_some_and(|l| l.contains("SKIPPED") && l.contains("pinned")),
            "D1.10 must be SKIPPED with the no-pinned-source reason"
        );
        return;
    }
    let map = [
        ("dqk15", "gauss_kronrod"),
        ("dqk21", "gauss_kronrod"),
        ("dqk31", "gauss_kronrod"),
        ("dqk41", "gauss_kronrod"),
        ("dqk51", "gauss_kronrod"),
        ("dqk61", "gauss_kronrod"),
        ("dqag", "qag"),
        ("dqage", "qag"),
        ("dqags", "qags"),
        ("dqagse", "qags"),
        ("dqagi", "qagi"),
        ("dqagie", "qagi"),
        ("dqk15i", "qagi"),
        ("dqelg", "EpsilonTable"),
        ("dqpsrt", "internal"),
    ];
    let decls: Vec<_> = table
        .lines()
        .filter_map(|l| l.split('\t').nth(1)?.strip_prefix("source_decl:"))
        .collect();
    for d in &decls {
        assert!(
            map.iter().any(|(s, _)| s == d),
            "unmapped upstream subroutine {d}"
        );
    }
    for (s, _) in map {
        assert!(decls.contains(&s), "pinned sources do not declare {s}");
    }
}

#[test]
fn forced_status_matrix_f64() -> TestResult {
    forced_status_matrix::<f64>()
}

#[test]
fn forced_status_matrix_f32() -> TestResult {
    forced_status_matrix::<f32>()
}

/// Number of callback routines in the property and deep payload matrices.
const ROUTINES: usize = 11;

/// Runs callback routine `routine`; 5 and 7 take a half line, 8 the whole line.
fn run<T: Float>(
    routine: usize,
    f: &mut dyn FnMut(T) -> T,
    lim: (T, T),
    o: &Options<T>,
) -> Result<(T, T), ricemath_quad::Error<T>> {
    let (a, b) = lim;
    let mut w = Workspace::<T, 50>::new();
    let n = *GAUSS_LEGENDRE_ORDERS.last().unwrap_or(&3);
    let pair = |r: ricemath_quad::Integral<T>| (r.value, r.abserr);
    match routine {
        0 => gauss_legendre(f, a, b, n).map(|v| (v, T::ZERO)),
        1 => gauss_kronrod(f, a, b, Pair::Gk61).map(|r| (r.result, r.abserr)),
        2 => qag(f, a, b, Pair::Gk21, o, &mut w).map(pair),
        3 => qags(f, a, b, o, &mut w).map(pair),
        4 => qags::qagp(f, a, b, &[(a + b) * T::HALF], o, &mut w).map(pair),
        5 => qagi(f, a, b, o, &mut w).map(pair),
        6 => tanh_sinh(f, a, b, o).map(pair),
        7 => exp_sinh(f, a, b, o).map(pair),
        8 => sinh_sinh(f, o).map(pair),
        9 => romberg(f, a, b, o).map(pair),
        _ => adaptive_simpson(f, a, b, o).map(pair),
    }
}

/// Route tolerances of `fresh` for the precision.
fn route_options<T: Float>() -> Options<T> {
    let mut o = Options::<T>::default();
    let (ea, er) = if T::MANTISSA_DIGITS == 53 {
        (1e-12, 1e-10)
    } else {
        (1e-5, 1e-4)
    };
    o.epsabs = T::from_f64(ea);
    o.epsrel = T::from_f64(er);
    o
}

// Given each callback routine and precision, when the integrand or the range is reflected,
// translated or scaled, then the result follows, stays positive and a density integrates to one.
fn property_matrix<T: Float>() {
    let o = route_options::<T>();
    let h = T::from_f64(0.25);
    let (c, k, s) = (T::HALF, T::from_u32(3), T::from_u32(2));
    for routine in 0..ROUTINES {
        let half_line = routine == 5 || routine == 7;
        let whole = routine == 8;
        // Base: 1 + x^2 on [1/4, 7/4]; exp(-x) on [1/4, inf); exp(-(x - 1/4)^2) on the line.
        let g = move |x: T| {
            if half_line {
                (-x).exp()
            } else if whole {
                (-(x - h) * (x - h)).exp()
            } else {
                T::ONE + x * x
            }
        };
        let (a, b) = if half_line {
            (h, T::INFINITY)
        } else {
            (h, T::from_f64(1.75))
        };
        let tol = |u: (T, T), v: (T, T)| {
            let d = (u.0 - v.0).abs().to_f64();
            let t = T::from_u32(4) * o.tolerance(u.0.abs().max(v.0.abs())) + u.1 + v.1;
            assert!(
                d <= t.to_f64(),
                "routine {routine}: {:?} vs {:?}, diff {d:e}",
                u.0.to_f64(),
                v.0.to_f64()
            );
        };
        let mut base_f = g;
        let base = run(routine, &mut base_f, (a, b), &o).unwrap();
        // Positivity: a positive integrand gives a positive result.
        assert!(base.0 > T::ZERO, "routine {routine}: positivity");
        // Symmetry: the reflected integrand over the reflected range.
        let mut refl = move |x: T| g(-x);
        tol(base, run(routine, &mut refl, (-b, -a), &o).unwrap());
        // Translation by c.
        let mut tr = move |x: T| g(x - c);
        tol(base, run(routine, &mut tr, (a + c, b + c), &o).unwrap());
        // Scaling of the values by k.
        let mut kv = move |x: T| k * g(x);
        let scaled = run(routine, &mut kv, (a, b), &o).unwrap();
        tol((k * base.0, k * base.1), scaled);
        // Scaling of the variable by s.
        let mut sv = move |x: T| g(x / s);
        let stretched = run(routine, &mut sv, (s * a, s * b), &o).unwrap();
        tol((s * base.0, s * base.1), stretched);
        // Normalization: a density integrates to one.
        let mut density = move |x: T| {
            if half_line {
                (a - x).exp()
            } else if whole {
                (-x * x).exp() / T::from_f64(core::f64::consts::PI).sqrt()
            } else {
                T::ONE / (b - a)
            }
        };
        tol(
            (T::ONE, T::ZERO),
            run(routine, &mut density, (a, b), &o).unwrap(),
        );
    }
}

#[test]
fn property_matrix_f64() {
    property_matrix::<f64>();
}

#[test]
fn property_matrix_f32() {
    property_matrix::<f32>();
}

/// Integrand that forces deep refinement, extrapolation or tail calls for `routine`.
fn deep_integrand<T: Float>(routine: usize, a: T) -> impl Fn(T) -> T {
    move |x: T| match routine {
        // Slow decay: the mapped integrand is singular at the infinite end.
        5 | 7 => T::ONE / ((T::ONE + (x - a)) * (x - a).abs().sqrt()),
        8 => T::ONE / ((T::ONE + x.abs()) * (T::ONE + x.abs()).sqrt()),
        _ => (x - a).abs().sqrt(),
    }
}

/// Result, call count, last callback coordinate and whether the bad value was returned.
type Injected<T> = (Result<(T, T), ricemath_quad::Error<T>>, usize, T, bool);

/// Runs `routine` with `bad` returned at the first call where `hit(call, x)` holds; returns
/// the result, the call count, the coordinate of the last call and whether `bad` was returned.
fn inject<T: Float>(routine: usize, bad: T, hit: &dyn Fn(usize, T) -> bool) -> Injected<T> {
    let (a, b) = (T::from_f64(0.21875), T::from_f64(1.59375));
    let lim = if routine == 5 || routine == 7 {
        (a, T::INFINITY)
    } else {
        (a, b)
    };
    let g = deep_integrand::<T>(routine, a);
    let (mut calls, mut at, mut fired) = (0, T::ZERO, false);
    let mut f = |x: T| {
        calls += 1;
        at = x;
        if !fired && hit(calls, x) {
            fired = true;
            bad
        } else {
            g(x)
        }
    };
    let r = run(routine, &mut f, lim, &route_options::<T>());
    (r, calls, at, fired)
}

fn assert_payload<T: Float>(routine: usize, bad: T, got: Injected<T>, call: Option<usize>) {
    let (result, calls, at, fired) = got;
    assert!(fired, "routine {routine}: injection point not reached");
    if let Some(call) = call {
        assert_eq!(calls, call, "routine {routine}: stopped at the bad call");
    }
    let Err(ricemath_quad::Error::NonFiniteValue { x, value }) = result else {
        panic!("routine {routine}: {result:?}");
    };
    assert_eq!(
        x.to_f64().to_bits(),
        at.to_f64().to_bits(),
        "routine {routine}: coordinate"
    );
    assert!(value.is_nan() && bad.is_nan() || value == bad);
}

// Given a NaN or signed infinity at a deep refinement, extrapolation or tail call, when the
// routine runs, then the error keeps the exact callback coordinate and value.
fn deep_payload_matrix<T: Float>() {
    let a = T::from_f64(0.21875);
    // Six or more bisections of [a, b] in f32, 1e-4 of the end point in f64.
    let near = T::from_f64(if T::MANTISSA_DIGITS == 53 {
        1e-4
    } else {
        1.375 / 64.0
    });
    for routine in 0..ROUTINES {
        let (_, total, _, _) = inject::<T>(routine, T::ZERO, &|_, _| false);
        // Each run goes past its first stage: GK panels, one DE level, the first Simpson steps.
        let first = match routine {
            6 | 7 => 21,
            9 | 10 => 9,
            _ => 61,
        };
        if routine >= 2 && routine != 8 {
            assert!(
                total > first,
                "routine {routine}: only {total} calls, not deep"
            );
        }
        for bad in [T::INFINITY, -T::INFINITY, T::from_f64(f64::NAN)] {
            // The last, a late and a middle call of the clean run.
            for call in [total, total - 1, total / 2 + 1] {
                let got = inject(routine, bad, &move |n, _| n == call);
                assert_payload(routine, bad, got, Some(call));
            }
            // Location: deep at the singular end point, or far out in the tail.
            let deep: &dyn Fn(usize, T) -> bool = match routine {
                5 | 7 => &|_, x: T| x > T::from_u32(1000),
                8 => &|_, x: T| x.abs() > T::from_u32(1000),
                2 | 3 | 4 | 6 | 10 => &move |_, x: T| x != a && (x - a).abs() < near,
                _ => continue,
            };
            let got = inject(routine, bad, deep);
            assert_payload(routine, bad, got, None);
        }
    }
}

#[test]
fn deep_payloads_f64() {
    deep_payload_matrix::<f64>();
}

#[test]
fn deep_payloads_f32() {
    deep_payload_matrix::<f32>();
}

#[test]
fn fresh_route_coverage_is_complete() {
    // Given fresh inputs, both independent routes must be present for each routine regime.
    let table = fresh_table();
    let mut pairs = std::collections::BTreeSet::new();
    let mut long_sequence = false;
    for line in table.lines().skip(3) {
        let f: Vec<_> = line.split('\t').collect();
        if !matches!(f[0], "f32" | "f64") || f[1].contains(":nodesum:") {
            continue;
        }
        let (name, regime) = f[1].split_once(':').unwrap_or((f[1], "linear"));
        if matches!(
            name,
            "qag"
                | "qags"
                | "qagp"
                | "qagi"
                | "tanh_sinh"
                | "exp_sinh"
                | "sinh_sinh"
                | "trapezoid"
                | "trapezoid_x"
                | "simpson"
                | "epsilon_table"
        ) {
            assert!(
                f[7].parse::<f64>().is_ok_and(f64::is_finite),
                "missing X: {line}"
            );
        }
        if name == "qag" {
            pairs.insert((f[0], regime, f[5]));
        }
        long_sequence |= name == "epsilon_table" && f[5].parse::<u32>().unwrap() > 50;
    }
    for kind in ["f32", "f64"] {
        for regime in ["peak", "cusp", "exp"] {
            for pair in ["15", "21", "31", "41", "51", "61"] {
                assert!(
                    pairs.contains(&(kind, regime, pair)),
                    "{kind} {regime} {pair}"
                );
            }
        }
    }
    assert!(long_sequence, "missing fresh table-compaction sequence");
}

fn qag_largest_error_trace<T: Float + 'static>() -> TestResult {
    // Given a peak and a budget for one more split, callback blocks must bisect
    // the previous partition's first largest-error segment, in both precisions.
    for pair in Pair::ALL {
        let points = pair.kronrod_points();
        let mut o = Options::<T>::default();
        o.epsabs = T::from_f64(1e-20);
        o.epsrel = T::ZERO;
        let mut previous = Vec::new();
        let mut prefix = Vec::new();
        let mut splits = 0;
        for split in 0..8 {
            o.max_evaluations = points * (2 * split + 1);
            let mut trace = Vec::new();
            let mut w = Workspace::<T, 50>::new();
            let result = qag(
                |x: T| {
                    trace.push(x);
                    T::ONE / (T::from_f64(1.0 / 64.0) + (x - T::ONE) * (x - T::ONE))
                },
                T::from_f64(0.40625),
                T::from_f64(1.78125),
                pair,
                &o,
                &mut w,
            )?;
            assert_eq!(result.evaluations as usize, trace.len());
            if split > 0 {
                assert_eq!(&trace[..prefix.len()], prefix.as_slice());
                let mut best = 0;
                for i in 1..previous.len() {
                    let a: &ricemath_quad::Segment<T> = &previous[i];
                    if a.abserr > previous[best].abserr {
                        best = i;
                    }
                }
                let parent = previous[best];
                let mid = (parent.a + parent.b) * T::HALF;
                let next = &trace[prefix.len()..];
                assert_eq!(next.len(), 2 * points as usize);
                for &x in &next[..points as usize] {
                    assert!(parent.a < x && x < mid, "{pair:?} left {x:?}");
                }
                for &x in &next[points as usize..] {
                    assert!(mid < x && x < parent.b, "{pair:?} right {x:?}");
                }
                splits += 1;
            }
            if result.status != Status::EvaluationLimit {
                break;
            }
            previous = w.segments().to_vec();
            prefix = trace;
        }
        assert!(splits > 0, "{pair:?}: no bisection observed");
    }
    Ok(())
}
#[test]
fn qag_largest_error_trace_f64() -> TestResult {
    qag_largest_error_trace::<f64>()
}
#[test]
fn qag_largest_error_trace_f32() -> TestResult {
    qag_largest_error_trace::<f32>()
}

#[test]
fn open_findings_have_dispositions() {
    // Given the findings, closures need proof and the source limit must remain open.
    let Some(text) = repository_text("docs/sverif/followups.md", "docs/sverif") else {
        return;
    };
    let Some(report) = repository_text("docs/sverif/report.md", "docs/sverif") else {
        return;
    };
    for finding in ["F1", "F2", "F4"] {
        let line = report
            .lines()
            .find(|line| line.starts_with(&format!("| {finding} |")))
            .expect("missing finding");
        assert!(line.contains("CLOSED") && line.contains('`'));
        assert!(!text.contains(&format!("| {finding} | OPEN")));
    }
    assert!(text.contains("KEY_TAIL: SVERIF-FIX-R4-5-PINNED-SOURCE-RUN"));
    assert!(text.contains("DISPOSITION: OPEN"));
    assert!(text.contains("BLOCKER:") && text.contains("PROOF:"));
    assert!(text.contains("F3") && text.contains("D1.10"));
}

#[test]
fn recheck_grade_matches_open_findings() {
    // Given the recheck report, its final grade must match its explicitly open findings.
    let Some(report) = repository_text("docs/sverif/report.md", "docs/sverif") else {
        return;
    };
    let Some(followups) = repository_text("docs/sverif/followups.md", "docs/sverif") else {
        return;
    };
    let mut grade = "A";
    let mut findings = 0;
    for line in report
        .lines()
        .filter(|line| line.starts_with("| F") && !line.starts_with("| Finding |"))
    {
        let fields: Vec<_> = line.split('|').map(str::trim).collect();
        assert_eq!(fields.len(), 6);
        findings += 1;
        if fields[2] == "OPEN" {
            assert!(["A", "B", "C", "D", "F"].contains(&fields[3]));
            grade = grade.max(fields[3]);
            assert!(
                followups.contains(fields[1]),
                "open finding needs a follow-up"
            );
        } else {
            assert_eq!(fields[2], "CLOSED");
            assert!(
                line.contains('`'),
                "closed finding needs executable evidence"
            );
        }
    }
    assert_eq!(findings, 4);
    let last = report.lines().last().expect("report final line");
    let fields: Vec<_> = last.split_whitespace().collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0], "SVERIF:");
    assert_eq!(fields[1], grade);
    assert_eq!(fields[3], "0d5b2c68d7e2888b4af56eae91793a07bef00af1");
}
