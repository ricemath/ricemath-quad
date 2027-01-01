//! `trapezoid_u` and `simpson_u`: the value is the plain result bit for bit, and the standard
//! deviation equals the exact slope (the rules are linear in `y`) times the input deviation.

use ricemath_quad::sampled::{simpson, simpson_u, trapezoid, trapezoid_u};

type Plain = fn(&[f64], f64) -> Result<f64, ricemath_quad::Error<f64>>;
type Form = fn(&[f64], &[f64], f64) -> Result<(f64, f64), ricemath_quad::Error<f64>>;

fn check(plain: Plain, form: Form) {
    for n in 2..=9_usize {
        let y: Vec<f64> = (0..n)
            .map(|i| {
                0.5 + f64::from(u32::try_from(i * i).unwrap()) * 0.25
                    - f64::from(u32::try_from(i).unwrap())
            })
            .collect();
        for dx in [0.5_f64, -2.0] {
            let base = plain(&y, dx).unwrap();
            for i in 0..n {
                let mut bumped = y.clone();
                bumped[i] += 1.0;
                let slope = plain(&bumped, dx).unwrap() - base;
                let mut u = vec![0.0; n];
                u[i] = 0.01;
                let (v, s) = form(&y, &u, dx).unwrap();
                assert_eq!(v.to_bits(), base.to_bits(), "value n={n}");
                assert!(
                    (s - 0.01 * slope.abs()).abs() <= 1e-12,
                    "n={n} i={i} {s} {slope}"
                );
            }
        }
    }
}

#[test]
fn trapezoid_u_matches_the_slope_and_the_plain_value() {
    check(trapezoid, trapezoid_u);
}

#[test]
fn simpson_u_matches_the_slope_and_the_plain_value() {
    check(simpson, simpson_u);
}

#[test]
fn bad_input_is_an_error() {
    assert!(trapezoid_u(&[1.0, 2.0], &[0.1], 1.0).is_err());
    assert!(simpson_u(&[1.0, 2.0, 3.0], &[0.1, -0.1, 0.1], 1.0).is_err());
}
