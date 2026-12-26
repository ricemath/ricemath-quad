//! Numeric checks of the derivations in `docs/methods/`: each test takes the starting
//! equation or the closed form of a derivation and compares it with the code.

use ricemath_quad::cubature::{
    genz_malik_rule, tetrahedron_gauss, tetrahedron_sym2, triangle_gauss, triangle_sym2,
};
use ricemath_quad::sampled::{
    cumulative_simpson_x, peak_area_with_baseline, weights_between, weights_simpson_x,
};
use ricemath_quad::{Options, adaptive_simpson, exp_sinh, romberg, sinh_sinh, tanh_sinh};

/// A map x(t) and the value of its derivative at one t, from the formula of the derivation.
type Map = (fn(f64) -> f64, f64);

fn near(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "got {got}, want {want}");
}

/// Mean over [-1, 1]^n of the monomials of the derivation of `genz_malik_rule`, n = 2 to 8.
#[test]
fn genz_malik_moment_equations() {
    for k in 2..=8_u32 {
        let r = genz_malik_rule::<f64>(usize::try_from(k).unwrap()).unwrap();
        let (a, b, c) = (r.a, r.b, r.c);
        let n = f64::from(k);
        let vertices = f64::from(1_u32 << k);
        let np = 4.0 * (n - 1.0);
        let v5 = r.w7[4] * vertices;
        let [w1, w2, w3, w4, w5] = r.w7;
        near(
            w1 + 2.0 * n * (w2 + w3) + 2.0 * n * (n - 1.0) * w4 + vertices * w5,
            1.0,
            1e-13,
        );
        near(
            2.0 * a * w2 + 2.0 * b * w3 + np * b * w4 + c * v5,
            1.0 / 3.0,
            1e-13,
        );
        near(
            2.0 * a * a * w2 + 2.0 * b * b * w3 + np * b * b * w4 + c * c * v5,
            0.2,
            1e-13,
        );
        near(4.0 * b * b * w4 + c * c * v5, 1.0 / 9.0, 1e-13);
        near(c * c * c * v5, 1.0 / 27.0, 1e-13);
        near(4.0 * b * b * b * w4 + c * c * c * v5, 1.0 / 15.0, 1e-13);
        near(
            2.0 * a.powi(3) * w2 + 2.0 * b.powi(3) * w3 + np * b.powi(3) * w4 + c.powi(3) * v5,
            1.0 / 7.0,
            1e-13,
        );
        // the embedded rule of degree 5
        let [q1, q2, q3, p4] = r.w5;
        near(
            q1 + 2.0 * n * (q2 + q3) + 2.0 * n * (n - 1.0) * p4,
            1.0,
            1e-13,
        );
        near(2.0 * a * q2 + 2.0 * b * q3 + np * b * p4, 1.0 / 3.0, 1e-13);
        near(
            2.0 * a * a * q2 + 2.0 * b * b * q3 + np * b * b * p4,
            0.2,
            1e-13,
        );
        near(4.0 * b * b * p4, 1.0 / 9.0, 1e-13);
    }
}

/// The fourth difference of g(t) = t^4 is 2 b (b - a) (second-derivative parts cancel).
#[test]
fn genz_malik_fourth_difference() {
    let r = genz_malik_rule::<f64>(3).unwrap();
    let g = |t: f64| t.powi(4);
    let f2 = g(r.a.sqrt()) + g(-r.a.sqrt());
    let f3 = g(r.b.sqrt()) + g(-r.b.sqrt());
    near(f3 - (r.b / r.a) * f2, 2.0 * r.b * (r.b - r.a), 1e-14);
    // a pure quadratic gives 0
    let q = |t: f64| 3.0 * t * t + 1.0;
    let d = (q(r.b.sqrt()) + q(-r.b.sqrt()) - 2.0 * q(0.0))
        - (r.b / r.a) * (q(r.a.sqrt()) + q(-r.a.sqrt()) - 2.0 * q(0.0));
    near(d, 0.0, 1e-14);
}

const TRI: [[f64; 2]; 3] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
const TET: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, 1.0],
];

/// Means of the barycentric monomials: i! j! 2!/(i + j + 2)! on the triangle.
#[test]
fn simplex_rules_match_the_moments() {
    near(triangle_sym2(|x, _| x * x, TRI).unwrap(), 1.0 / 12.0, 1e-15);
    near(triangle_sym2(|x, y| x * y, TRI).unwrap(), 1.0 / 24.0, 1e-15);
    near(
        tetrahedron_sym2(|x, _, _| x * x, TET).unwrap(),
        1.0 / 60.0,
        1e-15,
    );
    near(
        tetrahedron_sym2(|x, y, _| x * y, TET).unwrap(),
        1.0 / 120.0,
        1e-15,
    );
    // order 3: total degree 4 on the triangle, 3 on the tetrahedron
    near(
        triangle_gauss(|x, _| x.powi(4), TRI, 3).unwrap(),
        1.0 / 30.0,
        1e-15,
    );
    near(
        triangle_gauss(|x, y| x * x * y * y, TRI, 3).unwrap(),
        1.0 / 180.0,
        1e-15,
    );
    near(
        tetrahedron_gauss(|x, _, _| x.powi(3), TET, 3).unwrap(),
        1.0 / 120.0,
        1e-15,
    );
    near(
        tetrahedron_gauss(|x, y, _| x * x * y, TET, 3).unwrap(),
        1.0 / 360.0,
        1e-15,
    );
}

/// Adaptive Simpson: for x^4 on [0, 1], S1 = 5/24 and S2 + (S2 - S1)/15 is exact.
#[test]
fn simpson_richardson_step() {
    let f = |x: f64| x.powi(4);
    let s = |a: f64, b: f64| (b - a) / 6.0 * (f(a) + 4.0 * f(f64::midpoint(a, b)) + f(b));
    let s1 = s(0.0, 1.0);
    near(s1, 5.0 / 24.0, 1e-15);
    let s2 = s(0.0, 0.5) + s(0.5, 1.0);
    near(s2 + (s2 - s1) / 15.0, 0.2, 1e-15);
    let r = adaptive_simpson(f, 0.0, 1.0, &Options::default()).unwrap();
    near(r.value, 0.2, 1e-13);
}

/// Romberg: T(1, 1) = T1 + (T1 - T0)/3 is exact for x^2 on [0, 1].
#[test]
fn romberg_first_extrapolation() {
    let (t0, t1) = (0.5_f64, 0.375_f64);
    near(t1 + (t1 - t0) / 3.0, 1.0 / 3.0, 1e-15);
    let r = romberg(|x: f64| x * x, 0.0, 1.0, &Options::default()).unwrap();
    near(r.value, 1.0 / 3.0, 1e-13);
}

/// The derivatives x'(t) of the three maps, by central differences, and the integrals.
#[test]
fn double_exponential_maps() {
    let pi2 = core::f64::consts::FRAC_PI_2;
    let h = 1e-5;
    for t in [-1.2_f64, 0.0, 0.7, 1.5] {
        let u = pi2 * t.sinh();
        let maps: [Map; 3] = [
            (
                |t| (core::f64::consts::FRAC_PI_2 * t.sinh()).exp(),
                pi2 * t.cosh() * u.exp(),
            ),
            (
                |t| (core::f64::consts::FRAC_PI_2 * t.sinh()).sinh(),
                pi2 * t.cosh() * u.cosh(),
            ),
            (
                |t| (core::f64::consts::FRAC_PI_2 * t.sinh()).tanh(),
                pi2 * t.cosh() / (u.cosh() * u.cosh()),
            ),
        ];
        for (x, dx) in maps {
            let numeric = (x(t + h) - x(t - h)) / (2.0 * h);
            near(numeric / dx, 1.0, 1e-7);
        }
    }
    let o = Options::default();
    near(
        exp_sinh(|x: f64| (-x).exp(), 0.0, f64::INFINITY, &o)
            .unwrap()
            .value,
        1.0,
        1e-9,
    );
    near(
        sinh_sinh(|x: f64| (-x * x).exp(), &o).unwrap().value,
        core::f64::consts::PI.sqrt(),
        1e-9,
    );
    near(
        tanh_sinh(|x: f64| x * x, 0.0, 1.0, &o).unwrap().value,
        1.0 / 3.0,
        1e-10,
    );
}

/// Parabola weights: the pair (h0, h1) = (1, 2) gives [0, 9/4, 3/4]; all are exact for x^2.
#[test]
fn simpson_weights_are_exact_for_parabolas() {
    let mut w = [0.0_f64; 3];
    weights_simpson_x(&[0.0, 1.0, 3.0], &mut w).unwrap();
    near(w[0], 0.0, 1e-15);
    near(w[1], 2.25, 1e-15);
    near(w[2], 0.75, 1e-15);
    for x in [
        &[0.0_f64, 1.0, 3.0, 4.0, 7.0][..],
        &[0.0, 1.0, 3.0, 4.0, 7.0, 8.5][..],
        &[0.0, 0.5, 2.0, 3.0][..],
    ] {
        let mut w = vec![0.0_f64; x.len()];
        weights_simpson_x(x, &mut w).unwrap();
        let last = x[x.len() - 1];
        let q: f64 = w.iter().zip(x).map(|(w, x)| w * x * x).sum();
        near(q, last.powi(3) / 3.0, 1e-12);
        let l: f64 = w.iter().zip(x).map(|(w, x)| w * x).sum();
        near(l, last * last / 2.0, 1e-12);
        near(w.iter().sum::<f64>(), last, 1e-12);
    }
    let x = [0.0_f64, 1.0, 3.0, 4.0, 7.0];
    let y: Vec<f64> = x.iter().map(|v| v * v).collect();
    let mut out = [0.0_f64; 5];
    cumulative_simpson_x(&x, &y, &mut out).unwrap();
    for (o, x) in out.iter().zip(x) {
        near(*o, x.powi(3) / 3.0, 1e-12);
    }
}

/// Cut-strip weights, the example of the derivation, and the peak area.
#[test]
fn between_weights_and_peak_area() {
    let mut w = [0.0_f64; 3];
    weights_between(&[0.0, 1.0, 3.0], 0.5, 2.0, &mut w).unwrap();
    assert_eq!(w, [0.125, 1.125, 0.25]);

    let x: Vec<f64> = (0..10).map(f64::from).collect();
    let line: Vec<f64> = x.iter().map(|v| 2.0 + 0.5 * v).collect();
    let u = vec![0.1_f64; 10];
    let (area, _) = peak_area_with_baseline(&x, &line, &u, 3, 6, 2).unwrap();
    near(area, 0.0, 1e-12);
    let mut peak = line.clone();
    peak[4] += 1.0;
    peak[5] += 1.0;
    let (area, unc) = peak_area_with_baseline(&x, &peak, &u, 3, 6, 2).unwrap();
    near(area, 2.0, 1e-12);
    assert!(unc > 0.0 && unc.is_finite());
}
