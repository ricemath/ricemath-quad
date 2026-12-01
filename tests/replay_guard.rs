#![expect(
    clippy::unnecessary_wraps,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! The replay helpers reject wrong results: each test gives them a broken function and expects
//! the panic with the list of failed rows. The helpers for routines, sampled data and sequences
//! are also shown to accept a correct answer, made here from the seed rules.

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

use common::catalog::Class;
use common::replay::{
    Case, Probe, replay_gauss_legendre, replay_kronrod, replay_routine, replay_samples,
    replay_sequences,
};
use ricemath_quad::{Error, Float, Integral, Options, Pair, Status, gauss_kronrod, gauss_legendre};

/// A reference integrator for the guard tests: 64 panels of the 20-point Gauss-Legendre rule
/// for the smooth problems (converged), else one panel with status `EvaluationLimit`.
fn panels<T: Float>(
    c: &Case<'_, T>,
    p: &Probe<'_, T>,
    o: &Options<T>,
) -> Result<Integral<T>, Error<T>> {
    let smooth = c.problem.class == Class::Smooth;
    let n = if smooth { 64 } else { 1 };
    let h = (c.b - c.a) / T::from_u32(n);
    let mut value = T::ZERO;
    for i in 0..n {
        let lo = c.a + T::from_u32(i) * h;
        let hi = if i + 1 == n { c.b } else { lo + h };
        value += gauss_legendre(|x| p.f(x), lo, hi, 20)?;
    }
    Ok(Integral {
        value,
        abserr: T::HALF * o.tolerance(value),
        evaluations: 20 * n,
        steps: n,
        status: if smooth {
            Status::Converged
        } else {
            Status::EvaluationLimit
        },
    })
}

#[test]
fn the_routine_helper_accepts_a_correct_answer() {
    let r = replay_routine::<f64, _>("romberg", panels);
    assert_eq!(r.converged_rows, 22);
    let r = replay_routine::<f32, _>("romberg", panels);
    assert!(r.converged_rows > 0);
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_off_by_a_small_factor_fails() {
    replay_routine::<f64, _>("romberg", |c, p, o| {
        panels(c, p, o).map(|mut r| {
            r.value *= 1.0 + 1e-8;
            r
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_evaluation_count_fails() {
    replay_routine::<f64, _>("adaptive_simpson", |c, p, o| {
        panels(c, p, o).map(|mut r| {
            r.evaluations += 1;
            r
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_missing_convergence_fails() {
    replay_routine::<f32, _>("romberg", |c, p, o| {
        panels(c, p, o).map(|mut r| {
            r.status = Status::Roundoff;
            r
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn too_many_evaluations_fail() {
    replay_routine::<f64, _>("qag", |c, p, o| {
        let mut r = panels(c, p, o)?;
        for _ in 0..o.max_evaluations {
            p.f(c.a);
        }
        r.evaluations += o.max_evaluations;
        Ok(r)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_gauss_legendre_value_fails() {
    replay_gauss_legendre::<f64, _>(5, |c, p| gauss_legendre(|x| p.f(x), c.a, c.b, 6));
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_kronrod_estimate_fails() {
    replay_kronrod::<f32, _>("gk21", |c, p| {
        gauss_kronrod(|x| p.f(x), c.a, c.b, Pair::Gk21).map(|mut r| {
            r.abserr *= 4.0;
            r
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_kronrod_pair_fails() {
    replay_kronrod::<f64, _>("gk31", |c, p| {
        gauss_kronrod(|x| p.f(x), c.a, c.b, Pair::Gk41)
    });
}

fn trapezoid<T: Float>(s: &common::replay::SampleCase<T>) -> Result<T, Error<T>> {
    let mut sum = T::ZERO;
    for i in 1..s.y.len() {
        let d = match s.dx {
            Some(dx) => dx,
            None => s.x[i] - s.x[i - 1],
        };
        sum += d * (s.y[i - 1] + s.y[i]) * T::HALF;
    }
    Ok(sum)
}

#[test]
fn the_sample_helper_accepts_a_correct_trapezoid() {
    assert_eq!(replay_samples::<f64, _>("trapezoid", trapezoid), 64);
    assert_eq!(replay_samples::<f32, _>("trapezoid_x", trapezoid), 40);
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_trapezoid_for_simpson_fails() {
    replay_samples::<f64, _>("simpson", trapezoid);
}

#[test]
#[should_panic(expected = "failed rows")]
fn the_last_term_is_not_the_limit() {
    replay_sequences::<f64, _>(|terms| (terms[terms.len() - 1], 0.0));
}
