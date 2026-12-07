//! Replay the independent fixture routes and write their measured results as JSON.

#[path = "../tests/common/mod.rs"]
#[expect(
    clippy::elidable_lifetime_names,
    clippy::enum_glob_use,
    clippy::expect_used,
    clippy::float_cmp,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::std_instead_of_core,
    clippy::too_many_lines,
    clippy::unreadable_literal,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

#[path = "../tests/qagp.rs"]
mod qagp_validation;

use std::io::{self, Write};

use common::replay::{self, Report, RuleReport};
use ricemath_quad::{
    EpsilonTable, Float, GAUSS_LEGENDRE_ORDERS, Pair, Workspace, adaptive_simpson, exp_sinh,
    gauss_kronrod, gauss_legendre, qag, qagi, qags, romberg, simpson, sinh_sinh, tanh_sinh,
    trapezoid, trapezoid_x,
};

struct Json<W> {
    out: W,
    first: bool,
}

impl<W: Write> Json<W> {
    fn entry(&mut self, name: &str, kind: &str, fields: &str) -> io::Result<()> {
        if !self.first {
            writeln!(self.out, ",")?;
        }
        self.first = false;
        write!(
            self.out,
            "  {{\"name\":\"{name}\",\"type\":\"{kind}\",{fields}}}"
        )
    }

    fn routine(&mut self, name: &str, kind: &str, r: &Report) -> io::Result<()> {
        self.entry(name, kind, &format!(
            "\"rows\":{},\"converged_rows\":{},\"converged_extra\":{},\"evaluations\":{},\"max_o_ratio\":{:.3e}",
            r.rows, r.converged_rows, r.converged_extra, r.evaluations, r.max_o_ratio,
        ))
    }

    fn rule(&mut self, name: &str, kind: &str, r: &RuleReport) -> io::Result<()> {
        self.entry(
            name,
            kind,
            &format!(
                "\"rows\":{},\"est_rows\":{},\"max_o_ratio\":{:.3e}",
                r.rows, r.est_rows, r.max_o_ratio,
            ),
        )
    }

    fn rows(&mut self, name: &str, kind: &str, rows: usize) -> io::Result<()> {
        self.entry(name, kind, &format!("\"rows\":{rows}"))
    }

    fn replay<T: Float>(&mut self, kind: &str) -> io::Result<()> {
        self.adaptive_routines::<T>(kind)?;
        self.other_routines::<T>(kind)?;
        self.rules::<T>(kind)?;
        self.samples::<T>(kind)
    }

    fn adaptive_routines<T: Float>(&mut self, kind: &str) -> io::Result<()> {
        self.routine(
            "qag",
            kind,
            &replay::replay_routine::<T, _>("qag", |c, p, o| {
                qag(
                    |x| p.f(x),
                    c.a,
                    c.b,
                    Pair::Gk21,
                    o,
                    &mut Workspace::<_, 50>::new(),
                )
            }),
        )?;
        self.routine(
            "qags",
            kind,
            &replay::replay_routine::<T, _>("qags", |c, p, o| {
                qags(|x| p.f(x), c.a, c.b, o, &mut Workspace::<_, 50>::new())
            }),
        )?;
        let (rows, converged_rows, evaluations, max_o_ratio) = qagp_validation::replay::<T>()
            .ok_or_else(|| io::Error::other("qagp fixture replay failed"))?;
        self.routine(
            "qagp",
            kind,
            &Report {
                rows,
                converged_rows,
                converged_extra: 0,
                evaluations: u64::from(evaluations),
                max_o_ratio,
            },
        )?;
        self.routine(
            "qagi",
            kind,
            &replay::replay_routine::<T, _>("qagi", |c, p, o| {
                qagi(|x| p.f(x), c.a, c.b, o, &mut Workspace::<_, 50>::new())
            }),
        )
    }

    fn other_routines<T: Float>(&mut self, kind: &str) -> io::Result<()> {
        self.routine(
            "tanh_sinh",
            kind,
            &replay::replay_routine::<T, _>("tanh_sinh", |c, p, o| {
                tanh_sinh(|x| p.f(x), c.a, c.b, o)
            }),
        )?;
        self.routine(
            "exp_sinh",
            kind,
            &replay::replay_routine::<T, _>("exp_sinh", |c, p, o| {
                exp_sinh(|x| p.f(x), c.a, c.b, o)
            }),
        )?;
        self.routine(
            "sinh_sinh",
            kind,
            &replay::replay_routine::<T, _>("sinh_sinh", |_, p, o| sinh_sinh(|x| p.f(x), o)),
        )?;
        self.routine(
            "romberg",
            kind,
            &replay::replay_routine::<T, _>("romberg", |c, p, o| romberg(|x| p.f(x), c.a, c.b, o)),
        )?;
        self.routine(
            "adaptive_simpson",
            kind,
            &replay::replay_routine::<T, _>("adaptive_simpson", |c, p, o| {
                adaptive_simpson(|x| p.f(x), c.a, c.b, o)
            }),
        )
    }

    fn rules<T: Float>(&mut self, kind: &str) -> io::Result<()> {
        for &n in GAUSS_LEGENDRE_ORDERS {
            let r = replay::replay_gauss_legendre::<T, _>(n, |c, p| {
                gauss_legendre(|x| p.f(x), c.a, c.b, n)
            });
            self.rule(&format!("gl{n}"), kind, &r)?;
        }
        for pair in Pair::ALL {
            let r = replay::replay_kronrod::<T, _>(pair.name(), |c, p| {
                gauss_kronrod(|x| p.f(x), c.a, c.b, pair)
            });
            self.rule(pair.name(), kind, &r)?;
        }
        Ok(())
    }

    fn samples<T: Float>(&mut self, kind: &str) -> io::Result<()> {
        self.rows(
            "trapezoid",
            kind,
            replay::replay_samples::<T, _>("trapezoid", |s| trapezoid(&s.y, spacing(s))),
        )?;
        self.rows(
            "trapezoid_x",
            kind,
            replay::replay_samples::<T, _>("trapezoid_x", |s| trapezoid_x(&s.x, &s.y)),
        )?;
        self.rows(
            "simpson",
            kind,
            replay::replay_samples::<T, _>("simpson", |s| simpson(&s.y, spacing(s))),
        )?;
        self.rows(
            "sequences",
            kind,
            replay::replay_sequences::<T, _>(|terms| {
                assert!(!terms.is_empty(), "empty fixture sequence");
                let mut table = EpsilonTable::new();
                let mut estimate = None;
                for &v in terms {
                    estimate = Some(table.push(v));
                }
                let nan = T::from_f64(f64::NAN);
                estimate.map_or((nan, nan), |e| (e.value, e.abserr))
            }),
        )
    }
}

/// The sample spacing of a `trapezoid` or `simpson` row; those rows always carry `dx`.
fn spacing<T: Float>(s: &replay::SampleCase<T>) -> T {
    assert!(s.dx.is_some(), "sample row without dx");
    s.dx.unwrap_or_else(|| T::from_f64(f64::NAN))
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: validation_report OUTPUT_PATH")?;
    // Finish all replay checks before replacing an existing report.
    let mut json = Json {
        out: Vec::new(),
        first: true,
    };
    writeln!(json.out, "[")?;
    json.replay::<f64>("f64")?;
    json.replay::<f32>("f32")?;
    writeln!(json.out, "\n]")?;
    std::fs::write(path, json.out)?;
    Ok(())
}
