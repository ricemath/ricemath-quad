//! Checks of `src/cubature.rs` against `tests/fixtures/cubature.tsv`, made by
//! `tools/oracle/gen_cubature.py` (exact rational moment equations and mpmath; no crate code).

use ricemath_quad::cubature::{
    CubBox, cubature, genz_malik_box, genz_malik_rule, nested2, nested3, tetrahedron_gauss,
    tetrahedron_sym2, triangle_gauss, triangle_sym2,
};
use ricemath_quad::{Error, Options, Status, Workspace};

const ROWS: &str = include_str!("fixtures/cubature.tsv");

fn row(key: &str, n: usize) -> f64 {
    for line in ROWS.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        if c[0] == key && c[1] == n.to_string() {
            return c[2].parse().unwrap();
        }
    }
    panic!("no row {key} {n}");
}

fn keys(prefix: &str) -> Vec<(String, usize)> {
    ROWS.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|c| c[0].starts_with(prefix))
        .map(|c| (c[0].to_string(), c[1].parse().unwrap()))
        .collect()
}

fn exps(key: &str, prefix: &str) -> Vec<i32> {
    key[prefix.len()..]
        .split('_')
        .map(|s| s.parse().unwrap())
        .collect()
}

fn opts(rel: f64) -> Options<f64> {
    let mut o = Options::<f64>::default();
    o.epsabs = 0.0;
    o.epsrel = rel;
    o.max_evaluations = 4_000_000;
    o
}

#[test]
fn weights_match_exact_solution() {
    // Given the exact rational weights of the generator, when the crate builds them, then they agree.
    for n in 2..=8 {
        let r = genz_malik_rule::<f64>(n).unwrap();
        for (i, got) in r.w7.iter().enumerate() {
            let want = row(&format!("w7_{}", i + 1), n);
            assert!(
                (got - want).abs() <= 1e-14 * want.abs().max(1.0),
                "w7_{} n={n}",
                i + 1
            );
        }
        for (i, got) in r.w5.iter().enumerate() {
            let want = row(&format!("w5_{}", i + 1), n);
            assert!(
                (got - want).abs() <= 1e-14 * want.abs().max(1.0),
                "w5_{} n={n}",
                i + 1
            );
        }
    }
    assert!((genz_malik_rule::<f64>(3).unwrap().c - row("radius_c", 0)).abs() < 1e-15);
}

#[test]
fn rule_is_exact_for_monomials_of_degree_7() {
    // Given monomials of total degree up to 7 on [0,1]^n, when one rule application runs, then exact.
    for (key, n) in keys("mono_") {
        let e = exps(&key, "mono_");
        let lo = vec![0.0; n];
        let hi = vec![1.0; n];
        let r = genz_malik_box(
            |x: &[f64]| x.iter().zip(&e).map(|(v, p)| v.powi(*p)).product(),
            &lo,
            &hi,
        )
        .unwrap();
        let want = row(&key, n);
        assert!(
            (r.value - want).abs() <= 1e-14,
            "{key}: {} vs {want}",
            r.value
        );
    }
}

fn run(
    f: impl FnMut(&[f64]) -> f64,
    n: usize,
    lo: f64,
    hi: f64,
    rel: f64,
    cap: usize,
) -> ricemath_quad::Integral<f64> {
    let mut boxes = vec![CubBox::<f64>::new(); cap];
    cubature(f, &vec![lo; n], &vec![hi; n], &opts(rel), &mut boxes).unwrap()
}

#[test]
fn smooth_peaked_and_corner_functions() {
    // Given known integrals in 2, 3 and 5 dimensions, when cubature runs, then the true error is below the estimate.
    for n in [2, 3, 5] {
        let r = run(|x| x.iter().sum::<f64>().exp(), n, 0.0, 1.0, 1e-8, 20_000);
        let o = row("exp_sum", n);
        assert_eq!(r.status, Status::Converged, "exp_sum n={n}");
        assert!((r.value - o).abs() <= r.abserr, "exp_sum n={n}");
        let r = run(
            |x| {
                x.iter()
                    .map(|v| (-25.0 * (v - 0.5) * (v - 0.5)).exp())
                    .product()
            },
            n,
            0.0,
            1.0,
            if n == 5 { 1e-2 } else { 1e-6 },
            60_000,
        );
        let o = row("peak", n);
        assert_eq!(r.status, Status::Converged, "peak n={n}");
        assert!((r.value - o).abs() <= r.abserr, "peak n={n}");
        let r = run(
            |x| x.iter().map(|v| 1.0 / v.sqrt()).product(),
            n,
            0.0,
            1.0,
            1e-3,
            60_000,
        );
        let o = row("corner", n);
        assert!(
            (r.value - o).abs() <= 5e-2 * o,
            "corner n={n}: {} {o}",
            r.value
        );
        eprintln!(
            "corner n={n}: true error {:e}, estimate {:e}, status {:?}",
            (r.value - o).abs(),
            r.abserr,
            r.status
        );
        assert!(
            (r.value - o).abs() <= r.abserr + 1e-12,
            "corner n={n}: error above the estimate"
        );
    }
}

#[test]
fn full_list_gives_best_value() {
    // Given a list of 3 boxes, when the tolerance needs more, then SubdivisionLimit with the best value.
    let mut boxes = [CubBox::<f64>::new(); 3];
    let r = cubature(
        |x: &[f64]| (x[0] * 7.0).sin() * x[1].exp(),
        &[0.0; 2],
        &[3.0; 2],
        &opts(1e-12),
        &mut boxes,
    )
    .unwrap();
    assert_eq!(r.status, Status::SubdivisionLimit);
    assert_eq!(r.steps, 3);
    assert!(r.value.is_finite() && r.abserr > 0.0);
    let mut small = Options::<f64>::default();
    small.max_evaluations = 40;
    let mut boxes = [CubBox::<f64>::new(); 50];
    let r = cubature(
        |x: &[f64]| (x[0] * 7.0).sin() + x[1],
        &[0.0; 2],
        &[3.0; 2],
        &small,
        &mut boxes,
    )
    .unwrap();
    assert_eq!(r.status, Status::EvaluationLimit);
    assert!(r.evaluations <= 40);
}

#[test]
fn infinite_ranges_and_reversed_limits() {
    let mut boxes = vec![CubBox::<f64>::new(); 4000];
    let o = opts(1e-6);
    let r = cubature(
        |x: &[f64]| (-x[0] - x[1]).exp(),
        &[0.0, 0.0],
        &[f64::INFINITY; 2],
        &o,
        &mut boxes,
    )
    .unwrap();
    assert!((r.value - 1.0).abs() < 1e-5, "{}", r.value);
    let r = cubature(
        |x: &[f64]| (-x[0] * x[0] - x[1] * x[1]).exp(),
        &[f64::NEG_INFINITY; 2],
        &[f64::INFINITY; 2],
        &o,
        &mut boxes,
    )
    .unwrap();
    assert!(
        (r.value - core::f64::consts::PI).abs() < 1e-5,
        "{}",
        r.value
    );
    let r = cubature(
        |x: &[f64]| (x[0] + x[1]).exp(),
        &[f64::NEG_INFINITY, 0.0],
        &[0.0, 1.0],
        &o,
        &mut boxes,
    )
    .unwrap();
    assert!((r.value - (1.0_f64.exp() - 1.0)).abs() < 1e-5);
    let fwd = cubature(
        |x: &[f64]| x[0] * x[1] + x[0],
        &[0.0; 2],
        &[1.0, 2.0],
        &o,
        &mut boxes,
    )
    .unwrap();
    let rev = cubature(
        |x: &[f64]| x[0] * x[1] + x[0],
        &[0.0, 2.0],
        &[1.0, 0.0],
        &o,
        &mut boxes,
    )
    .unwrap();
    assert!((fwd.value + rev.value).abs() < 1e-12 && fwd.value > 0.0);
}

#[test]
fn nested_integrals() {
    let o = opts(1e-10);
    let r = nested2(
        |x: f64, y: f64| (-x * y).exp(),
        0.0,
        1.0,
        |x| x * x,
        |x| x,
        &o,
        &mut Workspace::<f64, 50>::new(),
        &mut Workspace::<f64, 50>::new(),
    )
    .unwrap();
    let want = row("nested2", 2);
    assert!(
        (r.value - want).abs() <= 1e-12 + r.abserr,
        "{} {want}",
        r.value
    );
    assert!((r.value - want).abs() < 1e-9);
    let r = nested3(
        |x: f64, y: f64, z: f64| x + y * z,
        0.0,
        1.0,
        |_| 0.0,
        |x| x,
        |_, _| 0.0,
        |_, y| y,
        &o,
        &mut Workspace::<f64, 50>::new(),
        &mut Workspace::<f64, 50>::new(),
        &mut Workspace::<f64, 50>::new(),
    )
    .unwrap();
    let want = row("nested3", 3);
    assert!((r.value - want).abs() < 1e-9, "{} {want}", r.value);
    assert!(r.evaluations > 0);
}

#[test]
fn simplex_rules() {
    let tri = [[0.0, 0.0], [2.0, 0.0], [1.0, 3.0]];
    let unit_tri = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    let tet = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    ];
    for (key, _) in keys("trimono_") {
        let e = exps(&key, "trimono_");
        let want = row(&key, 2);
        let g = triangle_gauss(|x: f64, y: f64| x.powi(e[0]) * y.powi(e[1]), unit_tri, 4).unwrap();
        assert!((g - want).abs() < 1e-15, "{key} gauss");
        if e[0] + e[1] <= 2 {
            let s = triangle_sym2(|x: f64, y: f64| x.powi(e[0]) * y.powi(e[1]), unit_tri).unwrap();
            assert!((s - want).abs() < 1e-15, "{key} sym2");
        }
    }
    for (key, _) in keys("tetmono_") {
        let e = exps(&key, "tetmono_");
        let want = row(&key, 3);
        let f = |x: f64, y: f64, z: f64| x.powi(e[0]) * y.powi(e[1]) * z.powi(e[2]);
        assert!(
            (tetrahedron_gauss(f, tet, 4).unwrap() - want).abs() < 1e-15,
            "{key} gauss"
        );
        if e.iter().sum::<i32>() <= 2 {
            assert!(
                (tetrahedron_sym2(f, tet).unwrap() - want).abs() < 1e-15,
                "{key} sym2"
            );
        }
    }
    let g = triangle_gauss(|x: f64, y: f64| (0.3 * x - 0.2 * y).exp(), tri, 12).unwrap();
    assert!((g - row("tri_exp", 2)).abs() < 1e-13, "{g}");
    let g = tetrahedron_gauss(|x: f64, y: f64, z: f64| (x + y + z).exp(), tet, 12).unwrap();
    assert!((g - row("tet_exp", 3)).abs() < 1e-13, "{g}");
}

#[test]
fn f32_runs() {
    let mut boxes = vec![CubBox::<f32>::new(); 400];
    let r = cubature(
        |x: &[f32]| x[0] * x[1],
        &[0.0, 0.0],
        &[1.0, 1.0],
        &Options::<f32>::default(),
        &mut boxes,
    )
    .unwrap();
    assert!((r.value - 0.25).abs() < 1e-5);
}

fn bad<V>(r: &Result<V, Error<f64>>) -> bool {
    matches!(r, Err(Error::InvalidInput { .. }))
}

#[test]
fn invalid_inputs() {
    let o = Options::<f64>::default();
    let mut boxes = [CubBox::<f64>::new(); 10];
    let f = |x: &[f64]| x[0];
    assert!(bad(&cubature(f, &[0.0], &[1.0], &o, &mut boxes).map(|_| ())));
    assert!(bad(
        &cubature(f, &[0.0; 9], &[1.0; 9], &o, &mut boxes).map(|_| ())
    ));
    assert!(bad(
        &cubature(f, &[0.0; 2], &[1.0; 3], &o, &mut boxes).map(|_| ())
    ));
    assert!(bad(&cubature(
        f,
        &[0.0, f64::NAN],
        &[1.0; 2],
        &o,
        &mut boxes
    )
    .map(|_| ())));
    assert!(bad(&cubature(
        f,
        &[f64::INFINITY, 0.0],
        &[1.0; 2],
        &o,
        &mut boxes
    )
    .map(|_| ())));
    assert!(bad(
        &cubature(f, &[0.0; 2], &[1.0; 2], &o, &mut []).map(|_| ())
    ));
    let mut neg = o;
    neg.epsrel = -1.0;
    assert!(bad(
        &cubature(f, &[0.0; 2], &[1.0; 2], &neg, &mut boxes).map(|_| ())
    ));
    let mut few = o;
    few.max_evaluations = 5;
    assert!(bad(
        &cubature(f, &[0.0; 2], &[1.0; 2], &few, &mut boxes).map(|_| ())
    ));
    assert!(bad(&genz_malik_rule::<f64>(9).map(|_| ())));
    assert!(bad(
        &genz_malik_box(f, &[0.0; 2], &[f64::INFINITY, 1.0]).map(|_| ())
    ));
    assert!(matches!(
        cubature(|_: &[f64]| f64::NAN, &[0.0; 2], &[1.0; 2], &o, &mut boxes),
        Err(Error::NonFiniteValue { .. })
    ));
}

#[test]
fn invalid_nested_inputs() {
    let o = Options::<f64>::default();
    let mut neg = o;
    neg.epsrel = -1.0;
    let mut w = (Workspace::<f64, 50>::new(), Workspace::<f64, 50>::new());
    assert!(bad(&nested2(
        |x, y| x + y,
        f64::NAN,
        1.0,
        |_| 0.0,
        |x| x,
        &o,
        &mut w.0,
        &mut w.1
    )
    .map(|_| ())));
    assert!(bad(&nested2(
        |x, y| x + y,
        0.0,
        1.0,
        |_| 0.0,
        |_| f64::INFINITY,
        &o,
        &mut w.0,
        &mut w.1
    )
    .map(|_| ())));
    assert!(bad(&nested2(
        |x, y| x + y,
        0.0,
        1.0,
        |_| 0.0,
        |x| x,
        &neg,
        &mut w.0,
        &mut w.1
    )
    .map(|_| ())));
    assert!(matches!(
        nested2(
            |_, _| f64::NAN,
            0.0,
            1.0,
            |_| 0.0,
            |x| x,
            &o,
            &mut w.0,
            &mut w.1
        ),
        Err(Error::NonFiniteValue { .. })
    ));
}

#[test]
fn invalid_simplex_inputs() {
    let tri = [[0.0, 0.0], [1.0, 0.0], [f64::NAN, 1.0]];
    assert!(bad(&triangle_sym2(|x, y| x + y, tri)));
    assert!(bad(&triangle_gauss(
        |x, y| x + y,
        [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
        21
    )));
    assert!(bad(&tetrahedron_sym2(
        |x, y, z| x + y + z,
        [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, f64::INFINITY, 0.0],
            [0.0, 0.0, 1.0]
        ]
    )));
    assert!(bad(&tetrahedron_gauss(
        |x, y, z| x + y + z,
        [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        0
    )));
}
