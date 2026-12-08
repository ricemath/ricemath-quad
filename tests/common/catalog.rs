//! The problem catalog in Rust: the same problems as `tools/oracle/problems.py`.
//!
//! The functions are f64 code: the basic operations are IEEE 754 operations and every
//! transcendental function goes through `libm`, in the same order of operations as the `FL`
//! backend of `problems.py`, so the values are the same bits on every platform. The problems
//! are defined for this crate (read: none). `tests/catalog.rs` checks that this list and
//! `tests/fixtures/problems.tsv` agree (ids, families, parameters, limits, classes) and that
//! each function gives the probe values of the fixture.

/// One family of integrands (the names of `problems.py`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Family {
    Power,
    Exp,
    Runge,
    Cos,
    Xsin,
    Lorentz,
    Gpeak,
    Xlog,
    Chebw,
    Sqrtends,
    Logratio,
    Sqrt1p,
    Sinc,
    Logabs,
    Absk,
    Invsqrtabs,
    Step,
    Gammaint,
    Invsqrt1px,
    Loglorentz,
    Sech,
    Alg2,
    Alg4,
    Expcos,
    Bose,
}

impl Family {
    /// The family name of the fixture files.
    pub(crate) fn name(self) -> &'static str {
        use Family::{
            Absk, Alg2, Alg4, Bose, Chebw, Cos, Exp, Expcos, Gammaint, Gpeak, Invsqrt1px,
            Invsqrtabs, Logabs, Loglorentz, Logratio, Lorentz, Power, Runge, Sech, Sinc, Sqrt1p,
            Sqrtends, Step, Xlog, Xsin,
        };
        match self {
            Power => "power",
            Exp => "exp",
            Runge => "runge",
            Cos => "cos",
            Xsin => "xsin",
            Lorentz => "lorentz",
            Gpeak => "gpeak",
            Xlog => "xlog",
            Chebw => "chebw",
            Sqrtends => "sqrtends",
            Logratio => "logratio",
            Sqrt1p => "sqrt1p",
            Sinc => "sinc",
            Logabs => "logabs",
            Absk => "absk",
            Invsqrtabs => "invsqrtabs",
            Step => "step",
            Gammaint => "gammaint",
            Invsqrt1px => "invsqrt1px",
            Loglorentz => "loglorentz",
            Sech => "sech",
            Alg2 => "alg2",
            Alg4 => "alg4",
            Expcos => "expcos",
            Bose => "bose",
        }
    }

    /// The integrand (f64 code, libm).
    pub(crate) fn f(self, x: f64, p: &[f64]) -> f64 {
        use Family::{
            Absk, Alg2, Alg4, Bose, Chebw, Cos, Exp, Expcos, Gammaint, Gpeak, Invsqrt1px,
            Invsqrtabs, Logabs, Loglorentz, Logratio, Lorentz, Power, Runge, Sech, Sinc, Sqrt1p,
            Sqrtends, Step, Xlog, Xsin,
        };
        use libm::{cos, cosh, exp, expm1, log, pow, sin, sqrt};
        // A family without its parameters reads NaN; the replay then reports the row.
        let p = [
            p.first().copied().unwrap_or(f64::NAN),
            p.get(1).copied().unwrap_or(f64::NAN),
        ];
        match self {
            Power => pow(x, p[0]),
            Exp => exp(p[0] * x),
            Runge => 1.0 / (1.0 + p[0] * x * x),
            Cos => cos(p[0] * x),
            Xsin => x * sin(p[0] * x),
            Lorentz => 1.0 / ((x - p[0]) * (x - p[0]) + p[1] * p[1]),
            Gpeak => {
                let d = (x - p[0]) / p[1];
                exp(-(d * d))
            }
            Xlog => pow(x, p[0]) * log(x),
            Chebw => 1.0 / sqrt((1.0 - x) * (1.0 + x)),
            Sqrtends => sqrt(x * (1.0 - x)),
            Logratio => log(x) / (1.0 + x),
            Sqrt1p => sqrt(1.0 + x),
            Sinc => sin(x) / x,
            Logabs => log((x - p[0]).abs()),
            Absk => (x - p[0]).abs(),
            Invsqrtabs => 1.0 / sqrt((x - p[0]).abs()),
            Step => {
                if x < p[0] {
                    0.0
                } else {
                    1.0
                }
            }
            Gammaint => pow(x, p[0]) * exp(-x),
            Invsqrt1px => 1.0 / ((1.0 + x) * sqrt(x)),
            Loglorentz => log(x) / (1.0 + x * x),
            Sech => 1.0 / cosh(x),
            Alg2 => 1.0 / ((1.0 + x) * (1.0 + x)),
            Alg4 => 1.0 / (1.0 + x * x * x * x),
            Expcos => exp(-x) * cos(x),
            Bose => x / expm1(x),
        }
    }
}

/// The class of a problem (the column `class` of the fixtures).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    Smooth,
    Peaked,
    Oscillatory,
    Endpoint,
    Interior,
    Discontinuous,
    Infinite,
}

impl Class {
    /// The class name of the fixture files.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Class::Smooth => "smooth",
            Class::Peaked => "peaked",
            Class::Oscillatory => "oscillatory",
            Class::Endpoint => "endpoint",
            Class::Interior => "interior",
            Class::Discontinuous => "discontinuous",
            Class::Infinite => "infinite",
        }
    }
}

/// Writes the class name of the fixture files.
impl core::fmt::Display for Class {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.name())
    }
}

/// One problem: an integrand of a family with its parameters, and its limits (f64).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Problem {
    pub(crate) id: &'static str,
    pub(crate) family: Family,
    pub(crate) params: &'static [f64],
    pub(crate) a: f64,
    pub(crate) b: f64,
    pub(crate) class: Class,
    /// True for a problem that only the QUADPACK routines are expected to do.
    pub(crate) hard: bool,
}

impl Problem {
    /// The integrand at `x` (f64 code).
    pub(crate) fn f(&self, x: f64) -> f64 {
        self.family.f(x, self.params)
    }
}

/// The problem with this id. Panics when the id is not in the catalog.
pub(crate) fn problem(id: &str) -> &'static Problem {
    let found = PROBLEMS.iter().find(|p| p.id == id);
    assert!(
        found.is_some(),
        "{id}: not in the catalog of tests/common/catalog.rs"
    );
    found.unwrap_or(&PROBLEMS[0])
}

/// Every problem of the catalog, in the order of `tests/fixtures/problems.tsv`.
pub(crate) static PROBLEMS: [Problem; 82] = [
    Problem {
        id: "power.k0",
        family: Family::Power,
        params: &[0.0],
        a: 0.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "power.k1",
        family: Family::Power,
        params: &[1.0],
        a: 0.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "power.k2",
        family: Family::Power,
        params: &[2.0],
        a: 0.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "power.k3",
        family: Family::Power,
        params: &[3.0],
        a: 0.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "power.k5",
        family: Family::Power,
        params: &[5.0],
        a: 0.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "power.k10",
        family: Family::Power,
        params: &[10.0],
        a: 0.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "power.k20",
        family: Family::Power,
        params: &[20.0],
        a: 0.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "power.k40",
        family: Family::Power,
        params: &[40.0],
        a: 0.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "power.k3.wide",
        family: Family::Power,
        params: &[3.0],
        a: -1.0,
        b: 2.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "power.k7.wide",
        family: Family::Power,
        params: &[7.0],
        a: -1.0,
        b: 2.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "exp.c1",
        family: Family::Exp,
        params: &[1.0],
        a: 0.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "exp.cm1",
        family: Family::Exp,
        params: &[-1.0],
        a: 0.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "exp.c10",
        family: Family::Exp,
        params: &[10.0],
        a: 0.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "exp.half.wide",
        family: Family::Exp,
        params: &[0.5],
        a: -2.0,
        b: 3.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "runge.c1",
        family: Family::Runge,
        params: &[1.0],
        a: -1.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "runge.c25",
        family: Family::Runge,
        params: &[25.0],
        a: -1.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "runge.c1.wide",
        family: Family::Runge,
        params: &[1.0],
        a: -4.0,
        b: 4.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "runge.c1e4",
        family: Family::Runge,
        params: &[10000.0],
        a: -1.0,
        b: 1.0,
        class: Class::Peaked,
        hard: false,
    },
    Problem {
        id: "cos.k1",
        family: Family::Cos,
        params: &[1.0],
        a: 0.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "cos.k10",
        family: Family::Cos,
        params: &[10.0],
        a: 0.0,
        b: 1.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "cos.k100",
        family: Family::Cos,
        params: &[100.0],
        a: 0.0,
        b: 1.0,
        class: Class::Oscillatory,
        hard: false,
    },
    Problem {
        id: "cos.k1000",
        family: Family::Cos,
        params: &[1000.0],
        a: 0.0,
        b: 1.0,
        class: Class::Oscillatory,
        hard: false,
    },
    Problem {
        id: "cos.k1.long",
        family: Family::Cos,
        params: &[1.0],
        a: 0.0,
        b: 100.0,
        class: Class::Oscillatory,
        hard: false,
    },
    Problem {
        id: "xsin.k1",
        family: Family::Xsin,
        params: &[1.0],
        a: 0.0,
        b: 10.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "xsin.k20",
        family: Family::Xsin,
        params: &[20.0],
        a: 0.0,
        b: 10.0,
        class: Class::Oscillatory,
        hard: false,
    },
    Problem {
        id: "lorentz.e1e-1",
        family: Family::Lorentz,
        params: &[0.3, 0.1],
        a: 0.0,
        b: 1.0,
        class: Class::Peaked,
        hard: false,
    },
    Problem {
        id: "lorentz.e1e-2",
        family: Family::Lorentz,
        params: &[0.3, 0.01],
        a: 0.0,
        b: 1.0,
        class: Class::Peaked,
        hard: false,
    },
    Problem {
        id: "lorentz.e1e-3",
        family: Family::Lorentz,
        params: &[0.7, 0.001],
        a: 0.0,
        b: 1.0,
        class: Class::Peaked,
        hard: false,
    },
    Problem {
        id: "lorentz.e1e-4",
        family: Family::Lorentz,
        params: &[0.5, 0.0001],
        a: 0.0,
        b: 1.0,
        class: Class::Peaked,
        hard: true,
    },
    Problem {
        id: "gpeak.s1e-1",
        family: Family::Gpeak,
        params: &[0.5, 0.1],
        a: 0.0,
        b: 1.0,
        class: Class::Peaked,
        hard: false,
    },
    Problem {
        id: "gpeak.s1e-2",
        family: Family::Gpeak,
        params: &[0.25, 0.01],
        a: 0.0,
        b: 1.0,
        class: Class::Peaked,
        hard: false,
    },
    Problem {
        id: "gpeak.unit.wide",
        family: Family::Gpeak,
        params: &[0.0, 1.0],
        a: -3.0,
        b: 3.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "power.a0.5",
        family: Family::Power,
        params: &[0.5],
        a: 0.0,
        b: 1.0,
        class: Class::Endpoint,
        hard: false,
    },
    Problem {
        id: "power.a1.5",
        family: Family::Power,
        params: &[1.5],
        a: 0.0,
        b: 1.0,
        class: Class::Endpoint,
        hard: false,
    },
    Problem {
        id: "power.a0.1",
        family: Family::Power,
        params: &[0.1],
        a: 0.0,
        b: 1.0,
        class: Class::Endpoint,
        hard: false,
    },
    Problem {
        id: "power.am0.5",
        family: Family::Power,
        params: &[-0.5],
        a: 0.0,
        b: 1.0,
        class: Class::Endpoint,
        hard: false,
    },
    Problem {
        id: "power.am0.75",
        family: Family::Power,
        params: &[-0.75],
        a: 0.0,
        b: 1.0,
        class: Class::Endpoint,
        hard: false,
    },
    Problem {
        id: "power.am0.9",
        family: Family::Power,
        params: &[-0.9],
        a: 0.0,
        b: 1.0,
        class: Class::Endpoint,
        hard: true,
    },
    Problem {
        id: "power.am0.99",
        family: Family::Power,
        params: &[-0.99],
        a: 0.0,
        b: 1.0,
        class: Class::Endpoint,
        hard: true,
    },
    Problem {
        id: "xlog.a0",
        family: Family::Xlog,
        params: &[0.0],
        a: 0.0,
        b: 1.0,
        class: Class::Endpoint,
        hard: false,
    },
    Problem {
        id: "xlog.a1",
        family: Family::Xlog,
        params: &[1.0],
        a: 0.0,
        b: 1.0,
        class: Class::Endpoint,
        hard: false,
    },
    Problem {
        id: "xlog.am0.5",
        family: Family::Xlog,
        params: &[-0.5],
        a: 0.0,
        b: 1.0,
        class: Class::Endpoint,
        hard: false,
    },
    Problem {
        id: "chebw.full",
        family: Family::Chebw,
        params: &[],
        a: -1.0,
        b: 1.0,
        class: Class::Endpoint,
        hard: false,
    },
    Problem {
        id: "chebw.half",
        family: Family::Chebw,
        params: &[],
        a: 0.0,
        b: 1.0,
        class: Class::Endpoint,
        hard: false,
    },
    Problem {
        id: "sqrtends",
        family: Family::Sqrtends,
        params: &[],
        a: 0.0,
        b: 1.0,
        class: Class::Endpoint,
        hard: false,
    },
    Problem {
        id: "logratio",
        family: Family::Logratio,
        params: &[],
        a: 0.0,
        b: 1.0,
        class: Class::Endpoint,
        hard: false,
    },
    Problem {
        id: "sqrt1p",
        family: Family::Sqrt1p,
        params: &[],
        a: 0.0,
        b: 3.0,
        class: Class::Smooth,
        hard: false,
    },
    Problem {
        id: "sinc.long",
        family: Family::Sinc,
        params: &[],
        a: 1.0,
        b: 100.0,
        class: Class::Oscillatory,
        hard: false,
    },
    Problem {
        id: "logabs.c0.3",
        family: Family::Logabs,
        params: &[0.3],
        a: 0.0,
        b: 1.0,
        class: Class::Interior,
        hard: false,
    },
    Problem {
        id: "logabs.c0.7",
        family: Family::Logabs,
        params: &[0.7],
        a: 0.0,
        b: 1.0,
        class: Class::Interior,
        hard: false,
    },
    Problem {
        id: "invsqrtabs.c0.3",
        family: Family::Invsqrtabs,
        params: &[0.3],
        a: 0.0,
        b: 1.0,
        class: Class::Interior,
        hard: false,
    },
    Problem {
        id: "invsqrtabs.c0.3.wide",
        family: Family::Invsqrtabs,
        params: &[0.3],
        a: -1.0,
        b: 1.0,
        class: Class::Interior,
        hard: false,
    },
    Problem {
        id: "absk.c0.3",
        family: Family::Absk,
        params: &[0.3],
        a: 0.0,
        b: 1.0,
        class: Class::Interior,
        hard: false,
    },
    Problem {
        id: "absk.c1/3",
        family: Family::Absk,
        params: &[0.333_333_333_333_333_3],
        a: 0.0,
        b: 1.0,
        class: Class::Interior,
        hard: false,
    },
    Problem {
        id: "absk.c0.5",
        family: Family::Absk,
        params: &[0.5],
        a: 0.0,
        b: 1.0,
        class: Class::Interior,
        hard: false,
    },
    Problem {
        id: "step.c0.3",
        family: Family::Step,
        params: &[0.3],
        a: 0.0,
        b: 1.0,
        class: Class::Discontinuous,
        hard: false,
    },
    Problem {
        id: "step.c0.5",
        family: Family::Step,
        params: &[0.5],
        a: 0.0,
        b: 1.0,
        class: Class::Discontinuous,
        hard: false,
    },
    Problem {
        id: "step.c0.3.wide",
        family: Family::Step,
        params: &[0.3],
        a: -1.0,
        b: 2.0,
        class: Class::Discontinuous,
        hard: false,
    },
    Problem {
        id: "exp.cm1.inf",
        family: Family::Exp,
        params: &[-1.0],
        a: 0.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "exp.cm0.5.inf",
        family: Family::Exp,
        params: &[-0.5],
        a: 1.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "exp.c1.minf",
        family: Family::Exp,
        params: &[1.0],
        a: f64::NEG_INFINITY,
        b: 0.0,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "exp.c2.minf",
        family: Family::Exp,
        params: &[2.0],
        a: f64::NEG_INFINITY,
        b: 1.0,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "runge.c1.inf",
        family: Family::Runge,
        params: &[1.0],
        a: 0.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "runge.c1.both",
        family: Family::Runge,
        params: &[1.0],
        a: f64::NEG_INFINITY,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "runge.c1.minf",
        family: Family::Runge,
        params: &[1.0],
        a: f64::NEG_INFINITY,
        b: 0.0,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "runge.c1.from1",
        family: Family::Runge,
        params: &[1.0],
        a: 1.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "gpeak.unit.both",
        family: Family::Gpeak,
        params: &[0.0, 1.0],
        a: f64::NEG_INFINITY,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "gpeak.unit.inf",
        family: Family::Gpeak,
        params: &[0.0, 1.0],
        a: 0.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "gpeak.s10.both",
        family: Family::Gpeak,
        params: &[0.0, 10.0],
        a: f64::NEG_INFINITY,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "gammaint.a1",
        family: Family::Gammaint,
        params: &[1.0],
        a: 0.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "gammaint.a2.5",
        family: Family::Gammaint,
        params: &[2.5],
        a: 0.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "gammaint.am0.5",
        family: Family::Gammaint,
        params: &[-0.5],
        a: 0.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "invsqrt1px",
        family: Family::Invsqrt1px,
        params: &[],
        a: 0.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "loglorentz",
        family: Family::Loglorentz,
        params: &[],
        a: 0.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "sech.both",
        family: Family::Sech,
        params: &[],
        a: f64::NEG_INFINITY,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "sech.inf",
        family: Family::Sech,
        params: &[],
        a: 0.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "alg2.inf",
        family: Family::Alg2,
        params: &[],
        a: 0.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "alg4.inf",
        family: Family::Alg4,
        params: &[],
        a: 0.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "alg4.both",
        family: Family::Alg4,
        params: &[],
        a: f64::NEG_INFINITY,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "expcos.inf",
        family: Family::Expcos,
        params: &[],
        a: 0.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "bose.inf",
        family: Family::Bose,
        params: &[],
        a: 0.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: false,
    },
    Problem {
        id: "sinc.from1",
        family: Family::Sinc,
        params: &[],
        a: 1.0,
        b: f64::INFINITY,
        class: Class::Infinite,
        hard: true,
    },
];

#[cfg(test)]
mod mutation_tests {
    use super::{Family, PROBLEMS, problem};

    fn number(text: &str) -> f64 {
        text.parse()
            .unwrap_or_else(|_| panic!("invalid fixture number: {text}"))
    }

    #[test]
    fn generated_metadata_and_probes_match_catalog() {
        // Given independent generated metadata and probes, when each problem is
        // looked up and evaluated, then every field and probe matches the oracle.
        let mut rows = include_str!("../fixtures/problems.tsv")
            .lines()
            .filter(|line| !line.starts_with('#'));
        assert!(rows.next().is_some());
        let mut count = 0;
        for (line, p) in rows.by_ref().zip(PROBLEMS.iter()) {
            let mut fields = line.split('\t');
            let id = fields.next().unwrap_or_default();
            let family = fields.next().unwrap_or_default();
            let params = fields.next().unwrap_or_default();
            let a = fields.next().unwrap_or_default();
            let b = fields.next().unwrap_or_default();
            let class = fields.next().unwrap_or_default();
            let hard = fields.next().unwrap_or_default();
            assert_eq!(p.id, id);
            assert!(core::ptr::eq(problem(id), p), "{id}: lookup identity");
            assert_eq!(p.family.name(), family, "{id}: family");
            let params: Vec<_> = if params == "-" {
                Vec::new()
            } else {
                params.split(',').map(number).collect()
            };
            assert_eq!(p.params, params, "{id}: parameters");
            assert_eq!(p.a.to_bits(), number(a).to_bits(), "{id}: lower bound");
            assert_eq!(p.b.to_bits(), number(b).to_bits(), "{id}: upper bound");
            assert_eq!(p.class.name(), class, "{id}: class");
            assert_eq!(p.hard, hard == "1", "{id}: difficulty");
            let probes = fields.next_back().unwrap_or_default();
            for probe in probes.split(',') {
                let mut values = probe.split(':').map(number);
                let x = values.next().unwrap_or_default();
                let expected = values.next().unwrap_or_default();
                let tolerance = values.next().unwrap_or_default();
                assert!(values.next().is_none());
                assert!(
                    (p.f(x) - expected).abs() <= tolerance,
                    "{id}: f({x}) differs from generated probe {expected}"
                );
            }
            count += 1;
        }
        assert_eq!(count, PROBLEMS.len());
        assert!(rows.next().is_none());
    }

    #[test]
    fn step_at_and_immediately_around_each_threshold() {
        // Given each catalog step threshold, when evaluated at adjacent floats
        // and at equality, then the jump includes the threshold on the right.
        let mut count = 0;
        for p in &PROBLEMS {
            if p.family == Family::Step {
                let threshold = *p.params.first().unwrap_or(&f64::NAN);
                assert!(threshold > 0.0 && threshold.is_finite());
                assert_eq!(
                    p.f(f64::from_bits(threshold.to_bits() - 1)).to_bits(),
                    0.0_f64.to_bits()
                );
                assert_eq!(p.f(threshold).to_bits(), 1.0_f64.to_bits());
                assert_eq!(
                    p.f(f64::from_bits(threshold.to_bits() + 1)).to_bits(),
                    1.0_f64.to_bits()
                );
                count += 1;
            }
        }
        assert!(count > 0);
    }

    #[test]
    #[should_panic(expected = "not in the catalog")]
    fn unknown_problem_id_is_rejected() {
        // Given an absent ID, when looked up, then lookup rejects it.
        let _ = problem("not-a-catalog-id");
    }
}
