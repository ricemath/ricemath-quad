//! Independent fresh points and explicit regression witnesses for the verification report.
#[path = "sampled.rs"]
mod sampled_validation;
use ricemath_quad::{
    adaptive_simpson, exp_sinh, gauss_kronrod, gauss_legendre, qag, qagi, qags, romberg, simpson,
    sinh_sinh, tanh_sinh, trapezoid, trapezoid_x, EpsilonTable, Float, Options, Pair, Status,
    Workspace,
};
type TestResult<T = ()> = Result<T, Box<dyn core::error::Error>>;
fn fresh<T: Float + 'static>(kind: &str) -> TestResult {
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(3)
    {
        let fields: Vec<_> = line.split('\t').collect();
        let [ty, name, a, b, p, n, oracle, upstream, mp, tol] = fields.as_slice() else {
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
    let table = include_str!("sverif/generated/fresh_points.tsv");
    assert!(table
        .lines()
        .nth(2)
        .is_some_and(|l| l.contains("\tmpmath\ttol")));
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
            if calls == 3 {
                f64::INFINITY
            } else {
                x
            }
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
                if calls == 3 {
                    bad
                } else {
                    T::ONE
                }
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
    assert!(table
        .lines()
        .next()
        .is_some_and(|l| l.contains("mpmath 1.3.0 scipy 1.16.3")));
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
