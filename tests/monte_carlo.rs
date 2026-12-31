//! Fixed-seed Monte Carlo checks of sampled-data uncertainty propagation.
//!
//! Each perturbation is independently either -u or +u with equal probability,
//! hence has mean zero and variance u^2. The simulation integrates the perturbed
//! data directly; it never calls an uncertainty or weight routine for its oracle.

use ricemath_quad::sampled::{
    integral_u_cov, integral_u_with_common, simpson_x_u, trapezoid_x_u, trapezoid_xy_u,
};

const DRAWS: u32 = 65_536;

struct Random(u64);

impl Random {
    fn sign(&mut self) -> f64 {
        // Same xorshift recurrence as tests/properties.rs; no external RNG.
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        if self.0 & 1 == 0 { -1.0 } else { 1.0 }
    }
}

fn monte_carlo(label: &str, predicted: (f64, f64), mut draw: impl FnMut(&mut Random) -> f64) {
    let mut rng = Random(0x6d63_6175_6469_7401);
    let (mut sum, mut squares) = (0.0, 0.0);
    for _ in 0..DRAWS {
        let delta = draw(&mut rng) - predicted.0;
        sum += delta;
        squares += delta * delta;
    }
    let mean = sum / f64::from(DRAWS);
    let variance = (squares - sum * mean) / f64::from(DRAWS - 1);
    let measured = libm::sqrt(variance.max(0.0));
    let roundoff = 128.0 * f64::EPSILON * (1.0 + predicted.0.abs());
    // At this draw count, 3% allows sampling error while rejecting a wrong
    // derivative. The mean bound is six standard errors plus rounding error.
    assert!(
        (measured - predicted.1).abs() <= 0.03 * predicted.1 + roundoff,
        "{label}: Monte Carlo std_dev={measured:e}, predicted={:e}",
        predicted.1
    );
    assert!(
        mean.abs() <= 6.0 * predicted.1 / libm::sqrt(f64::from(DRAWS)) + roundoff,
        "{label}: Monte Carlo mean differs from predicted integral by {mean:e}"
    );
}

fn trapezoid(x: &[f64], y: &[f64]) -> f64 {
    x.windows(2)
        .zip(y.windows(2))
        .map(|(x, y)| (x[1] - x[0]) * (y[0] + y[1]) / 2.0)
        .sum()
}

fn parabola(x: &[f64], y: &[f64], a: f64, b: f64) -> f64 {
    // Independently integrate the Lagrange basis polynomials. This derives the
    // oracle from polynomial integration, not the production Simpson weights.
    (0..3)
        .map(|i| {
            let j = (i + 1) % 3;
            let k = (i + 2) % 3;
            let integral = (b * b * b - a * a * a) / 3.0 - (x[j] + x[k]) * (b * b - a * a) / 2.0
                + x[j] * x[k] * (b - a);
            y[i] * integral / ((x[i] - x[j]) * (x[i] - x[k]))
        })
        .sum()
}

fn simpson(x: &[f64], y: &[f64]) -> f64 {
    if x.len() == 2 {
        return trapezoid(x, y);
    }
    let mut area = 0.0;
    for start in (0..x.len() - 2).step_by(2) {
        area += parabola(
            &x[start..start + 3],
            &y[start..start + 3],
            x[start],
            x[start + 2],
        );
    }
    if x.len() % 2 == 0 {
        let n = x.len();
        area += parabola(&x[n - 3..], &y[n - 3..], x[n - 2], x[n - 1]);
    }
    area
}

#[test]
fn monte_carlo_independent_sample_uncertainties() {
    // Given uneven grids, including two points and an odd final interval,
    // when independent samples are simulated, then both _u results agree.
    let x = [-1.0, -0.75, 0.5, 2.0, 3.0];
    let y = [-2.0, 3.0, 1.0, -4.0, 5.0];
    let u = [0.03, 0.11, 0.0, 0.07, 0.19];
    for n in 2..=x.len() {
        for use_simpson in [false, true] {
            let mut work = [0.0; 5];
            let predicted = if use_simpson {
                simpson_x_u(&x[..n], &y[..n], &u[..n], &mut work[..n]).unwrap()
            } else {
                trapezoid_x_u(&x[..n], &y[..n], &u[..n]).unwrap()
            };
            monte_carlo(&format!("n={n}, Simpson={use_simpson}"), predicted, |rng| {
                let perturbed: Vec<_> = y[..n]
                    .iter()
                    .zip(&u)
                    .map(|(y, u)| y + u * rng.sign())
                    .collect();
                if use_simpson {
                    simpson(&x[..n], &perturbed)
                } else {
                    trapezoid(&x[..n], &perturbed)
                }
            });
        }
    }
}

#[test]
fn monte_carlo_coordinate_derivatives() {
    // Given uncertainty at each endpoint and interior coordinate separately,
    // when coordinates are simulated, then each squared derivative is checked.
    let x = [-1.0, -0.75, 0.5, 2.0, 3.0];
    let y = [-2.0, 3.0, 1.0, -4.0, 5.0];
    for n in [2, 5] {
        for active in 0..=n {
            let mut ux = [0.0; 5];
            let mut uy = [0.0; 5];
            for i in 0..n {
                if active == n || i == active {
                    ux[i] = 0.0001;
                }
                if active == n {
                    uy[i] = 0.03;
                }
            }
            let predicted = trapezoid_xy_u(&x[..n], &ux[..n], &y[..n], &uy[..n]).unwrap();
            monte_carlo(&format!("n={n}, active={active}"), predicted, |rng| {
                let px: Vec<_> = x[..n]
                    .iter()
                    .zip(&ux)
                    .map(|(x, u)| x + u * rng.sign())
                    .collect();
                let py: Vec<_> = y[..n]
                    .iter()
                    .zip(&uy)
                    .map(|(y, u)| y + u * rng.sign())
                    .collect();
                // The bounded perturbations keep coordinates strictly rising.
                // With both x and y uncertain, second-order terms are tiny at
                // this coordinate scale compared with the 3% sampling bound.
                trapezoid(&px, &py)
            });
        }
    }
}

#[test]
fn monte_carlo_correlated_and_common_uncertainties() {
    // Given signed weights and correlated samples, when independent latent
    // perturbations are mixed, then the covariance and common _u calls agree.
    let y = [2.0, -1.0, 4.0];
    let independent = [0.03, 0.11, 0.07];
    let common = 0.13;
    let loading = [0.2, -0.3, 0.1];
    for weights in [[0.5, -1.5, 2.0], [0.5, -1.5, 1.0]] {
        let predicted = integral_u_with_common(&weights, &y, &independent, common).unwrap();
        monte_carlo(
            "common offset (including zero weight sum)",
            predicted,
            |rng| {
                let offset = common * rng.sign();
                weights
                    .iter()
                    .zip(y.iter().zip(independent))
                    .map(|(w, (y, u))| w * (y + u * rng.sign() + offset))
                    .sum()
            },
        );
        let mut covariance = [0.0; 9];
        for i in 0..3 {
            for j in 0..3 {
                covariance[3 * i + j] = loading[i] * loading[j];
                if i == j {
                    covariance[3 * i + j] += independent[i] * independent[i];
                }
            }
        }
        let predicted = integral_u_cov(&weights, &y, &covariance).unwrap();
        monte_carlo("positive and negative covariance", predicted, |rng| {
            let shared = rng.sign();
            (0..3)
                .map(|i| weights[i] * (y[i] + independent[i] * rng.sign() + loading[i] * shared))
                .sum()
        });
    }
}

#[test]
fn monte_carlo_exact_inputs_have_zero_uncertainty() {
    // Given exact inputs, when the same data is simulated, then all five
    // uncertainty APIs return zero and the Monte Carlo spread is zero.
    let x = [0.0_f64, 1.0, 3.0];
    let y = [1.0, 2.0, 4.0];
    let weights = [0.5, 1.5, 1.0];
    let mut work = [0.0; 3];
    for predicted in [
        trapezoid_x_u(&x, &y, &[0.0; 3]).unwrap(),
        trapezoid_xy_u(&x, &[0.0; 3], &y, &[0.0; 3]).unwrap(),
        integral_u_cov(&weights, &y, &[0.0; 9]).unwrap(),
        integral_u_with_common(&weights, &y, &[0.0; 3], 0.0).unwrap(),
    ] {
        assert_eq!(predicted.1.to_bits(), 0.0_f64.to_bits());
        monte_carlo("exact trapezoid", predicted, |_| trapezoid(&x, &y));
    }
    let predicted = simpson_x_u(&x, &y, &[0.0; 3], &mut work).unwrap();
    assert_eq!(predicted.1.to_bits(), 0.0_f64.to_bits());
    monte_carlo("exact Simpson", predicted, |_| simpson(&x, &y));
}
