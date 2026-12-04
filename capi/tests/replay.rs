#![expect(
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::expect_used,
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    clippy::undocumented_unsafe_blocks,
    trivial_casts,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Replay every fixture family through the C ABI and compare core result bits.
#[path = "../../tests/common/mod.rs"]
#[expect(
    clippy::elidable_lifetime_names,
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
use common::catalog::{PROBLEMS, Problem, problem};
use ricemath_quad::{self as quad, Error, Float, Options, Pair, Status, Workspace};
use ricemath_quad_capi::*;
use std::{collections::BTreeMap, ffi::c_void};
type Row = BTreeMap<&'static str, &'static str>;
// Embedded text avoids resolving fixtures relative to capi/.
fn rows(text: &'static str) -> Vec<Row> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().expect("column header").split('\t').collect();
    lines
        .map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), columns.len(), "bad fixture row: {line}");
            columns.iter().copied().zip(fields).collect()
        })
        .collect()
}
fn number<T: Float>(s: &str) -> T {
    T::from_f64(s.parse::<f64>().expect("number"))
}
fn list<T: Float>(s: &str) -> Vec<T> {
    if s == "-" {
        Vec::new()
    } else {
        s.split(',').map(number).collect()
    }
}
#[derive(Default)]
struct Report {
    at: String,
    failures: Vec<String>,
}
impl Report {
    fn equal<T: std::fmt::Debug + PartialEq>(&mut self, field: &str, got: T, want: T) {
        if got != want {
            self.failures
                .push(format!("{}: {field}: C {got:?}, core {want:?}", self.at));
        }
    }
}
fn status(s: Status) -> i32 {
    match s {
        Status::EvaluationLimit => 6,
        _ => s.ier() as i32,
    }
}
macro_rules! replay {
    ($module:ident, $t:ty, $cases:literal, $samples:literal, $sequences:literal, $points:literal,
     $gl:ident, $gk:ident, $qag:ident, $qags:ident, $qagi:ident, $qagp:ident,
     $tanh:ident, $exp:ident, $sinh:ident, $romberg:ident, $adaptive:ident,
     $trap:ident, $trap_x:ident, $simpson:ident, $epsilon:ident) => {
        mod $module {
            use super::*;
            unsafe extern "C" fn callback(x: $t, ctx: *mut c_void) -> $t {
                // SAFETY: callers supply a live catalog Problem, read only during this call.
                let p = unsafe { &*ctx.cast::<Problem>() };
                <$t>::from_f64(p.f(x.to_f64()))
            }
            fn detail() -> RmQuadErrorDetail {
                fault_at(0, "", "", &[]).detail()
            }
            fn context(p: &Problem) -> *mut c_void {
                std::ptr::from_ref(p).cast_mut().cast()
            }
            fn checked<R>(
                r: &mut Report,
                code: i32,
                d: &RmQuadErrorDetail,
                core: Result<R, Error<$t>>,
            ) -> Option<R> {
                let expected = match &core {
                    Ok(_) => 0,
                    Err(Error::NonFiniteValue { .. }) => 258,
                    Err(Error::InvalidInput { .. }) => 3,
                    _ => panic!("unmapped error"),
                };
                r.equal("return code", code, expected);
                r.equal("detail.status", d.code, expected);
                match core {
                    Ok(v) if code == 0 => Some(v),
                    Err(Error::NonFiniteValue { x, value }) => {
                        r.equal(
                            "detail.x bits",
                            d.expected_value.to_bits(),
                            x.to_f64().to_bits(),
                        );
                        if !(d.found_value.is_nan() && value.is_nan()) {
                            r.equal(
                                "detail.value bits",
                                d.found_value.to_bits(),
                                value.to_f64().to_bits(),
                            );
                        }
                        None
                    }
                    Err(Error::InvalidInput { reason }) => {
                        let bytes: Vec<_> = d
                            .reason
                            .iter()
                            .take_while(|&&c| c != 0)
                            .map(|&c| c as u8)
                            .collect();
                        r.equal("detail.reason", bytes.as_slice(), reason.as_bytes());
                        None
                    }
                    _ => None,
                }
            }
            fn bits(r: &mut Report, field: &str, got: $t, want: $t) {
                r.equal(field, got.to_bits(), want.to_bits());
            }
            fn cases(r: &mut Report) {
                let rows = rows(include_str!($cases));
                let mut counts = BTreeMap::new();
                for (i, row) in rows.iter().enumerate() {
                    let routine = row["routine"];
                    *counts.entry(routine).or_insert(0) += 1;
                    r.at = format!(
                        "{} cases row {} {} {routine}",
                        stringify!($t),
                        i + 1,
                        row["id"]
                    );
                    let p = problem(row["id"]);
                    let (a, b) = (<$t>::from_f64(p.a), <$t>::from_f64(p.b));
                    let f = |x: $t| <$t>::from_f64(p.f(x.to_f64()));
                    let mut o = Options::<$t>::default();
                    o.epsabs = number(row["epsabs"]);
                    o.epsrel = number(row["epsrel"]);
                    o.max_evaluations = row["max_evals"].parse().unwrap();
                    let co = RmQuadOptions {
                        epsabs: o.epsabs,
                        epsrel: o.epsrel,
                        max_evaluations: o.max_evaluations,
                    };
                    let mut w = Workspace::<$t, 50>::new();
                    let core = match routine {
                        "qag" => quad::qag(f, a, b, Pair::Gk21, &o, &mut w),
                        "qags" => quad::qags(f, a, b, &o, &mut w),
                        "qagi" => quad::qagi(f, a, b, &o, &mut w),
                        "tanh_sinh" => quad::tanh_sinh(f, a, b, &o),
                        "exp_sinh" => quad::exp_sinh(f, a, b, &o),
                        "sinh_sinh" => quad::sinh_sinh(f, &o),
                        "romberg" => quad::romberg(f, a, b, &o),
                        "adaptive_simpson" => quad::adaptive_simpson(f, a, b, &o),
                        _ => panic!("unknown routine {routine}"),
                    };
                    let mut out = RmQuadIntegral::<$t>::default();
                    let mut d = detail();
                    // SAFETY: disjoint live outputs/options; callback reads a live Problem and never unwinds.
                    let code = unsafe {
                        let (f, ctx) = (
                            Some(callback as unsafe extern "C" fn($t, *mut c_void) -> $t),
                            context(p),
                        );
                        match routine {
                            "qag" => $qag(f, ctx, a, b, 2, 50, &co, &mut out, &mut d),
                            "qags" => $qags(f, ctx, a, b, 50, &co, &mut out, &mut d),
                            "qagi" => $qagi(f, ctx, a, b, 50, &co, &mut out, &mut d),
                            "tanh_sinh" => $tanh(f, ctx, a, b, &co, &mut out, &mut d),
                            "exp_sinh" => $exp(f, ctx, a, b, &co, &mut out, &mut d),
                            "sinh_sinh" => $sinh(f, ctx, &co, &mut out, &mut d),
                            "romberg" => $romberg(f, ctx, a, b, &co, &mut out, &mut d),
                            "adaptive_simpson" => $adaptive(f, ctx, a, b, &co, &mut out, &mut d),
                            _ => unreachable!(),
                        }
                    };
                    if let Some(e) = checked(r, code, &d, core) {
                        bits(r, "value bits", out.value, e.value);
                        bits(r, "abserr bits", out.abserr, e.abserr);
                        r.equal("evaluations", out.evaluations, e.evaluations);
                        r.equal("steps", out.steps, e.steps);
                        r.equal("status", out.status, status(e.status));
                    }
                }
                assert_eq!(
                    counts,
                    BTreeMap::from([
                        ("qag", 58),
                        ("qags", 58),
                        ("qagi", 24),
                        ("tanh_sinh", 58),
                        ("exp_sinh", 19),
                        ("sinh_sinh", 5),
                        ("romberg", 48),
                        ("adaptive_simpson", 48)
                    ])
                );
                assert_eq!(rows.len(), 318);
                println!("{} cases: {} calls", stringify!($t), rows.len());
            }
            struct QagpContext {
                kind: &'static str,
                c: $t,
                p: $t,
            }
            impl QagpContext {
                fn eval(&self, x: $t) -> $t {
                    match self.kind {
                        "power" => Float::powf((x - self.c).abs(), self.p),
                        "log" => Float::ln((x - self.c).abs()),
                        "jump" => {
                            if x < self.c {
                                1.0
                            } else {
                                3.0
                            }
                        }
                        "nonfinite" => <$t>::INFINITY,
                        _ => x * x,
                    }
                }
            }
            unsafe extern "C" fn qagp_callback(x: $t, ctx: *mut c_void) -> $t {
                // SAFETY: the caller supplies a live QagpContext for the entire call.
                let ctx = unsafe { &*ctx.cast::<QagpContext>() };
                ctx.eval(x)
            }
            fn qagp_rows(r: &mut Report) {
                let mut counts = BTreeMap::new();
                let rows = rows(include_str!($points));
                for (i, row) in rows.iter().enumerate() {
                    r.at = format!("{} qagp row {}", stringify!($t), i + 1);
                    let ctx = QagpContext {
                        kind: row["kind"],
                        c: number(row["c"]),
                        p: number(row["p"]),
                    };
                    let points = list::<$t>(row["points"]);
                    let mut o = Options::<$t>::default();
                    o.epsabs = number(row["epsabs"]);
                    o.epsrel = number(row["epsrel"]);
                    o.max_evaluations = row["max_evals"].parse().unwrap();
                    let co = RmQuadOptions {
                        epsabs: o.epsabs,
                        epsrel: o.epsrel,
                        max_evaluations: o.max_evaluations,
                    };
                    let core = quad::qags::qagp(
                        |x| ctx.eval(x),
                        0.0,
                        1.0,
                        &points,
                        &o,
                        &mut Workspace::<$t, 50>::new(),
                    );
                    let mut out = RmQuadIntegral::<$t>::default();
                    let mut d = detail();
                    // SAFETY: all inputs remain live; disjoint outputs are exclusively writable.
                    let code = unsafe {
                        $qagp(
                            Some(qagp_callback),
                            std::ptr::from_ref(&ctx).cast_mut().cast(),
                            0.0,
                            1.0,
                            points.as_ptr(),
                            points.len(),
                            50,
                            &co,
                            &mut out,
                            &mut d,
                        )
                    };
                    let expected = match row["expect"] {
                        "converged" => 0,
                        "points" => 3,
                        "nonfinite" => 258,
                        other => panic!("unknown qagp expectation {other}"),
                    };
                    r.equal("fixture return code", code, expected);
                    *counts.entry((row["expect"], code)).or_insert(0) += 1;
                    if let Some(e) = checked(r, code, &d, core) {
                        bits(r, "value bits", out.value, e.value);
                        bits(r, "abserr bits", out.abserr, e.abserr);
                        r.equal("evaluations", out.evaluations, e.evaluations);
                        r.equal("steps", out.steps, e.steps);
                        r.equal("status", out.status, status(e.status));
                    }
                }
                assert_eq!(rows.len(), 13);
                assert_eq!(
                    counts,
                    BTreeMap::from([
                        (("converged", 0), 10),
                        (("points", 3), 2),
                        (("nonfinite", 258), 1)
                    ])
                );
            }
            fn rules(r: &mut Report) {
                let mut calls = 0;
                let finite: Vec<_> = PROBLEMS
                    .iter()
                    .filter(|p| p.a.is_finite() && p.b.is_finite())
                    .collect();
                assert_eq!(finite.len(), 58);
                assert_eq!(quad::GAUSS_LEGENDRE_ORDERS.len(), 27);
                assert_eq!(Pair::ALL.len(), 6);
                for p in finite {
                    let (a, b) = (<$t>::from_f64(p.a), <$t>::from_f64(p.b));
                    let f = |x: $t| <$t>::from_f64(p.f(x.to_f64()));
                    for &n in quad::GAUSS_LEGENDRE_ORDERS {
                        r.at = format!("{} rules {} gl{n}", stringify!($t), p.id);
                        let mut out = 0.0;
                        let mut d = detail();
                        // SAFETY: callback reads p; disjoint writable outputs remain live throughout.
                        let code =
                            unsafe { $gl(Some(callback), context(p), a, b, n, &mut out, &mut d) };
                        if let Some(e) = checked(r, code, &d, quad::gauss_legendre(f, a, b, n)) {
                            bits(r, "value bits", out, e);
                        }
                        calls += 1;
                    }
                    for pair in Pair::ALL {
                        r.at = format!("{} rules {} {pair:?}", stringify!($t), p.id);
                        let mut out = RmQuadRule::<$t>::default();
                        let mut d = detail();
                        // SAFETY: callback reads p; disjoint writable outputs remain live throughout.
                        let code = unsafe {
                            $gk(
                                Some(callback),
                                context(p),
                                a,
                                b,
                                pair.key(),
                                &mut out,
                                &mut d,
                            )
                        };
                        if let Some(e) = checked(r, code, &d, quad::gauss_kronrod(f, a, b, pair)) {
                            bits(r, "result bits", out.result, e.result);
                            bits(r, "abserr bits", out.abserr, e.abserr);
                            bits(r, "resabs bits", out.resabs, e.resabs);
                            bits(r, "resasc bits", out.resasc, e.resasc);
                            r.equal("evaluations", out.evaluations, e.evaluations);
                        }
                        calls += 1;
                    }
                }
                assert_eq!(calls, 1914);
                println!("{} rules: {calls} calls", stringify!($t));
            }
            fn samples(r: &mut Report) {
                let rows = rows(include_str!($samples));
                let mut counts = BTreeMap::new();
                for (i, row) in rows.iter().enumerate() {
                    let rule = row["rule"];
                    *counts.entry(rule).or_insert(0) += 1;
                    r.at = format!(
                        "{} samples row {} {} {rule} n={}",
                        stringify!($t),
                        i + 1,
                        row["id"],
                        row["n"]
                    );
                    let x = list::<$t>(row["xs"]);
                    let y = list::<$t>(row["ys"]);
                    let n: usize = row["n"].parse().unwrap();
                    assert_eq!(y.len(), n);
                    let dx = if row["dx"] == "-" {
                        0.0
                    } else {
                        number::<$t>(row["dx"])
                    };
                    let mut out = 0.0;
                    let mut d = detail();
                    // SAFETY: arrays hold n initialized elements; outputs are live, disjoint and exclusive.
                    let (code, core) = unsafe {
                        match rule {
                            "trapezoid" => (
                                $trap(y.as_ptr(), n, dx, &mut out, &mut d),
                                quad::trapezoid(&y, dx),
                            ),
                            "trapezoid_x" => {
                                assert_eq!(x.len(), n);
                                (
                                    $trap_x(x.as_ptr(), y.as_ptr(), n, &mut out, &mut d),
                                    quad::trapezoid_x(&x, &y),
                                )
                            }
                            "simpson" => (
                                $simpson(y.as_ptr(), n, dx, &mut out, &mut d),
                                quad::simpson(&y, dx),
                            ),
                            _ => panic!("unknown sample rule {rule}"),
                        }
                    };
                    r.equal("required success", code, 0);
                    if let Some(e) = checked(r, code, &d, core) {
                        bits(r, "value bits", out, e);
                    }
                }
                assert_eq!(
                    counts,
                    BTreeMap::from([("trapezoid", 64), ("trapezoid_x", 40), ("simpson", 64)])
                );
                assert_eq!(rows.len(), 168);
                println!("{} samples: {} calls", stringify!($t), rows.len());
            }
            fn sequences(r: &mut Report) {
                let rows = rows(include_str!($sequences));
                for (i, row) in rows.iter().enumerate() {
                    r.at = format!(
                        "{} sequences row {} {} epsilon_limit",
                        stringify!($t),
                        i + 1,
                        row["id"]
                    );
                    let terms = list::<$t>(row["terms"]);
                    let mut table = quad::EpsilonTable::<$t>::new();
                    let e = terms.iter().map(|&term| table.push(term)).last().unwrap();
                    let mut out = RmQuadExtrapolation::<$t>::default();
                    let mut d = detail();
                    // SAFETY: terms is a live readable slice; outputs are disjoint and exclusively writable.
                    let code = unsafe { $epsilon(terms.as_ptr(), terms.len(), &mut out, &mut d) };
                    r.equal("required success", code, 0);
                    if let Some(e) = checked(r, code, &d, Ok(e)) {
                        bits(r, "value bits", out.value, e.value);
                        bits(r, "abserr bits", out.abserr, e.abserr);
                    }
                }
                assert_eq!(rows.len(), 7);
                println!("{} sequences: {} calls", stringify!($t), rows.len());
            }
            #[test]
            fn all_fixture_rows_match_core_bits() {
                let mut r = Report::default();
                cases(&mut r);
                qagp_rows(&mut r);
                rules(&mut r);
                samples(&mut r);
                sequences(&mut r);
                assert!(
                    r.failures.is_empty(),
                    "{} failed comparisons:\n{}",
                    r.failures.len(),
                    r.failures.join("\n")
                );
            }
        }
    };
}
replay!(
    f64_replay,
    f64,
    "../../tests/fixtures/cases.tsv",
    "../../tests/fixtures/samples.tsv",
    "../../tests/fixtures/sequences.tsv",
    "../../tests/data/qagp.tsv",
    rm_quad_gauss_legendre,
    rm_quad_gauss_kronrod,
    rm_quad_qag,
    rm_quad_qags,
    rm_quad_qagi,
    rm_quad_qagp,
    rm_quad_tanh_sinh,
    rm_quad_exp_sinh,
    rm_quad_sinh_sinh,
    rm_quad_romberg,
    rm_quad_adaptive_simpson,
    rm_quad_trapezoid,
    rm_quad_trapezoid_x,
    rm_quad_simpson,
    rm_quad_epsilon_limit
);
replay!(
    f32_replay,
    f32,
    "../../tests/fixtures/cases_f32.tsv",
    "../../tests/fixtures/samples_f32.tsv",
    "../../tests/fixtures/sequences_f32.tsv",
    "../../tests/data/qagp_f32.tsv",
    rm_quad_gauss_legendre_f32,
    rm_quad_gauss_kronrod_f32,
    rm_quad_qag_f32,
    rm_quad_qags_f32,
    rm_quad_qagi_f32,
    rm_quad_qagp_f32,
    rm_quad_tanh_sinh_f32,
    rm_quad_exp_sinh_f32,
    rm_quad_sinh_sinh_f32,
    rm_quad_romberg_f32,
    rm_quad_adaptive_simpson_f32,
    rm_quad_trapezoid_f32,
    rm_quad_trapezoid_x_f32,
    rm_quad_simpson_f32,
    rm_quad_epsilon_limit_f32
);
