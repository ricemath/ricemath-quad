//! Independent fresh points and explicit regression witnesses for the verification report.
#[expect(
    clippy::elidable_lifetime_names,
    clippy::float_cmp,
    clippy::std_instead_of_core,
    clippy::too_many_lines,
    clippy::unreadable_literal,
    dead_code,
    unreachable_pub,
    reason = "shared fixture replay helpers retain their existing lint baseline"
)]
mod common;
use ricemath_quad::{
    EpsilonTable, Float, Options, Pair, Status, Workspace, adaptive_simpson, exp_sinh,
    gauss_kronrod, gauss_legendre, qag, qagi, qags, romberg, simpson, sinh_sinh, tanh_sinh,
    trapezoid, trapezoid_x,
};
type TestResult = Result<(), Box<dyn core::error::Error>>;

fn fresh<T: Float>(kind: &str) -> TestResult {
    // Exercise the common replay route contract as well as the new independent points.
    common::replay::replay_samples::<T, _>("simpson", |s| simpson(&s.y, s.dx.unwrap_or(T::ONE)));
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
        let route = common::replay::read_cases::<T>()
            .into_iter()
            .find(|c| c.routine == "qags")
            .ok_or("missing route options")?;
        o.epsabs = T::from_f64(route.epsabs);
        o.epsrel = T::from_f64(route.epsrel);
        let f = |x: T| x + p;
        let mut w = Workspace::<T, 50>::new();
        let integral = match *name {
            "qag" => Some(qag(f, a, b, pair, &o, &mut w)?),
            "qags" => Some(qags(f, a, b, &o, &mut w)?),
            "qagp" => Some(qags::qagp(
                f,
                a,
                b,
                &[(a + b) * T::HALF],
                &o,
                &mut w,
            )?),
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
            let y: Vec<T> = (0..n).map(|i| T::from_u32(i + 1)).collect();
            let x: Vec<T> = (0..n).map(|i| T::from_u32(i) * p).collect();
            match *name {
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
            }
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
    let expected = (b - a) * 0.8125;
    assert!((r - expected).abs() <= 64.0 * f64::EPSILON * expected);
    Ok(())
}

#[test]
fn later_nonfinite_callback_payload() -> TestResult {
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
    Ok(())
}
