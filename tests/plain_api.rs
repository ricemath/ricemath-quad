//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use libm::{cos, exp, log, sin, sqrt};
use ricemath_quad::cubature::{
    CubBox, cubature, genz_malik_box, genz_malik_rule, nested2, nested3, tetrahedron_gauss,
    tetrahedron_sym2, triangle_gauss, triangle_sym2,
};
use ricemath_quad::filon::{filon_cos, filon_sin};
use ricemath_quad::ooura::{ooura_cos, ooura_sin};
use ricemath_quad::principal_value::{cauchy_pv, cauchy_pv_infinite};
use ricemath_quad::qags::qagp;
use ricemath_quad::sampled::*;
use ricemath_quad::*;
use std::collections::BTreeMap;

// not here: batch_kernel: reports the kernel name of the machine, it has no number to pin.
// not here: Workspace::new, Workspace::clear, Workspace::capacity, Workspace::len, Workspace::is_empty: no numbers.
// not here: EpsilonTable::new, EpsilonTable::len, EpsilonTable::is_empty: no numbers.
// not here: Options::validate, Options::tolerance, Status::ier, Integral::is_converged: covered through the integrators.
// not here: gauss_legendre_batch, trapezoid_batch, simpson_batch: tests/batch.rs compares them with the plain calls.

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

const X: [f64; 6] = [0.13, 0.52, 1.07, 1.61, 2.38, 2.93];
const Y: [f64; 6] = [0.71, 1.93, 0.47, 2.29, 1.13, 0.83];
const U: [f64; 6] = [0.011, 0.023, 0.017, 0.031, 0.013, 0.019];

fn opts() -> Options<f64> {
    Options::default()
}

fn rules_calls() -> Vec<(&'static str, String)> {
    let o = opts();
    pins! {
        gauss_legendre(|x| exp(-x) * sin(1.7 * x), 0.13, 2.71, 10);
        gauss_legendre(|x: f64| sqrt(x + 0.3), -0.1, 1.93, 20);
        gauss_kronrod(|x| log(x + 1.37), 0.11, 2.9, Pair::Gk15);
        gauss_kronrod(|x| sin(3.1 * x), 0.11, 2.9, Pair::Gk21);
        gauss_kronrod(|x| cos(2.3 * x), 0.17, 1.9, Pair::Gk61);
        qag(|x| exp(-x) * sin(1.7 * x), 0.13, 4.71, Pair::Gk21, &o, &mut Workspace::<f64, 50>::new());
        qag(|x| 1.0 / (1.3 + x * x), -0.7, 3.1, Pair::Gk15, &o, &mut Workspace::<f64, 20>::new());
        qags(|x| 1.0 / sqrt(x), 0.0, 1.0, &o, &mut Workspace::<f64, 50>::new());
        qags(|x| log(x) * exp(-0.7 * x), 0.0, 2.3, &o, &mut Workspace::<f64, 50>::new());
        qagp(|x| 1.0 / sqrt((x - 0.33).abs()), 0.0, 1.0, &[0.33], &o, &mut Workspace::<f64, 50>::new());
        qagi(|x| exp(-1.3 * x * x), f64::NEG_INFINITY, f64::INFINITY, &o, &mut Workspace::<f64, 50>::new());
        qagi(|x| exp(-0.9 * x) * cos(0.4 * x), 0.2, f64::INFINITY, &o, &mut Workspace::<f64, 50>::new());
        tanh_sinh(|x| 1.0 / sqrt(1.0 - x * x), -1.0, 1.0, &o);
        tanh_sinh(|x| log(x + 0.01), 0.0, 1.7, &o);
        exp_sinh(|x| exp(-1.1 * x), 0.3, f64::INFINITY, &o);
        sinh_sinh(|x| 1.0 / (1.0 + 1.3 * x * x), &o);
        romberg(|x| exp(sin(2.1 * x)), 0.1, 2.7, &o);
        adaptive_simpson(|x| sqrt(x + 0.07), 0.0, 1.9, &o);
        adaptive_simpson(|x| cos(5.3 * x) * exp(x), 0.0, 2.9, &o);
    }
    .to_vec()
}

fn oscillatory_calls() -> Vec<(&'static str, String)> {
    let o = opts();
    pins! {
        filon_sin(|x| exp(-0.3 * x), 0.0, 4.3, 7.9, &o);
        filon_cos(|x| 1.0 / (1.0 + x), 0.0, 3.7, 11.3, &o);
        ooura_sin(|x| 1.0 / x, 1.3, &o);
        ooura_cos(|x| exp(-0.2 * x) / (1.0 + x), 2.9, &o);
        cauchy_pv(|x| exp(x), -1.0, 2.3, 0.37, &o, &mut Workspace::<f64, 50>::new());
        cauchy_pv_infinite(|x| 1.0 / (1.0 + x * x), 0.41, &o, &mut Workspace::<f64, 50>::new());
    }
    .to_vec()
}

fn sampled_calls() -> Vec<(&'static str, String)> {
    pins! {
        trapezoid(&Y, 0.37);
        trapezoid_x(&X, &Y);
        simpson(&Y, 0.37);
        simpson(&Y[..5], 0.41);
        simpson_x(&X, &Y);
        with(&[0.0; 6], |out| weights_trapezoid_x(&X, out));
        with(&[0.0; 6], |out| weights_simpson_x(&X, out));
        with(&[0.0; 6], |out| weights_between(&X, 0.31, 2.77, out));
        with(&[0.0; 6], |out| cumulative_trapezoid_x(&X, &Y, out));
        with(&[0.0; 6], |out| cumulative_trapezoid(&Y, 0.29, out));
        with(&[0.0; 6], |out| cumulative_simpson_x(&X, &Y, out));
        trapezoid_x_u(&X, &Y, &U);
        with(&[0.0; 6], |work| simpson_x_u(&X, &Y, &U, work));
        trapezoid_xy_u(&X, &U, &Y, &U);
        integral_u_cov(&[0.3, 0.7, 0.4], &[1.1, 2.3, 0.9], &[0.01, 0.002, 0.0, 0.002, 0.02, 0.001, 0.0, 0.001, 0.03]);
        integral_u_with_common(&[0.3, 0.7, 0.4], &[1.1, 2.3, 0.9], &[0.01, 0.02, 0.03], 0.005);
        peak_area_with_baseline(&X, &Y, &U, 1, 4, 1);
    }
    .to_vec()
}

fn cubature_calls() -> Vec<(&'static str, String)> {
    let o = opts();
    let lo = [0.1, 0.2];
    let hi = [1.3, 0.9];
    let tri = [[0.1, 0.2], [1.7, 0.4], [0.6, 1.9]];
    let tet = [
        [0.1, 0.2, 0.0],
        [1.7, 0.4, 0.3],
        [0.6, 1.9, 0.2],
        [0.3, 0.5, 1.4],
    ];
    pins! {
        genz_malik_rule::<f64>(3);
        genz_malik_box(|p| exp(p[0]) * sin(p[1]), &lo, &hi);
        cubature(|p| exp(-p[0] * p[1]), &lo, &hi, &o, &mut [CubBox::<f64>::new(); 40]);
        cubature(|p| sin(p[0] + p[1] * p[2]), &[0.1, 0.2, 0.3], &[1.3, 0.9, 1.1], &o, &mut [CubBox::<f64>::new(); 60]);
        nested2(|x, y| exp(-x * y), 0.1, 1.3, |x| 0.3 * x, |x| 1.0 + 0.4 * x, &o,
            &mut Workspace::<f64, 50>::new(), &mut Workspace::<f64, 50>::new());
        nested3(|x, y, z| sin(x + y * z), 0.1, 1.3, |x| 0.3 * x, |x| 1.0 + 0.4 * x,
            |x, y| 0.1 * (x + y), |x, y| 1.0 + 0.2 * x * y, &o,
            &mut Workspace::<f64, 30>::new(), &mut Workspace::<f64, 30>::new(), &mut Workspace::<f64, 30>::new());
        triangle_sym2(|x, y| exp(x) * cos(y), tri);
        triangle_gauss(|x, y| exp(x) * cos(y), tri, 5);
        tetrahedron_sym2(|x, y, z| exp(x) * cos(y) + z, tet);
        tetrahedron_gauss(|x, y, z| exp(x) * cos(y) + z, tet, 4);
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [
        rules_calls(),
        oscillatory_calls(),
        sampled_calls(),
        cubature_calls(),
    ]
    .concat()
    {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
