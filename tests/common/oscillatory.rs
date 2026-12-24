//! Replay of the reference rows of `tests/fixtures/oscillatory.tsv` through the four
//! oscillating-integral rules. Included by path from the two test files that use it.

use ricemath_quad::filon::{filon_cos, filon_sin};
use ricemath_quad::ooura::{ooura_cos, ooura_sin};
use ricemath_quad::{Options, Status};

const ROWS: &str = include_str!("../fixtures/oscillatory.tsv");

/// The tolerance of the documentation: |value - o| <= 1e-8 * max(1, |o|).
pub(crate) const REL_TOL: f64 = 1e-8;

pub(crate) struct Case {
    pub(crate) label: String,
    pub(crate) value: f64,
    pub(crate) o: f64,
    pub(crate) converged: bool,
}

impl Case {
    /// The error in units of the documented tolerance.
    pub(crate) fn ratio(&self) -> f64 {
        (self.value - self.o).abs() / (REL_TOL * self.o.abs().max(1.0))
    }
}

pub(crate) fn options() -> Options<f64> {
    let mut o = Options::<f64>::default();
    o.epsabs = 1e-11;
    o.epsrel = 1e-11;
    o.max_evaluations = 200_000;
    o
}

fn f(family: &str, x: f64) -> f64 {
    match family {
        "inv_x" => 1.0 / x,
        "inv_sqrt_x" => 1.0 / libm::sqrt(x),
        "rational" => 1.0 / (1.0 + x * x),
        "poly_x" => x,
        "poly_quartic" => 1.0 - 2.0 * x + 3.0 * x * x + 0.5 * x * x * x * x,
        "exp" => libm::exp(x),
        other => panic!("unknown family {other}"),
    }
}

/// The rows of one function (`ooura_sin`, `ooura_cos`, `filon_sin` or `filon_cos`).
pub(crate) fn cases(name: &str) -> Vec<Case> {
    let (half_line, kind) = match name {
        "ooura_sin" => (true, "sin"),
        "ooura_cos" => (true, "cos"),
        "filon_sin" => (false, "sin"),
        "filon_cos" => (false, "cos"),
        other => panic!("not an oscillating rule: {other}"),
    };
    let mut out = Vec::new();
    for line in ROWS.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        if c[1] != kind || (c[4] == "inf") != half_line {
            continue;
        }
        let w: f64 = c[2].parse().unwrap();
        let (a, b) = (
            c[3].parse::<f64>().unwrap(),
            c[4].parse::<f64>().unwrap_or(0.0),
        );
        let g = |x: f64| f(c[0], x);
        let r = match name {
            "ooura_sin" => ooura_sin(g, w, &options()),
            "ooura_cos" => ooura_cos(g, w, &options()),
            "filon_sin" => filon_sin(g, a, b, w, &options()),
            _ => filon_cos(g, a, b, w, &options()),
        }
        .unwrap();
        out.push(Case {
            label: format!("{} {kind} w={w}", c[0]),
            value: r.value,
            o: c[5].parse().unwrap(),
            converged: r.status == Status::Converged,
        });
    }
    out
}
