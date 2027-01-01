//! `trapezoid_u` and `simpson_u`: the value is the plain result bit for bit, and the standard
//! deviation equals the exact slope (the rules are linear in `y`) times the input deviation.

mod common;

use ricemath_quad::Float;
use ricemath_quad::sampled::{simpson, simpson_u, trapezoid, trapezoid_u};

type Plain<T> = fn(&[T], T) -> Result<T, ricemath_quad::Error<T>>;
type Form<T> = fn(&[T], &[T], T) -> Result<(T, T), ricemath_quad::Error<T>>;

fn check<T: Float>(plain: Plain<T>, form: Form<T>) {
    for n in 1..=9_usize {
        let y: Vec<T> = (0..n)
            .map(|i| {
                T::HALF + T::from_u32(u32::try_from(i * i).unwrap()) * T::from_f64(0.25)
                    - T::from_u32(u32::try_from(i).unwrap())
            })
            .collect();
        for dx in [T::HALF, T::from_f64(-2.0), T::ZERO] {
            let base = plain(&y, dx).unwrap();
            let mut variance = 0.0;
            for i in 0..n {
                let mut bumped = y.clone();
                bumped[i] += T::ONE;
                let slope = plain(&bumped, dx).unwrap() - base;
                let mut u = vec![T::ZERO; n];
                u[i] = T::from_f64(0.01);
                let (v, s) = form(&y, &u, dx).unwrap();
                assert_eq!(v.to_f64().to_bits(), base.to_f64().to_bits(), "value n={n}");
                assert!(
                    (s.to_f64() - u[i].to_f64() * slope.to_f64().abs()).abs()
                        <= 8.0 * T::EPSILON.to_f64(),
                    "n={n} i={i} {s} {slope}"
                );
                variance += (u[i].to_f64() * slope.to_f64()).powi(2);
            }
            let (value, deviation) = form(&y, &vec![T::from_f64(0.01); n], dx).unwrap();
            assert_eq!(value.to_f64().to_bits(), base.to_f64().to_bits());
            assert!((deviation.to_f64() - variance.sqrt()).abs() <= 8.0 * T::EPSILON.to_f64());
        }
    }
}

#[test]
fn trapezoid_u_matches_the_slope_and_the_plain_value() {
    check::<f64>(trapezoid, trapezoid_u);
}

#[test]
fn simpson_u_matches_the_slope_and_the_plain_value() {
    check::<f64>(simpson, simpson_u);
}

#[test]
fn bad_input_is_an_error() {
    assert!(trapezoid_u(&[1.0, 2.0], &[0.1], 1.0).is_err());
    assert!(simpson_u(&[1.0, 2.0, 3.0], &[0.1, -0.1, 0.1], 1.0).is_err());
}

#[test]
fn native_f32_forms_match_analytic_slopes_and_plain_values() {
    check::<f32>(trapezoid, trapezoid_u);
    check::<f32>(simpson, simpson_u);
}

fn fixture_values<T: Float>() {
    for sample in common::replay::read_samples::<T>() {
        let (plain, form): (Plain<T>, Form<T>) = match sample.rule.as_str() {
            "trapezoid" => (trapezoid, trapezoid_u),
            "simpson" => (simpson, simpson_u),
            _ => continue,
        };
        let dx = sample.dx.unwrap();
        let expected = plain(&sample.y, dx).unwrap();
        for deviation in [T::ZERO, T::from_f64(0.1)] {
            let uncertainties = vec![deviation; sample.y.len()];
            let (actual, uncertainty) = form(&sample.y, &uncertainties, dx).unwrap();
            assert_eq!(actual.to_f64().to_bits(), expected.to_f64().to_bits());
            assert!(uncertainty.is_finite() && uncertainty >= T::ZERO);
            if deviation == T::ZERO {
                assert_eq!(uncertainty, T::ZERO);
            }
        }
    }
}

#[test]
fn fixture_values_are_bit_identical_in_both_precisions() {
    fixture_values::<f64>();
    fixture_values::<f32>();
}

#[test]
fn task_inventory_has_forms_or_specific_reasons() {
    let text = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms/sampled.tsv"),
    )
    .unwrap();
    for (name, expected) in [
        ("trapezoid", "yes"),
        ("simpson", "yes"),
        ("cumulative_trapezoid", "-"),
        ("weights_between", "-"),
        ("integral_u_with_common", "-"),
    ] {
        let row = text
            .lines()
            .find(|line| line.split('\t').next() == Some(name))
            .unwrap();
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields[3], expected, "{name}");
        if expected == "-" {
            assert!(fields[8].contains("uncertain:"), "{name}");
            assert!(!fields[8].contains("to do"), "{name}");
        }
    }
}
