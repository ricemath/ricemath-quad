//! Replay the independent fixture routes and write their measured results as JSON.

#[path = "../tests/common/mod.rs"]
mod common;

#[path = "../tests/qagp.rs"]
mod qagp_validation;

use std::io::{self, Write};

use common::replay::{self, Report, RuleReport};
use ricemath_quad::cubature::{
    CubBox, cubature, genz_malik_box, genz_malik_rule, nested2, nested3, tetrahedron_gauss,
    tetrahedron_sym2, triangle_gauss, triangle_sym2,
};
use ricemath_quad::principal_value::{cauchy_pv, cauchy_pv_infinite};
use ricemath_quad::{
    EpsilonTable, Error, Float, GAUSS_LEGENDRE_ORDERS, Options, Pair, Status, Workspace,
    adaptive_simpson, exp_sinh, gauss_kronrod, gauss_legendre, qag, qagi, qags, romberg, simpson,
    sinh_sinh, tanh_sinh, trapezoid, trapezoid_x,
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

    /// The functions that have reference rows for `f64` only (the fixtures hold no `f32` rows).
    fn reference_rows(&mut self) -> io::Result<()> {
        for (name, t) in cubature_tallies() {
            self.tally(name, &t)?;
        }
        for name in ["ooura_sin", "ooura_cos", "filon_sin", "filon_cos"] {
            self.tally(name, &oscillating_tally(name))?;
        }
        let (finite, infinite) = pv_tallies();
        self.tally("cauchy_pv", &finite)?;
        self.tally("cauchy_pv_infinite", &infinite)
    }

    fn tally(&mut self, name: &str, t: &Tally) -> io::Result<()> {
        let errors = if t.error_rows > 0 {
            format!("\"error_rows\":{},", t.error_rows)
        } else {
            String::new()
        };
        self.entry(
            name,
            "f64",
            &format!(
                "\"rows\":{},{errors}\"max_o_ratio\":{:.3e}",
                t.rows, t.max_ratio
            ),
        )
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

#[path = "../tests/common/oscillatory.rs"]
#[expect(
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used,
    reason = "tests/common/oscillatory.rs is shared with the tests, which may panic; this row may not edit it"
)]
mod oscillatory_rows;

/// Stop the run with a message: a bad fixture row must not give a report.
fn fail(msg: &str) -> ! {
    writeln!(io::stderr(), "validation_report: {msg}").ok();
    std::process::exit(1)
}

/// Unwrap a value or stop the run, like `expect` in the tests.
trait Must<T> {
    fn must(self, what: &str) -> T;
}

impl<T, E: core::fmt::Debug> Must<T> for Result<T, E> {
    fn must(self, what: &str) -> T {
        self.unwrap_or_else(|e| fail(&format!("{what}: {e:?}")))
    }
}

impl<T> Must<T> for Option<T> {
    fn must(self, what: &str) -> T {
        self.unwrap_or_else(|| fail(what))
    }
}

/// Element `i` of a slice, or stop the run.
fn at<T: Copy>(s: &[T], i: usize) -> T {
    s.get(i)
        .copied()
        .must("missing column or index in a fixture row")
}

mod reference {
    use super::{
        CubBox, Error, Options, Status, Workspace, cauchy_pv, cauchy_pv_infinite, cubature,
        genz_malik_box, genz_malik_rule, nested2, nested3, tetrahedron_gauss, tetrahedron_sym2,
        triangle_gauss, triangle_sym2,
    };
    use super::{Must, at, fail, oscillatory_rows};

    const CUBATURE_ROWS: &str = include_str!("../tests/fixtures/cubature.tsv");
    const PV_ROWS: &str = include_str!("../tests/fixtures/principal_value.tsv");

    /// The rows counted and the largest error in units of the tolerance of the test of the function.
    #[derive(Default)]
    pub(crate) struct Tally {
        pub(crate) rows: usize,
        pub(crate) error_rows: usize,
        pub(crate) max_ratio: f64,
    }

    impl Tally {
        /// Count one value row: `err` is the absolute error and `tol` the tolerance of the test.
        pub(crate) fn add(&mut self, err: f64, tol: f64) {
            self.rows += 1;
            self.max_ratio = self.max_ratio.max(err / tol);
        }
    }

    fn cub_row(key: &str, n: usize) -> f64 {
        for line in CUBATURE_ROWS.lines().filter(|l| !l.starts_with('#')) {
            let c: Vec<&str> = line.split('\t').collect();
            if at(&c, 0) == key && at(&c, 1) == n.to_string() {
                return at(&c, 2).parse().unwrap_or(f64::NAN);
            }
        }
        fail(&format!("no cubature row {key} {n}"))
    }

    fn cub_keys(prefix: &str) -> Vec<(String, usize)> {
        CUBATURE_ROWS
            .lines()
            .filter(|l| !l.starts_with('#'))
            .map(|l| l.split('\t').collect::<Vec<_>>())
            .filter(|c| at(c, 0).starts_with(prefix))
            .map(|c| (at(&c, 0).to_owned(), at(&c, 1).parse().unwrap_or(0)))
            .collect()
    }

    fn cub_exps(key: &str, prefix: &str) -> Vec<i32> {
        key.get(prefix.len()..)
            .must("short fixture key")
            .split('_')
            .map(|s| s.parse().unwrap_or(0))
            .collect()
    }

    fn cub_run(
        f: impl FnMut(&[f64]) -> f64,
        n: usize,
        rel: f64,
        cap: usize,
    ) -> ricemath_quad::Integral<f64> {
        let mut o = Options::<f64>::default();
        o.epsabs = 0.0;
        o.epsrel = rel;
        o.max_evaluations = 4_000_000;
        let mut boxes = vec![CubBox::<f64>::new(); cap];
        cubature(f, &vec![0.0; n], &vec![1.0; n], &o, &mut boxes).must("cubature fixture run")
    }

    pub(crate) fn oscillating_tally(name: &str) -> Tally {
        let mut t = Tally::default();
        for c in &oscillatory_rows::cases(name) {
            assert!(c.converged, "{name} {}", c.label);
            t.add(c.ratio(), 1.0);
        }
        t
    }

    fn rule_tallies() -> (Tally, Tally) {
        let mut rule = Tally::default();
        for n in 2..=8 {
            let r = genz_malik_rule::<f64>(n).must("genz_malik_rule");
            for (i, got) in r.w7.iter().enumerate() {
                let want = cub_row(&format!("w7_{}", i + 1), n);
                rule.add((got - want).abs(), 1e-14 * want.abs().max(1.0));
            }
            for (i, got) in r.w5.iter().enumerate() {
                let want = cub_row(&format!("w5_{}", i + 1), n);
                rule.add((got - want).abs(), 1e-14 * want.abs().max(1.0));
            }
        }
        rule.add(
            (genz_malik_rule::<f64>(3).must("rule").c - cub_row("radius_c", 0)).abs(),
            1e-15,
        );

        let mut gm_box = Tally::default();
        for (key, n) in cub_keys("mono_") {
            let e = cub_exps(&key, "mono_");
            let r = genz_malik_box(
                |x: &[f64]| x.iter().zip(&e).map(|(v, p)| v.powi(*p)).product(),
                &vec![0.0; n],
                &vec![1.0; n],
            )
            .must("genz_malik_box");
            gm_box.add((r.value - cub_row(&key, n)).abs(), 1e-14);
        }

        (gm_box, rule)
    }

    fn adaptive_cubature_tally() -> Tally {
        // The tolerance of the test is the error estimate of the call itself.
        let mut cub = Tally::default();
        for n in [2, 3, 5] {
            let r = cub_run(|x| x.iter().sum::<f64>().exp(), n, 1e-8, 20_000);
            assert_eq!(r.status, Status::Converged, "exp_sum n={n}");
            cub.add((r.value - cub_row("exp_sum", n)).abs(), r.abserr);
            let rel = if n == 5 { 1e-2 } else { 1e-6 };
            let r = cub_run(
                |x| {
                    x.iter()
                        .map(|v| (-25.0 * (v - 0.5) * (v - 0.5)).exp())
                        .product()
                },
                n,
                rel,
                60_000,
            );
            assert_eq!(r.status, Status::Converged, "peak n={n}");
            cub.add((r.value - cub_row("peak", n)).abs(), r.abserr);
            let r = cub_run(
                |x| x.iter().map(|v| 1.0 / v.sqrt()).product(),
                n,
                1e-3,
                60_000,
            );
            cub.add((r.value - cub_row("corner", n)).abs(), r.abserr + 1e-12);
        }

        cub
    }

    fn nested_tallies() -> (Tally, Tally) {
        let mut o = Options::<f64>::default();
        o.epsabs = 0.0;
        o.epsrel = 1e-10;
        o.max_evaluations = 4_000_000;
        let mut n2 = Tally::default();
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
        .must("nested2");
        n2.add((r.value - cub_row("nested2", 2)).abs(), 1e-9);
        let mut n3 = Tally::default();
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
        .must("nested3");
        n3.add((r.value - cub_row("nested3", 3)).abs(), 1e-9);

        (n2, n3)
    }

    pub(crate) fn cubature_tallies() -> Vec<(&'static str, Tally)> {
        let (gm_box, rule) = rule_tallies();
        let cub = adaptive_cubature_tally();
        let (n2, n3) = nested_tallies();
        let (tri_t, tet_t) = simplex_tallies();
        vec![
            ("cubature", cub),
            ("genz_malik_box", gm_box),
            ("genz_malik_rule", rule),
            ("nested2", n2),
            ("nested3", n3),
            ("tetrahedron_gauss", tet_t.0),
            ("tetrahedron_sym2", tet_t.1),
            ("triangle_gauss", tri_t.0),
            ("triangle_sym2", tri_t.1),
        ]
    }

    type Pair2 = (Tally, Tally);

    fn simplex_tallies() -> (Pair2, Pair2) {
        let tri = [[0.0, 0.0], [2.0, 0.0], [1.0, 3.0]];
        let unit_tri = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        let tet = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ];
        let (mut tg, mut ts, mut hg, mut hs) = (
            Tally::default(),
            Tally::default(),
            Tally::default(),
            Tally::default(),
        );
        for (key, _) in cub_keys("trimono_") {
            let e = cub_exps(&key, "trimono_");
            let want = cub_row(&key, 2);
            let g = triangle_gauss(
                |x: f64, y: f64| x.powi(at(&e, 0)) * y.powi(at(&e, 1)),
                unit_tri,
                4,
            )
            .must("triangle_gauss");
            tg.add((g - want).abs(), 1e-15);
            if at(&e, 0) + at(&e, 1) <= 2 {
                let s = triangle_sym2(
                    |x: f64, y: f64| x.powi(at(&e, 0)) * y.powi(at(&e, 1)),
                    unit_tri,
                )
                .must("triangle_sym2");
                ts.add((s - want).abs(), 1e-15);
            }
        }
        for (key, _) in cub_keys("tetmono_") {
            let e = cub_exps(&key, "tetmono_");
            let want = cub_row(&key, 3);
            let f =
                |x: f64, y: f64, z: f64| x.powi(at(&e, 0)) * y.powi(at(&e, 1)) * z.powi(at(&e, 2));
            hg.add(
                (tetrahedron_gauss(f, tet, 4).must("tetrahedron_gauss") - want).abs(),
                1e-15,
            );
            if e.iter().sum::<i32>() <= 2 {
                hs.add(
                    (tetrahedron_sym2(f, tet).must("tetrahedron_sym2") - want).abs(),
                    1e-15,
                );
            }
        }
        let g = triangle_gauss(|x: f64, y: f64| (0.3 * x - 0.2 * y).exp(), tri, 12)
            .must("triangle_gauss");
        tg.add((g - cub_row("tri_exp", 2)).abs(), 1e-13);
        let g = tetrahedron_gauss(|x: f64, y: f64, z: f64| (x + y + z).exp(), tet, 12)
            .must("tetrahedron_gauss");
        hg.add((g - cub_row("tet_exp", 3)).abs(), 1e-13);
        ((tg, ts), (hg, hs))
    }

    fn pv_integrand(kind: &str, n: i32, x: f64) -> f64 {
        match kind {
            "const" => 1.0,
            "pow" => x.powi(n),
            "exp" => x.exp(),
            _ => 1.0 / (1.0 + x * x),
        }
    }

    /// The rows of `tests/fixtures/principal_value.tsv`: (`cauchy_pv`, `cauchy_pv_infinite`).
    pub(crate) fn pv_tallies() -> (Tally, Tally) {
        let (mut finite, mut infinite) = (Tally::default(), Tally::default());
        for line in PV_ROWS.lines().filter(|s| !s.starts_with('#')).skip(1) {
            let p: Vec<&str> = line.split('\t').collect();
            let n: i32 = at(&p, 2).parse().unwrap_or(0);
            let num = |i: usize| at(&p, i).parse::<f64>().unwrap_or(f64::NAN);
            let (a, b, c, o) = (num(3), num(4), num(5), num(6));
            let mut opt = Options::<f64>::default();
            opt.epsabs = num(7);
            opt.epsrel = num(8);
            let mut work = Workspace::<f64, 200>::new();
            let f = |x: f64| pv_integrand(at(&p, 1), n, x);
            let is_finite = at(&p, 0) == "cpv";
            let r = if is_finite {
                cauchy_pv(f, a, b, c, &opt, &mut work)
            } else {
                cauchy_pv_infinite(f, c, &opt, &mut work)
            };
            let t = if is_finite {
                &mut finite
            } else {
                &mut infinite
            };
            if at(&p, 9) == "invalid" {
                assert!(matches!(r, Err(Error::InvalidInput { .. })), "{line}");
                t.error_rows += 1;
                continue;
            }
            let r = r.must("principal value row");
            assert_eq!(r.status, Status::Converged, "{line}");
            t.add(
                (r.value - o).abs(),
                4.0 * opt.tolerance(o) + 1e-12 * o.abs().max(1.0),
            );
        }
        (finite, infinite)
    }
}
use reference::{Tally, cubature_tallies, oscillating_tally, pv_tallies};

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
    json.reference_rows()?;
    writeln!(json.out, "\n]")?;
    std::fs::write(path, json.out)?;
    Ok(())
}
