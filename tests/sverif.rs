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
        if *ty != kind {
            continue;
        }
        let (a, b, p) = (
            T::from_f64(a.parse()?),
            T::from_f64(b.parse()?),
            T::from_f64(p.parse()?),
        );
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
        let f = |x: T| x + p;
        let mut w = Workspace::<T, 50>::new();
        let integral = match *name {
            "qag" => Some(qag(f, a, b, pair, &o, &mut w)?),
            "qags" => Some(qags(f, a, b, &o, &mut w)?),
            "qagp" => Some(qags::qagp(f, a, b, &[(a + b) * T::HALF], &o, &mut w)?),
            "tanh_sinh" => Some(tanh_sinh(f, a, b, &o)?),
            "romberg" => Some(romberg(f, a, b, &o)?),
            "adaptive_simpson" => Some(adaptive_simpson(f, a, b, &o)?),
            "qagi" | "exp_sinh" => {
                let bound = if a.is_finite() { a } else { b };
                let tail =
                    |x: T| T::ONE / ((T::ONE + (x - bound).abs()) * (T::ONE + (x - bound).abs()));
                Some(if *name == "qagi" {
                    qagi(tail, a, b, &o, &mut w)?
                } else {
                    exp_sinh(tail, a, b, &o)?
                })
            }
            "sinh_sinh" => Some(sinh_sinh(|x: T| T::ONE / (T::ONE + (x - p) * (x - p)), &o)?),
            _ => None,
        };
        let value = if let Some(r) = integral {
            assert_eq!(r.status, Status::Converged, "{line}: {r:?}");
            assert!(
                r.abserr <= T::from_f64(2.0) * o.tolerance(r.value),
                "{line}"
            );
            r.value
        } else {
            scalar(name, (a, b, p, n, pair))?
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
fn scalar<T: Float + 'static>(name: &str, point: (T, T, T, u32, Pair)) -> TestResult<T> {
    let (a, b, p, n, pair) = point;
    let f = |x: T| x + p;
    let y: Vec<T> = (0..n).map(|i| T::from_u32(i + 1)).collect();
    let x: Vec<T> = (0..n).map(|i| T::from_u32(i) * p).collect();
    Ok(match name {
        "gauss_legendre" => gauss_legendre(f, a, b, n)?,
        "gauss_kronrod" => gauss_kronrod(f, a, b, pair)?.result,
        "trapezoid" => trapezoid(&y, p)?,
        "trapezoid_x" => trapezoid_x(&x, &y)?,
        "simpson" => simpson(&y, p)?,
        "epsilon_table" => {
            let mut table = EpsilonTable::<T>::new();
            let mut value = T::ZERO;
            for i in 0..12 {
                let r = table.push(p + T::from_f64(0.75).powf(T::from_u32(i)));
                assert!(r.abserr >= T::ZERO && !r.abserr.is_nan());
                value = r.value;
            }
            value
        }
        _ => return Err("unknown routine".into()),
    })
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
#[ignore = "SVERIF F1: finite large bounds overflow the rule midpoint"]
fn large_finite_midpoint() -> TestResult {
    let a = f64::MAX * 0.75;
    let b = f64::MAX * 0.875;
    let r = gauss_legendre(|x| x / f64::MAX, a, b, 1)?;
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
