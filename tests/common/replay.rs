//! The fixture readers and the replay helpers.
//!
//! A test calls a replay helper once per float type with a closure that runs the code under
//! test on one case. The helper replays every row of the fixture file of the type (`<name>.tsv`
//! for f64, `<name>_f32.tsv` for f32) and checks each result by the routes O, X and P. The
//! exact rules are in the header of each fixture file and are repeated at each helper. Every
//! helper panics at the end with the list of every failed row ("failed rows").
//!
//! - [`replay_gauss_legendre`], [`replay_kronrod`]: the fixed rules (`rules.tsv`).
//! - [`replay_routine`]: an adaptive routine (`cases.tsv`).
//! - [`replay_samples`]: a sampled-data rule (`samples.tsv`).
//! - [`replay_sequences`]: the epsilon algorithm (`sequences.tsv`).

use core::cell::Cell;
use core::cmp::Ordering;
use core::marker::PhantomData;
use std::fs;
use std::path::PathBuf;

use ricemath_quad::{Error, Float, Integral, Options, RuleEstimate, Status};

use super::catalog::{Problem, problem};

fn num(field: &str, at: &str) -> f64 {
    let parsed = field.parse::<f64>();
    assert!(parsed.is_ok(), "{at}: bad number {field:?}: {parsed:?}");
    parsed.unwrap_or(f64::NAN)
}

/// An integer field; stops the test on a malformed value.
fn int<P: core::str::FromStr + Default>(field: &str, at: &str) -> P {
    let parsed = field.parse::<P>().ok();
    assert!(parsed.is_some(), "{at}: bad integer {field:?}");
    parsed.unwrap_or_default()
}

/// The fields of a row as an array of the column count `N` of its table.
fn fixed<const N: usize>(f: Vec<String>) -> [String; N] {
    let n = f.len();
    let row: Result<[String; N], _> = f.try_into();
    assert!(row.is_ok(), "row has {n} fields, not {N}");
    row.unwrap_or_else(|_| core::array::from_fn(|_| String::new()))
}

/// The problem row with this id; stops the test when the id has no row.
fn problem_row<'a>(problems: &'a [ProblemRow], id: &str) -> Option<&'a ProblemRow> {
    let prow = problems.iter().find(|p| p.id == id);
    assert!(prow.is_some(), "{id}: problem row");
    prow
}

fn opt(field: &str, at: &str) -> Option<f64> {
    (field != "-").then(|| num(field, at))
}

fn list(field: &str, at: &str) -> Vec<f64> {
    if field == "-" {
        return Vec::new();
    }
    field.split(',').map(|v| num(v, at)).collect()
}

/// The name of the fixture file of `base` for the type `T` (`base.tsv` or `base_f32.tsv`).
macro_rules! file_of {
    ($t:ty, $base:expr) => {{
        let base = $base;
        if <$t as Float>::MANTISSA_DIGITS == 53 {
            format!("{base}.tsv")
        } else {
            format!("{base}_f32.tsv")
        }
    }};
}

/// The data rows of a fixture file as fields, after a check of its column line.
pub(crate) fn read_table(name: &str, columns: &str) -> Vec<Vec<String>> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path);
    assert!(text.is_ok(), "{}: {text:?}", path.display());
    let text = text.unwrap_or_default();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    let n = columns.split('\t').count();
    lines
        .map(|line| {
            let f: Vec<String> = line.split('\t').map(str::to_string).collect();
            assert_eq!(f.len(), n, "{name}: bad row {line:?}");
            f
        })
        .collect()
}

fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// ---- problems ---------------------------------------------------------------------------------

/// One row of `problems.tsv`: a problem with its exact value.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ProblemRow {
    pub(crate) id: String,
    pub(crate) family: String,
    pub(crate) params: Vec<f64>,
    pub(crate) a: f64,
    pub(crate) b: f64,
    pub(crate) class: String,
    pub(crate) hard: bool,
    /// Route O: the exact integral (nearest f64).
    pub(crate) o: f64,
    /// The integral of `|f|`.
    pub(crate) l1: f64,
    /// The float noise of the integrand (see the file header).
    pub(crate) nf: f64,
    pub(crate) ends_finite: bool,
    /// `(x, y, t)`: the catalog function must give `|f(x) - y| <= t`.
    pub(crate) probes: Vec<(f64, f64, f64)>,
}

/// Reads the problem file of `T`.
pub(crate) fn read_problems<T: Float>() -> Vec<ProblemRow> {
    let cols = "id\tfamily\tparams\ta\tb\tclass\thard\to\to_dec\tl1\tnf\tends_finite\tprobes";
    read_table(&file_of!(T, "problems"), cols)
        .into_iter()
        .map(|f| {
            let f: [String; 13] = fixed(f);
            let at = f[0].as_str();
            let probes = f[12]
                .split(',')
                .map(|p| {
                    let v: Vec<f64> = p.split(':').map(|s| num(s, at)).collect();
                    assert_eq!(v.len(), 3, "{at}: bad probe {p:?}");
                    let v: [f64; 3] = v.try_into().unwrap_or([f64::NAN; 3]);
                    (v[0], v[1], v[2])
                })
                .collect();
            ProblemRow {
                id: f[0].clone(),
                family: f[1].clone(),
                params: list(&f[2], at),
                a: num(&f[3], at),
                b: num(&f[4], at),
                class: f[5].clone(),
                hard: f[6] == "1",
                o: num(&f[7], at),
                l1: num(&f[9], at),
                nf: num(&f[10], at),
                ends_finite: f[11] == "1",
                probes,
            }
        })
        .collect()
}

/// One problem of one row, with its limits in the float type `T`.
pub(crate) struct Case<'a, T> {
    pub(crate) problem: &'a Problem,
    pub(crate) row: &'a ProblemRow,
    pub(crate) a: T,
    pub(crate) b: T,
}

/// Evaluates a problem in the float type `T` and counts the calls.
///
/// For f32 the function is computed in f64 and rounded to f32 (the fixture headers define the
/// f32 rows for this).
pub(crate) struct Probe<'a, T> {
    problem: &'a Problem,
    calls: Cell<u32>,
    _t: PhantomData<T>,
}

impl<T: Float> Probe<'_, T> {
    /// `f(x)`, counted.
    pub(crate) fn f(&self, x: T) -> T {
        self.calls.set(self.calls.get() + 1);
        T::from_f64(self.problem.f(x.to_f64()))
    }
}

fn problem_rows<T: Float>() -> Vec<ProblemRow> {
    let rows = read_problems::<T>();
    for r in &rows {
        let p = problem(&r.id);
        assert!(
            p.family.name() == r.family
                && p.params == r.params.as_slice()
                && same(T::from_f64(p.a).to_f64(), r.a)
                && same(T::from_f64(p.b).to_f64(), r.b)
                && p.class.name() == r.class
                && p.hard == r.hard,
            "{}: catalog and fixture differ",
            r.id
        );
    }
    rows
}

/// `a == b` for floats, written through `partial_cmp` (the same result, `NaN` included).
fn same<F: PartialOrd + Copy>(a: F, b: F) -> bool {
    a.partial_cmp(&b) == Some(Ordering::Equal)
}

fn case<T: Float>(row: &ProblemRow) -> Case<'_, T> {
    Case {
        problem: problem(&row.id),
        row,
        a: T::from_f64(row.a),
        b: T::from_f64(row.b),
    }
}

// ---- fixed rules ------------------------------------------------------------------------------

/// One row of `rules.tsv`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RuleRow {
    pub(crate) rule: String,
    pub(crate) id: String,
    pub(crate) o_rule: f64,
    pub(crate) resabs: f64,
    pub(crate) resasc: Option<f64>,
    pub(crate) abserr_lo: Option<f64>,
    pub(crate) abserr_hi: Option<f64>,
    pub(crate) tol: f64,
    pub(crate) est_ok: bool,
}

/// Reads the rule file of `T`.
pub(crate) fn read_rules<T: Float>() -> Vec<RuleRow> {
    let cols = "rule\tid\to_rule\to_rule_dec\tresabs\tresasc\tabserr_lo\tabserr_hi\ttol\test_ok";
    read_table(&file_of!(T, "rules"), cols)
        .into_iter()
        .map(|f| {
            let f: [String; 10] = fixed(f);
            let at = format!("{} {}", f[0], f[1]);
            RuleRow {
                rule: f[0].clone(),
                id: f[1].clone(),
                o_rule: num(&f[2], &at),
                resabs: num(&f[4], &at),
                resasc: opt(&f[5], &at),
                abserr_lo: opt(&f[6], &at),
                abserr_hi: opt(&f[7], &at),
                tol: num(&f[8], &at),
                est_ok: f[9] == "1",
            }
        })
        .collect()
}

/// The result of a rule replay.
#[derive(Debug, Default)]
pub(crate) struct RuleReport {
    /// Rows replayed.
    pub(crate) rows: usize,
    /// The largest `|result - o_rule| / tol`.
    pub(crate) max_o_ratio: f64,
    /// Rows with the error estimate check (gk rows with `est_ok = 1`).
    pub(crate) est_rows: usize,
}

fn rule_rows<T: Float>(rule: &str) -> (Vec<RuleRow>, Vec<ProblemRow>) {
    let rows: Vec<RuleRow> = read_rules::<T>()
        .into_iter()
        .filter(|r| r.rule == rule)
        .collect();
    assert!(
        !rows.is_empty(),
        "{}: no rows for {rule}",
        file_of!(T, "rules")
    );
    (rows, problem_rows::<T>())
}

/// Replays the rows of the Gauss-Legendre rule of `n` points through `rule`.
///
/// Checks of each row: O, `|y - o_rule| <= tol`; P, exactly `n` calls of the probe, and the
/// reversed limits give `-y` (the same bits).
pub(crate) fn replay_gauss_legendre<T, R>(n: u32, mut rule: R) -> RuleReport
where
    T: Float,
    R: FnMut(&Case<'_, T>, &Probe<'_, T>) -> Result<T, Error<T>>,
{
    let name = format!("gl{n}");
    let (rows, problems) = rule_rows::<T>(&name);
    let mut report = RuleReport::default();
    let mut failures = Vec::new();
    for row in &rows {
        let Some(prow) = problem_row(&problems, &row.id) else {
            continue;
        };
        let c = case::<T>(prow);
        let probe = Probe {
            problem: c.problem,
            calls: Cell::new(0),
            _t: PhantomData,
        };
        let at = format!("{name} {}", row.id);
        let y = match rule(&c, &probe) {
            Ok(y) => y,
            Err(e) => {
                failures.push(format!("{at}: error {e}"));
                continue;
            }
        };
        report.rows += 1;
        let err = (y.to_f64() - row.o_rule).abs();
        report.max_o_ratio = report.max_o_ratio.max(err / row.tol);
        if err > row.tol {
            failures.push(format!(
                "{at}: O: {:e} vs {:e} (tol {:e})",
                y.to_f64(),
                row.o_rule,
                row.tol
            ));
        }
        if probe.calls.get() != n {
            failures.push(format!("{at}: P: {} calls, not {n}", probe.calls.get()));
        }
        let rev = Case {
            a: c.b,
            b: c.a,
            ..c
        };
        match rule(
            &rev,
            &Probe {
                problem: c.problem,
                calls: Cell::new(0),
                _t: PhantomData,
            },
        ) {
            Ok(r) if r.to_f64().to_bits() == (-y).to_f64().to_bits() => {}
            other => failures.push(format!(
                "{at}: P: reversed limits give {other:?}, not {:e}",
                -y.to_f64()
            )),
        }
    }
    finish(&file_of!(T, "rules"), &failures);
    report
}

/// Replays the rows of one Gauss-Kronrod pair (`"gk15"` .. `"gk61"`) through `rule`.
///
/// Checks of each row: O, `|result - o_rule| <= tol`, `|resabs - resabs_o| <= tol`,
/// `|resasc - resasc_o| <= 3 tol + 256 eps resasc_o`, `abserr_lo <= abserr <= abserr_hi`;
/// P, `evaluations` equals the probe count and the number of Kronrod points, the reversed
/// limits give `-result` (the same bits) and the same `abserr`, `resabs` and `resasc`, and for
/// `est_ok` rows `|result - o| <= abserr + tol` (`o` the exact integral).
pub(crate) fn replay_kronrod<T, R>(pair: &str, mut rule: R) -> RuleReport
where
    T: Float,
    R: FnMut(&Case<'_, T>, &Probe<'_, T>) -> Result<RuleEstimate<T>, Error<T>>,
{
    let points: u32 = int(pair.get(2..).unwrap_or_default(), "pair name gkNN");
    let (rows, problems) = rule_rows::<T>(pair);
    let e = eps::<T>();
    let mut report = RuleReport::default();
    let mut failures = Vec::new();
    for row in &rows {
        let Some(prow) = problem_row(&problems, &row.id) else {
            continue;
        };
        let c = case::<T>(prow);
        let probe = Probe {
            problem: c.problem,
            calls: Cell::new(0),
            _t: PhantomData,
        };
        let at = format!("{pair} {}", row.id);
        let r = match rule(&c, &probe) {
            Ok(r) => r,
            Err(err) => {
                failures.push(format!("{at}: error {err}"));
                continue;
            }
        };
        report.rows += 1;
        let (res, abserr) = (r.result.to_f64(), r.abserr.to_f64());
        let err = (res - row.o_rule).abs();
        report.max_o_ratio = report.max_o_ratio.max(err / row.tol);
        if err > row.tol {
            failures.push(format!(
                "{at}: O: result {res:e} vs {:e} (tol {:e})",
                row.o_rule, row.tol
            ));
        }
        if (r.resabs.to_f64() - row.resabs).abs() > row.tol {
            failures.push(format!("{at}: O: resabs {} vs {:e}", r.resabs, row.resabs));
        }
        assert!(row.resasc.is_some(), "{at}: gk row has resasc");
        let resasc_o = row.resasc.unwrap_or(f64::NAN);
        if (r.resasc.to_f64() - resasc_o).abs() > 3.0 * row.tol + 256.0 * e * resasc_o {
            failures.push(format!("{at}: O: resasc {} vs {resasc_o:e}", r.resasc));
        }
        assert!(
            row.abserr_lo.is_some() && row.abserr_hi.is_some(),
            "{at}: lo, hi"
        );
        let (lo, hi) = (
            row.abserr_lo.unwrap_or(f64::NAN),
            row.abserr_hi.unwrap_or(f64::NAN),
        );
        if !(lo <= abserr && abserr <= hi) {
            failures.push(format!(
                "{at}: O: abserr {abserr:e} not in [{lo:e}, {hi:e}]"
            ));
        }
        if probe.calls.get() != points || r.evaluations != points {
            failures.push(format!(
                "{at}: P: {} calls, evaluations {}, not {points}",
                probe.calls.get(),
                r.evaluations
            ));
        }
        if row.est_ok {
            report.est_rows += 1;
            if (res - prow.o).abs() > abserr + row.tol {
                failures.push(format!(
                    "{at}: P: true error {:e} > abserr {abserr:e}",
                    (res - prow.o).abs()
                ));
            }
        }
        let rev = Case {
            a: c.b,
            b: c.a,
            ..c
        };
        match rule(
            &rev,
            &Probe {
                problem: c.problem,
                calls: Cell::new(0),
                _t: PhantomData,
            },
        ) {
            Ok(s)
                if s.result.to_f64().to_bits() == (-r.result).to_f64().to_bits()
                    && (s.abserr, s.resabs, s.resasc) == (r.abserr, r.resabs, r.resasc) => {}
            other => failures.push(format!("{at}: P: reversed limits give {other:?}")),
        }
    }
    finish(&file_of!(T, "rules"), &failures);
    report
}

// ---- adaptive routines ------------------------------------------------------------------------

/// One row of `cases.tsv`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CaseRow {
    pub(crate) routine: String,
    pub(crate) id: String,
    pub(crate) epsabs: f64,
    pub(crate) epsrel: f64,
    pub(crate) tol: f64,
    pub(crate) max_evals: u32,
    /// True for `expect = converged`.
    pub(crate) converged: bool,
    /// Route X (scipy), where it converged.
    pub(crate) x: Option<f64>,
}

/// Reads the case file of `T`.
pub(crate) fn read_cases<T: Float>() -> Vec<CaseRow> {
    let cols = "routine\tid\tepsabs\tepsrel\ttol\tmax_evals\texpect\tx\tx_neval\tx_ier";
    read_table(&file_of!(T, "cases"), cols)
        .into_iter()
        .map(|f| {
            let f: [String; 10] = fixed(f);
            let at = format!("{} {}", f[0], f[1]);
            assert!(f[6] == "converged" || f[6] == "any", "{at}: bad expect");
            CaseRow {
                routine: f[0].clone(),
                id: f[1].clone(),
                epsabs: num(&f[2], &at),
                epsrel: num(&f[3], &at),
                tol: num(&f[4], &at),
                max_evals: int(&f[5], &at),
                converged: f[6] == "converged",
                x: opt(&f[7], &at),
            }
        })
        .collect()
}

/// The result of a routine replay.
#[derive(Debug, Default)]
pub(crate) struct Report {
    /// Rows replayed.
    pub(crate) rows: usize,
    /// Rows with `expect = converged`.
    pub(crate) converged_rows: usize,
    /// Rows of the other kind that the routine still reported as converged.
    pub(crate) converged_extra: usize,
    /// The sum of the evaluations over the rows (the first run of each row).
    pub(crate) evaluations: u64,
    /// The largest `|value - o| / tol` over the converged rows.
    pub(crate) max_o_ratio: f64,
}

type Run<T> = Result<Integral<T>, Error<T>>;

fn check_run<T: Float>(
    result: Run<T>,
    calls: u32,
    o: &Options<T>,
    at: &str,
    fails: &mut Vec<String>,
) -> Option<Integral<T>> {
    match result {
        Ok(r) => {
            if calls != r.evaluations {
                fails.push(format!(
                    "{at}: P: evaluations {} but {calls} calls",
                    r.evaluations
                ));
            }
            if r.evaluations > o.max_evaluations {
                fails.push(format!(
                    "{at}: P: evaluations {} > max {}",
                    r.evaluations, o.max_evaluations
                ));
            }
            if !(r.value.is_finite() && r.abserr.is_finite() && r.abserr >= T::ZERO) {
                fails.push(format!(
                    "{at}: P: value {} or abserr {} not finite",
                    r.value, r.abserr
                ));
            }
            Some(r)
        }
        Err(e) => {
            fails.push(format!("{at}: error {e}"));
            None
        }
    }
}

fn run_case<T, S>(
    solver: &mut S,
    c: &Case<'_, T>,
    o: &Options<T>,
    at: &str,
    fails: &mut Vec<String>,
) -> Option<Integral<T>>
where
    T: Float,
    S: FnMut(&Case<'_, T>, &Probe<'_, T>, &Options<T>) -> Run<T>,
{
    let probe = Probe {
        problem: c.problem,
        calls: Cell::new(0),
        _t: PhantomData,
    };
    let result = solver(c, &probe, o);
    check_run(result, probe.calls.get(), o, at, fails)
}

/// Replays every row of `routine` in the case file of `T` through `solver`.
///
/// `solver` gets the case (problem and limits in `T`), a counting probe of the integrand and
/// the options of the row (`epsabs`, `epsrel`, `max_evaluations = max_evals`). Checks:
///
/// - Every row: `Ok`, or `Err(NonFiniteValue)` for an `any` row; `evaluations` equals the probe
///   count and is at most `max_evals`; value and `abserr` finite, `abserr >= 0`.
/// - `converged` rows: status `Converged`; O, `|value - o| <= tol`; the routine's own claim
///   `abserr <= 2 * options.tolerance(value)`; X, `|value - x| <= tol + |x - o|` where the row
///   has `x`; P for class smooth, `|value - o| <= abserr + 64 eps max(l1, nf)`; P for finite
///   limits, the reversed limits give `Converged` and `|value + o| <= tol`; P for class smooth
///   with finite limits, the runs on `[a, m]` and `[m, b]` (`m = (a + b) / 2`) give `Converged`
///   and their sum is within `2 tol` of `o`.
pub(crate) fn replay_routine<T, S>(routine: &str, mut solver: S) -> Report
where
    T: Float,
    S: FnMut(&Case<'_, T>, &Probe<'_, T>, &Options<T>) -> Run<T>,
{
    let file = file_of!(T, "cases");
    let rows: Vec<CaseRow> = read_cases::<T>()
        .into_iter()
        .filter(|r| r.routine == routine)
        .collect();
    assert!(!rows.is_empty(), "{file}: no rows for {routine}");
    let problems = problem_rows::<T>();
    let e = eps::<T>();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for row in &rows {
        let Some(prow) = problem_row(&problems, &row.id) else {
            continue;
        };
        let c = case::<T>(prow);
        let mut o = Options::<T>::default();
        o.epsabs = T::from_f64(row.epsabs);
        o.epsrel = T::from_f64(row.epsrel);
        o.max_evaluations = row.max_evals;
        let at = format!("{routine} {}", row.id);
        report.rows += 1;
        let probe = Probe {
            problem: c.problem,
            calls: Cell::new(0),
            _t: PhantomData,
        };
        let first = solver(&c, &probe, &o);
        if let (Err(Error::NonFiniteValue { .. }), false) = (&first, row.converged) {
            continue;
        }
        let Some(r) = check_run(first, probe.calls.get(), &o, &at, &mut failures) else {
            continue;
        };
        report.evaluations += u64::from(r.evaluations);
        if !row.converged {
            if r.status == Status::Converged {
                report.converged_extra += 1;
            }
            continue;
        }
        report.converged_rows += 1;
        let v = r.value.to_f64();
        let err = (v - prow.o).abs();
        report.max_o_ratio = report.max_o_ratio.max(err / row.tol);
        if r.status != Status::Converged {
            failures.push(format!("{at}: status {:?}, not Converged", r.status));
            continue;
        }
        if err > row.tol {
            failures.push(format!(
                "{at}: O: {v:e} vs {:e} (tol {:e})",
                prow.o, row.tol
            ));
        }
        if r.abserr.to_f64() > 2.0 * o.tolerance(r.value).to_f64() {
            failures.push(format!(
                "{at}: P: Converged with abserr {} > tolerance",
                r.abserr
            ));
        }
        if let Some(x) = row.x {
            if (v - x).abs() > row.tol + (x - prow.o).abs() {
                failures.push(format!("{at}: X: {v:e} vs scipy {x:e}"));
            }
        }
        if prow.class == "smooth" && err > r.abserr.to_f64() + 64.0 * e * prow.l1.max(prow.nf) {
            failures.push(format!("{at}: P: true error {err:e} > abserr {}", r.abserr));
        }
        check_limits(&mut solver, &c, row.tol, &o, &at, &mut failures);
    }
    finish(&file, &failures);
    report
}

/// Route P of [`replay_routine`] for finite limits: the reversed limits give `Converged` and
/// `|value + o| <= tol`; for class smooth, the halves `[a, m]` and `[m, b]` give `Converged`
/// and their sum is within `2 tol` of `o`.
fn check_limits<T, S>(
    solver: &mut S,
    c: &Case<'_, T>,
    tol: f64,
    o: &Options<T>,
    at: &str,
    failures: &mut Vec<String>,
) where
    T: Float,
    S: FnMut(&Case<'_, T>, &Probe<'_, T>, &Options<T>) -> Run<T>,
{
    let prow = c.row;
    let finite = prow.a.is_finite() && prow.b.is_finite();
    if finite {
        let rev = Case {
            a: c.b,
            b: c.a,
            ..*c
        };
        match run_case(solver, &rev, o, at, failures) {
            Some(s)
                if s.status == Status::Converged && (s.value.to_f64() + prow.o).abs() <= tol => {}
            other => failures.push(format!("{at}: P: reversed limits give {other:?}")),
        }
    }
    if finite && prow.class == "smooth" {
        let m = T::HALF * (c.a + c.b);
        let left = run_case(solver, &Case { b: m, ..*c }, o, at, failures);
        let right = run_case(solver, &Case { a: m, ..*c }, o, at, failures);
        match (left, right) {
            (Some(l), Some(r2))
                if l.status == Status::Converged && r2.status == Status::Converged =>
            {
                let s = l.value.to_f64() + r2.value.to_f64();
                if (s - prow.o).abs() > 2.0 * tol {
                    failures.push(format!("{at}: P: halves sum to {s:e}, not {:e}", prow.o));
                }
            }
            other => failures.push(format!("{at}: P: halves give {other:?}")),
        }
    }
}

// ---- sampled data -----------------------------------------------------------------------------

/// One row of `samples.tsv`, with its data in the float type `T`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SampleCase<T> {
    pub(crate) rule: String,
    pub(crate) id: String,
    /// The spacing (rules `trapezoid` and `simpson`).
    pub(crate) dx: Option<T>,
    /// The sample points (rule `trapezoid_x`; empty for the others).
    pub(crate) x: Vec<T>,
    /// The sample values.
    pub(crate) y: Vec<T>,
    pub(crate) o: f64,
    pub(crate) x_scipy: f64,
    pub(crate) tol: f64,
    pub(crate) exact_poly: bool,
}

/// Reads the sample file of `T`.
pub(crate) fn read_samples<T: Float>() -> Vec<SampleCase<T>> {
    let cols = "rule\tid\tn\tdx\txs\tys\to\to_dec\tx\ttol\texact_poly";
    read_table(&file_of!(T, "samples"), cols)
        .into_iter()
        .map(|f| {
            let f: [String; 11] = fixed(f);
            let at = format!("{} {} {}", f[0], f[1], f[2]);
            let n: usize = int(&f[2], &at);
            let y: Vec<T> = list(&f[5], &at).into_iter().map(T::from_f64).collect();
            assert_eq!(y.len(), n, "{at}: ys");
            SampleCase {
                rule: f[0].clone(),
                id: f[1].clone(),
                dx: opt(&f[3], &at).map(T::from_f64),
                x: list(&f[4], &at).into_iter().map(T::from_f64).collect(),
                y,
                o: num(&f[6], &at),
                x_scipy: num(&f[8], &at),
                tol: num(&f[9], &at),
                exact_poly: f[10] == "1",
            }
        })
        .collect()
}

/// Replays every row of `rule` (`trapezoid`, `trapezoid_x` or `simpson`) through `f`.
///
/// Checks: O, `|y - o| <= tol`; X, `|y - x| <= tol + |x - o|`; P, for `exact_poly` rows
/// `|y - o_problem| <= tol`, and the reversed data (`x` and `y` reversed; for `trapezoid` and
/// for `simpson` with an odd number of samples: `y` reversed and `-dx`) give `|y_rev + o| <= tol`.
/// Returns the number of rows.
pub(crate) fn replay_samples<T, R>(rule: &str, mut f: R) -> usize
where
    T: Float,
    R: FnMut(&SampleCase<T>) -> Result<T, Error<T>>,
{
    let file = file_of!(T, "samples");
    let rows: Vec<SampleCase<T>> = read_samples::<T>()
        .into_iter()
        .filter(|r| r.rule == rule)
        .collect();
    assert!(!rows.is_empty(), "{file}: no rows for {rule}");
    let problems = problem_rows::<T>();
    let mut failures = Vec::new();
    for row in &rows {
        let at = format!("{rule} {} n={}", row.id, row.y.len());
        let y = match f(row) {
            Ok(y) => y.to_f64(),
            Err(e) => {
                failures.push(format!("{at}: error {e}"));
                continue;
            }
        };
        if (y - row.o).abs() > row.tol {
            failures.push(format!("{at}: O: {y:e} vs {:e} (tol {:e})", row.o, row.tol));
        }
        if (y - row.x_scipy).abs() > row.tol + (row.x_scipy - row.o).abs() {
            failures.push(format!("{at}: X: {y:e} vs scipy {:e}", row.x_scipy));
        }
        if row.exact_poly {
            let Some(prow) = problem_row(&problems, &row.id) else {
                continue;
            };
            let o = prow.o;
            if (y - o).abs() > row.tol {
                failures.push(format!("{at}: P: {y:e} is not the exact {o:e}"));
            }
        }
        let odd = row.y.len() % 2 == 1;
        if rule != "simpson" || odd {
            let mut rev = row.clone();
            rev.y.reverse();
            rev.x.reverse();
            rev.dx = row.dx.map(|d| -d);
            match f(&rev) {
                Ok(r) if (r.to_f64() + row.o).abs() <= row.tol => {}
                other => failures.push(format!("{at}: P: reversed data give {other:?}")),
            }
        }
    }
    finish(&file, &failures);
    rows.len()
}

// ---- sequences --------------------------------------------------------------------------------

/// One row of `sequences.tsv`, with its terms in the float type `T`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SequenceRow<T> {
    pub(crate) id: String,
    pub(crate) terms: Vec<T>,
    pub(crate) o: f64,
    pub(crate) x: f64,
    pub(crate) tol: f64,
}

/// Reads the sequence file of `T`.
pub(crate) fn read_sequences<T: Float>() -> Vec<SequenceRow<T>> {
    read_table(&file_of!(T, "sequences"), "id\tterms\to\to_dec\tx\ttol")
        .into_iter()
        .map(|f| {
            let f: [String; 6] = fixed(f);
            SequenceRow {
                id: f[0].clone(),
                terms: list(&f[1], &f[0]).into_iter().map(T::from_f64).collect(),
                o: num(&f[2], &f[0]),
                x: num(&f[4], &f[0]),
                tol: num(&f[5], &f[0]),
            }
        })
        .collect()
}

/// Replays every sequence through `f`, which gets the terms and returns the extrapolated value
/// and its error estimate after the last term.
///
/// Checks: O, `|value - o| <= tol`; X, `|value - x| <= tol + |x - o|` (`x` from
/// `mpmath.shanks`); P, `abserr >= 0` and not NaN. Returns the number of rows.
pub(crate) fn replay_sequences<T, R>(mut f: R) -> usize
where
    T: Float,
    R: FnMut(&[T]) -> (T, T),
{
    let file = file_of!(T, "sequences");
    let rows = read_sequences::<T>();
    let mut failures = Vec::new();
    for row in &rows {
        let (v, abserr) = f(&row.terms);
        let v = v.to_f64();
        if (v - row.o).abs() > row.tol {
            failures.push(format!(
                "{}: O: {v:e} vs {:e} (tol {:e})",
                row.id, row.o, row.tol
            ));
        }
        if (v - row.x).abs() > row.tol + (row.x - row.o).abs() {
            failures.push(format!("{}: X: {v:e} vs mpmath.shanks {:e}", row.id, row.x));
        }
        if abserr.is_nan() || abserr < T::ZERO {
            failures.push(format!("{}: P: abserr {abserr}", row.id));
        }
    }
    finish(&file, &failures);
    rows.len()
}

#[cfg(test)]
mod mutation_tests {
    use super::*;
    use core::panic::AssertUnwindSafe;
    use std::panic::catch_unwind;

    fn fixtures_available() -> bool {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .is_dir()
    }

    fn diagnostic(f: impl FnOnce()) -> String {
        catch_unwind(AssertUnwindSafe(f))
            .err()
            .map_or_else(String::new, |e| *e.downcast::<String>().unwrap())
    }

    fn x_edge(o: f64, x: f64, tol: f64) -> Option<f64> {
        let cap = tol + (x - o).abs();
        let v = f64::from_bits((x + cap).to_bits().checked_sub(1)?);
        (x + cap > 0.0 && (v - x).abs() <= cap && (v - x).abs() > tol - (x - o).abs()).then_some(v)
    }

    fn rejects(f: impl FnOnce(), diagnostic: &str) {
        let error = catch_unwind(AssertUnwindSafe(f)).expect_err("bad result was accepted");
        let message = error.downcast_ref::<String>().map_or_else(
            || *error.downcast_ref::<&str>().expect("panic text"),
            String::as_str,
        );
        for part in diagnostic.split('|') {
            assert!(message.contains(part), "{message:?} lacks {part:?}");
        }
    }

    fn kronrod<T: Float>(c: &Case<'_, T>, p: &Probe<'_, T>) -> Result<RuleEstimate<T>, Error<T>> {
        ricemath_quad::gauss_kronrod(|x| p.f(x), c.a, c.b, ricemath_quad::Pair::Gk15)
    }

    fn sampled(s: &SampleCase<f64>) -> Result<f64, Error<f64>> {
        match s.rule.as_str() {
            "trapezoid" => ricemath_quad::sampled::trapezoid(&s.y, s.dx.unwrap()),
            "trapezoid_x" => ricemath_quad::sampled::trapezoid_x(&s.x, &s.y),
            _ => ricemath_quad::sampled::simpson(&s.y, s.dx.unwrap()),
        }
    }

    fn sequence(terms: &[f64]) -> (f64, f64) {
        let mut t = ricemath_quad::extrapolation::EpsilonTable::new();
        let last = terms.iter().map(|&v| t.push(v)).last().unwrap();
        (last.value, last.abserr)
    }

    #[test]
    fn parsing_and_failure_aggregation() {
        // Given parser boundaries, when parsed, then values and diagnostics remain exact.
        assert_eq!(num("2.5", "number").to_bits(), 2.5_f64.to_bits());
        assert_eq!(opt("2.5", "option"), Some(2.5));
        assert_eq!(list("2.5,-3", "list"), vec![2.5, -3.0]);
        assert_eq!(file_of!(f64, "rules"), "rules.tsv");
        assert_eq!(file_of!(f32, "rules"), "rules_f32.tsv");
        assert_eq!(eps::<f64>().to_bits(), f64::EPSILON.to_bits());
        assert_eq!(eps::<f32>().to_bits(), f64::from(f32::EPSILON).to_bits());
        rejects(
            || finish("file", &["first".into(), "second".into()]),
            "file: 2 failed rows:\nfirst\nsecond",
        );
        let p = Probe::<f64> {
            problem: problem("power.k2"),
            calls: Cell::new(0),
            _t: PhantomData,
        };
        assert_eq!(p.calls.get(), 0);
        for x in [0.25, 0.5] {
            assert_eq!(p.f(x).to_bits(), p.problem.f(x).to_bits());
        }
        assert_eq!(p.calls.get(), 2);
    }

    #[test]
    fn run_validation_boundaries() {
        // Given independent faults, when checked, then exactly the matching check fails.
        let mut o = Options::<f64>::default();
        o.max_evaluations = 2;
        let good = Integral {
            value: 1.0,
            abserr: 0.0,
            evaluations: 2,
            steps: 1,
            status: Status::Converged,
        };
        for (calls, value, abserr, evaluations, expected) in [
            (2, 1.0, 0.0, 2, ""),
            (1, 1.0, 0.0, 2, "evaluations 2 but 1 calls"),
            (3, 1.0, 0.0, 3, "evaluations 3 > max 2"),
            (2, f64::INFINITY, 0.0, 2, "not finite"),
            (2, 1.0, f64::INFINITY, 2, "not finite"),
            (2, 1.0, -1.0, 2, "not finite"),
        ] {
            let r = Integral {
                value,
                abserr,
                evaluations,
                ..good
            };
            let mut fails = Vec::new();
            assert_eq!(check_run(Ok(r), calls, &o, "case", &mut fails), Some(r));
            if expected.is_empty() {
                assert_eq!(fails, Vec::<String>::new());
            } else {
                assert_eq!(fails.len(), 1);
                assert!(fails[0].contains(expected));
            }
        }
        let mut fails = Vec::new();
        assert!(
            check_run(
                Err(Error::InvalidInput { reason: "bad" }),
                0,
                &o,
                "case",
                &mut fails
            )
            .is_none()
        );
        assert_eq!(fails.len(), 1);
        assert!(fails[0].contains("case: error"));
    }

    #[test]
    fn replay_rejects_corrupt_fixed_rules() {
        if !fixtures_available() {
            return;
        }
        // Given a correct kernel with one corrupt field, replay must name that field.
        for mode in 0..7 {
            let label = [
                "O: result",
                "O: resabs",
                "O: resasc",
                "O: abserr",
                "P:",
                "P: reversed",
                "P: true error",
            ][mode];
            rejects(
                || {
                    replay_kronrod::<f64, _>("gk15", |c, p| {
                        let mut r = kronrod(c, p)?;
                        match mode {
                            0 | 6 => r.result += 1.0,
                            1 => r.resabs += 1.0,
                            2 => r.resasc += 1.0,
                            3 => r.abserr = -1.0,
                            4 => r.evaluations += 1,
                            _ => {
                                if c.a > c.b {
                                    r.abserr += 1.0;
                                }
                            }
                        }
                        Ok(r)
                    });
                },
                label,
            );
        }
        rejects(
            || {
                replay_gauss_legendre::<f64, _>(2, |c, p| {
                    ricemath_quad::gauss_legendre(|x| p.f(x), c.a, c.b, 2).map(|v| v + 1.0)
                });
            },
            "O:",
        );
        rejects(
            || {
                replay_gauss_legendre::<f64, _>(2, |_, _| {
                    Err(Error::InvalidInput { reason: "injected" })
                });
            },
            "error",
        );
        rejects(
            || {
                replay_kronrod::<f64, _>("gk15", |_, _| {
                    Err(Error::InvalidInput { reason: "injected" })
                });
            },
            "error",
        );
    }

    #[test]
    fn replay_rejects_corrupt_routines() {
        if !fixtures_available() {
            return;
        }
        // Given independent result faults, when replayed, then each route rejects them.
        for mode in 0..8 {
            let label = [
                "O:|X:|P: true error",
                "status",
                "Converged with abserr",
                "evaluations",
                "reversed",
                "halves",
                "X:",
                "halves sum",
            ][mode];
            rejects(
                || {
                    replay_routine::<f64, _>("qags", |c, p, o| {
                        let mut w = ricemath_quad::Workspace::<_, 50>::new();
                        let mut r = ricemath_quad::qags::qags(|x| p.f(x), c.a, c.b, o, &mut w)?;
                        match mode {
                            0 => {
                                if c.row.class == "smooth" {
                                    r.value += 1.0;
                                }
                            }
                            1 => r.status = Status::Roundoff,
                            2 => r.abserr = 1e10,
                            3 => r.evaluations += 1,
                            4 => {
                                if c.a > c.b {
                                    r.value += 1.0;
                                }
                            }
                            5 => {
                                if (c.a.to_bits() != c.row.a.to_bits()
                                    || c.b.to_bits() != c.row.b.to_bits())
                                    && same(c.a, c.row.a)
                                {
                                    r.status = Status::Roundoff;
                                }
                            }
                            _ => {
                                let primary = (c.a, c.b) == (c.row.a, c.row.b);
                                if c.row.id == "power.k0" && c.a < c.b && primary == (mode == 6) {
                                    r.value += 1e-4;
                                }
                            }
                        }
                        Ok(r)
                    });
                },
                label,
            );
        }
        rejects(
            || {
                replay_routine::<f64, _>("qags", |_, _, _| {
                    Err(Error::InvalidInput { reason: "injected" })
                });
            },
            "error",
        );
    }

    #[test]
    fn replay_rejects_corrupt_samples_and_sequences() {
        if !fixtures_available() {
            return;
        }
        // Given bad values or errors, replay must reject every supported sampled rule.
        for rule in ["trapezoid", "trapezoid_x", "simpson"] {
            rejects(
                || {
                    replay_samples::<f64, _>(rule, |_| Ok(1e20));
                },
                "O:|X:|is not the exact",
            );
            rejects(
                || {
                    replay_samples::<f64, _>(rule, |_| {
                        Err(Error::InvalidInput { reason: "injected" })
                    });
                },
                "error",
            );
        }
        for rule in ["trapezoid", "trapezoid_x", "simpson"] {
            rejects(
                || {
                    replay_samples::<f64, _>(rule, |s| {
                        sampled(s).map(|v| if s.id == "power.k1" { v + 1e-4 } else { v })
                    });
                },
                "X:",
            );
            rejects(
                || {
                    replay_samples::<f64, _>(rule, |s| {
                        let reversed =
                            s.dx.is_some_and(|d| d < 0.0) || s.x.windows(2).any(|w| w[0] > w[1]);
                        sampled(s).map(|v| if reversed { v + 1.0 } else { v })
                    });
                },
                "P: reversed",
            );
        }
        let row = read_sequences::<f64>()
            .into_iter()
            .find(|r| r.o > 0.0)
            .unwrap();
        rejects(
            || {
                replay_sequences::<f64, _>(|terms| {
                    if terms == row.terms {
                        (row.o + 1e-4, 0.0)
                    } else {
                        sequence(terms)
                    }
                });
            },
            "X:",
        );
        for error in [-1.0, f64::NAN] {
            rejects(
                || {
                    replay_sequences::<f64, _>(|terms| {
                        let v = sequence(terms).0;
                        (v, error)
                    });
                },
                "P: abserr",
            );
        }
        rejects(
            || {
                replay_sequences::<f64, _>(|_| (1e20, 0.0));
            },
            "O:|X:",
        );
    }
    #[test]
    fn correct_kernels_pass_all_routes() {
        if !fixtures_available() {
            return;
        }
        // Given real kernels, replay accepts both precisions and reports populated routes.
        let expected = read_rules::<f64>()
            .into_iter()
            .filter(|r| r.rule == "gl2")
            .map(|r| {
                let p = problem(&r.id);
                let v = ricemath_quad::gauss_legendre(|x| p.f(x), p.a, p.b, 2).unwrap();
                (v - r.o_rule).abs() / r.tol
            })
            .fold(0.0_f64, f64::max);
        let gl = replay_gauss_legendre::<f64, _>(2, |c, p| {
            ricemath_quad::gauss_legendre(|x| p.f(x), c.a, c.b, 2)
        });
        assert_eq!(gl.max_o_ratio.to_bits(), expected.to_bits());
        assert_eq!(
            gl.rows,
            read_rules::<f64>()
                .iter()
                .filter(|r| r.rule == "gl2")
                .count()
        );
        rejects(
            || {
                replay_gauss_legendre::<f64, _>(2, |c, p| {
                    ricemath_quad::gauss_legendre(|x| p.f(x), c.a, c.b, 2)
                        .map(|v| if c.a > c.b { v + 1.0 } else { v })
                });
            },
            "reversed",
        );
        for row in read_problems::<f64>() {
            if row.id == "power.k2" || row.id == "power.am0.5" {
                let expected = ProblemRow {
                    ends_finite: row.id == "power.k2",
                    ..row.clone()
                };
                assert_eq!(row, expected);
            }
        }
        let r = replay_kronrod::<f64, _>("gk15", kronrod);
        assert_eq!(r.rows, 58);
        assert!(r.est_rows > 0 && r.max_o_ratio > 0.0 && r.max_o_ratio <= 1.0);
        routine_kernels_pass();
        sample_kernels_pass();
        assert_eq!(
            replay_sequences::<f64, _>(|terms| {
                let last = sequence(terms);
                (last.0, 0.0)
            }),
            read_sequences::<f64>().len()
        );
    }

    /// The qags and qagi part of `correct_kernels_pass_all_routes`.
    fn routine_kernels_pass() {
        for routine in ["qags", "qagi"] {
            let cases = read_cases::<f64>();
            let mut extra = 0;
            let mut evaluations = 0_u64;
            let mut ratio = 0.0_f64;
            let r = replay_routine::<f64, _>(routine, |c, p, o| {
                let mut w = ricemath_quad::Workspace::<_, 50>::new();
                if (c.a, c.b) != (c.row.a, c.row.b) {
                    assert!(c.row.a.is_finite() && c.row.b.is_finite());
                    if (c.a, c.b) != (c.row.b, c.row.a) {
                        assert_eq!(c.row.class, "smooth");
                        let m = c.row.a.midpoint(c.row.b);
                        assert!((c.a, c.b) == (c.row.a, m) || (c.a, c.b) == (m, c.row.b));
                    }
                }
                let result = if routine == "qagi" {
                    ricemath_quad::qagi::qagi(|x| p.f(x), c.a, c.b, o, &mut w)
                } else {
                    ricemath_quad::qags::qags(|x| p.f(x), c.a, c.b, o, &mut w)
                }?;
                if same(c.a, c.row.a) && same(c.b, c.row.b) {
                    let row = cases
                        .iter()
                        .find(|r| r.routine == routine && r.id == c.row.id)
                        .unwrap();
                    evaluations += u64::from(result.evaluations);
                    if row.converged {
                        ratio = ratio.max((result.value - c.row.o).abs() / row.tol);
                    } else if result.status == Status::Converged {
                        extra += 1;
                    }
                }
                Ok(result)
            });
            assert_eq!(r.evaluations, evaluations);
            assert_eq!(r.converged_extra, extra);
            assert_eq!(r.max_o_ratio.to_bits(), ratio.to_bits());
            let rows = cases.iter().filter(|r| r.routine == routine);
            assert_eq!(r.rows, rows.count());
            assert!(r.converged_rows > 0 && r.evaluations > 0 && r.max_o_ratio > 0.0);
        }
    }

    /// The sampled-data part of `correct_kernels_pass_all_routes`.
    fn sample_kernels_pass() {
        for rule in ["trapezoid", "trapezoid_x", "simpson"] {
            let calls = Cell::new(0_usize);
            let n = replay_samples::<f64, _>(rule, |c| {
                calls.set(calls.get() + 1);
                match rule {
                    "trapezoid" => ricemath_quad::sampled::trapezoid(&c.y, c.dx.unwrap()),
                    "trapezoid_x" => ricemath_quad::sampled::trapezoid_x(&c.x, &c.y),
                    _ => ricemath_quad::sampled::simpson(&c.y, c.dx.unwrap()),
                }
            });
            let rows = read_samples::<f64>();
            assert_eq!(n, rows.iter().filter(|r| r.rule == rule).count());
            let expected: usize = rows
                .iter()
                .filter(|r| r.rule == rule)
                .map(|r| {
                    if rule == "simpson" && r.y.chunks_exact(2).remainder().is_empty() {
                        1
                    } else {
                        2
                    }
                })
                .sum();
            assert_eq!(calls.get(), expected);
        }
    }

    #[test]
    fn kronrod_deviation_tolerance_boundary() {
        // Given the deviation bound, equality passes and values above it fail for zero and positive means.
        if !fixtures_available() {
            return;
        }
        let rows = read_rules::<f64>();
        let zero = rows
            .iter()
            .find(|r| r.rule == "gk15" && r.resasc == Some(0.0))
            .unwrap();
        let positive = rows
            .iter()
            .find(|r| r.rule == "gk15" && r.resasc.unwrap() > 0.0)
            .unwrap();
        for row in [zero, positive] {
            let base = row.resasc.unwrap();
            let bound = 3.0 * row.tol + 256.0 * f64::EPSILON * base;
            let deviations = if base == 0.0 {
                vec![bound, f64::from_bits(bound.to_bits() + 1)]
            } else {
                vec![base + 2.0 * bound]
            };
            for deviation in deviations {
                let run = || {
                    replay_kronrod::<f64, _>("gk15", |c, p| {
                        let mut r = kronrod(c, p)?;
                        if c.row.id == row.id {
                            r.resasc = deviation;
                        }
                        Ok(r)
                    });
                };
                if (deviation - base).abs() > bound {
                    rejects(run, "O: resasc");
                } else {
                    run();
                }
            }
        }
    }

    #[test]
    fn legendre_tolerance_boundary() {
        // Given an exactly representable tolerance edge, when replayed, then equality passes.
        if !fixtures_available() {
            return;
        }
        let row = read_rules::<f64>()
            .into_iter()
            .find(|r| {
                r.rule.starts_with("gl") && same(((r.o_rule + r.tol) - r.o_rule).abs(), r.tol)
            })
            .unwrap();
        let n = row.rule[2..].parse().unwrap();
        let edge = row.o_rule + row.tol;
        replay_gauss_legendre::<f64, _>(n, |c, p| {
            ricemath_quad::gauss_legendre(|x| p.f(x), c.a, c.b, n).map(|value| {
                if c.row.id == row.id {
                    if c.a > c.b { -edge } else { edge }
                } else {
                    value
                }
            })
        });
    }

    #[test]
    fn kronrod_honesty_equality_has_no_extra_diagnostic() {
        // Given a negative estimate with zero honesty margin, only its interval check fails.
        if !fixtures_available() {
            return;
        }
        let row = read_rules::<f64>()
            .into_iter()
            .find(|r| r.rule == "gk15" && r.est_ok)
            .unwrap();
        let error = catch_unwind(AssertUnwindSafe(|| {
            replay_kronrod::<f64, _>("gk15", |c, p| {
                let mut r = kronrod(c, p)?;
                if c.row.id == row.id {
                    r.result = if c.a > c.b { -c.row.o } else { c.row.o };
                    r.abserr = -row.tol;
                }
                Ok(r)
            });
        }))
        .expect_err("negative estimate passed");
        let message = error.downcast::<String>().unwrap();
        assert!(message.contains("O: abserr"));
        assert!(!message.contains("P: true error"), "{message}");
    }

    #[test]
    fn unexpected_convergence_is_counted() {
        // Given successful any-status rows, when replayed, then each contributes to the extra count.
        if !fixtures_available() {
            return;
        }
        let rows = read_cases::<f64>();
        let report = replay_routine::<f64, _>("qags", |c, p, o| {
            let row = rows
                .iter()
                .find(|r| r.routine == "qags" && r.id == c.row.id)
                .unwrap();
            if !row.converged {
                return Ok(Integral {
                    value: 0.0,
                    abserr: 0.0,
                    evaluations: 0,
                    steps: 0,
                    status: Status::Converged,
                });
            }
            let mut workspace = ricemath_quad::Workspace::<_, 50>::new();
            ricemath_quad::qags::qags(|x| p.f(x), c.a, c.b, o, &mut workspace)
        });
        let expected = rows
            .iter()
            .filter(|r| r.routine == "qags" && !r.converged)
            .count();
        assert!(expected > 0);
        assert_eq!(report.converged_extra, expected);
    }

    #[test]
    fn routine_error_estimate_boundaries() {
        // Given convergence and noise bounds, equality never adds a false diagnostic and excess is rejected.
        if !fixtures_available() {
            return;
        }
        for mode in 0..4 {
            let message = diagnostic(|| {
                replay_routine::<f64, _>("qags", |c, p, o| {
                    let mut w = ricemath_quad::Workspace::<_, 50>::new();
                    let mut r = ricemath_quad::qags::qags(|x| p.f(x), c.a, c.b, o, &mut w)?;
                    let bound = 2.0 * o.tolerance(r.value);
                    if mode < 2 {
                        r.abserr = if mode == 0 {
                            bound
                        } else {
                            f64::from_bits(bound.to_bits() + 1)
                        };
                    } else if c.row.id == "power.k2" && (c.a, c.b) == (c.row.a, c.row.b) {
                        let noise = 64.0 * f64::EPSILON * c.row.l1.max(c.row.nf);
                        r.value = c.row.o + if mode == 2 { 2.0 * noise } else { 0.0 };
                        r.abserr = if mode == 2 { 0.0 } else { -noise };
                    }
                    Ok(r)
                });
            });
            match mode {
                0 => assert!(message.is_empty(), "{message}"),
                1 => assert!(message.contains("Converged with abserr"), "{message}"),
                2 => assert!(message.contains("P: true error"), "{message}"),
                _ => assert!(
                    !message.contains("P: true error") && message.contains("not finite"),
                    "{message}"
                ),
            }
        }
    }

    #[test]
    fn x_allowances_keep_the_oracle_discrepancy() {
        // Given a value inside the X allowance but outside a reduced allowance, no X diagnostic is emitted.
        if !fixtures_available() {
            return;
        }
        let row = read_cases::<f64>()
            .into_iter()
            .find(|r| r.routine == "qags" && r.id == "power.k2")
            .unwrap();
        let message = diagnostic(|| {
            replay_routine::<f64, _>("qags", |c, p, o| {
                let mut w = ricemath_quad::Workspace::<_, 50>::new();
                let mut r = ricemath_quad::qags::qags(|x| p.f(x), c.a, c.b, o, &mut w)?;
                if c.row.id == row.id && (c.a, c.b) == (c.row.a, c.row.b) {
                    r.value = x_edge(c.row.o, row.x.unwrap(), row.tol).unwrap();
                }
                Ok(r)
            });
        });
        assert!(!message.contains("X:"), "{message}");
        let row = read_samples::<f64>()
            .into_iter()
            .find(|r| r.rule == "simpson" && x_edge(r.o, r.x_scipy, r.tol).is_some())
            .unwrap();
        let message = diagnostic(|| {
            replay_samples::<f64, _>("simpson", |s| {
                if s.id == row.id && s.y.len() == row.y.len() && s.dx == row.dx {
                    Ok(x_edge(row.o, row.x_scipy, row.tol).unwrap())
                } else {
                    sampled(s)
                }
            });
        });
        assert!(!message.contains("X:"), "{message}");
        let row = read_sequences::<f64>()
            .into_iter()
            .find(|r| x_edge(r.o, r.x, r.tol).is_some())
            .unwrap();
        let message = diagnostic(|| {
            replay_sequences::<f64, _>(|terms| {
                if terms == row.terms {
                    (x_edge(row.o, row.x, row.tol).unwrap(), 0.0)
                } else {
                    sequence(terms)
                }
            });
        });
        assert!(!message.contains("X:"), "{message}");
        let row = read_cases::<f64>()
            .into_iter()
            .find(|r| r.routine == "qagi" && r.id == "loglorentz")
            .unwrap();
        replay_routine::<f64, _>("qagi", |c, p, o| {
            let mut w = ricemath_quad::Workspace::<_, 50>::new();
            let mut r = ricemath_quad::qagi::qagi(|x| p.f(x), c.a, c.b, o, &mut w)?;
            if c.row.id == row.id {
                r.value = c.row.o + row.tol;
            }
            Ok(r)
        });
    }

    // Remaining replay mutations: immutable fixture edges and normalized reports.
    use ricemath_quad::{Pair as ReplayPair, Workspace as ReplayWorkspace};
    type TestResult = Result<(), &'static str>;

    #[test]
    fn kronrod_report_preserves_normalized_error() {
        if !fixtures_available() {
            return;
        }
        // Given core rule results, when replayed, then the report retains their exact maximum ratio.
        let rows = read_rules::<f64>();
        let mut expected = 0.0_f64;
        let report = replay_kronrod::<f64, _>("gk15", |c, p| {
            let result = ricemath_quad::gauss_kronrod(|x| p.f(x), c.a, c.b, ReplayPair::Gk15)?;
            if c.a.to_bits() == c.row.a.to_bits() && c.b.to_bits() == c.row.b.to_bits() {
                if let Some(row) = rows.iter().find(|r| r.rule == "gk15" && r.id == c.row.id) {
                    expected = expected.max((result.result - row.o_rule).abs() / row.tol);
                }
            }
            Ok(result)
        });
        assert!(expected > 0.0 && expected < 1.0);
        assert_eq!(report.max_o_ratio.to_bits(), expected.to_bits());
    }

    #[test]
    fn routine_accepts_reference_error_at_tolerance() -> TestResult {
        if !fixtures_available() {
            return Ok(());
        }
        // Given a reachable reference boundary, when replayed, then equality adds no X diagnostic.
        let cases = read_cases::<f64>();
        let problems = read_problems::<f64>();
        let (row, problem, edge) = cases
            .iter()
            .filter(|r| r.routine == "qagi" && r.converged)
            .find_map(|r| {
                let p = problems.iter().find(|p| p.id == r.id)?;
                let v = p.o - r.tol;
                let x = r.x?;
                let bound = r.tol + (x - p.o).abs();
                ((v - p.o).abs().to_bits() == r.tol.to_bits()
                    && (v - x).abs().to_bits() == bound.to_bits())
                .then_some((r, p, v))
            })
            .ok_or("no reachable qagi tolerance boundary")?;
        let report = replay_routine::<f64, _>("qagi", |c, p, options| {
            let mut workspace = ReplayWorkspace::<_, 50>::new();
            let mut result =
                ricemath_quad::qagi::qagi(|x| p.f(x), c.a, c.b, options, &mut workspace)?;
            if c.row.id == problem.id {
                result.value = edge;
            }
            Ok(result)
        });
        assert!(row.tol > 0.0);
        assert_eq!(report.max_o_ratio.to_bits(), 1.0_f64.to_bits());
        Ok(())
    }

    #[test]
    fn routine_honesty_respects_noise_scale() {
        if !fixtures_available() {
            return;
        }
        // Given true error above a subunit noise scale, replay must reject a zero estimate.
        let message = diagnostic(|| {
            replay_routine::<f64, _>("qags", |c, p, options| {
                let mut workspace = ReplayWorkspace::<_, 50>::new();
                let mut result =
                    ricemath_quad::qags::qags(|x| p.f(x), c.a, c.b, options, &mut workspace)?;
                if c.row.id == "power.k1"
                    && c.a.to_bits() == c.row.a.to_bits()
                    && c.b.to_bits() == c.row.b.to_bits()
                {
                    let scale = c.row.l1.max(c.row.nf);
                    assert!(scale > 0.0 && 2.0 * scale * scale < 1.0);
                    let noise = 64.0 * f64::EPSILON * scale;
                    result.value = c.row.o + 2.0 * noise;
                    result.abserr = 0.0;
                }
                Ok(result)
            });
        });
        assert!(message.contains("P: true error"), "{message}");
    }

    // A monotone rounded subtraction can equal a bound only near center +/- bound.
    // Checking the rounded candidate and both neighbors brackets that subtraction.
    fn neighbors(value: f64) -> [f64; 3] {
        let bits = value.to_bits();
        [
            f64::from_bits(bits.saturating_sub(1)),
            value,
            f64::from_bits(bits.saturating_add(1)),
        ]
    }

    fn no_scalar_equality<T: Float>(center: f64, bound: f64) {
        for sign in [-1.0, 1.0] {
            for candidate in neighbors(center + sign * bound) {
                let value = T::from_f64(candidate).to_f64();
                assert_ne!(
                    (value - center).abs().to_bits(),
                    bound.to_bits(),
                    "reachable scalar edge: center={center:e}, bound={bound:e}"
                );
            }
        }
    }

    fn no_sum_equality<T: Float>(center: f64, bound: f64) {
        for sign in [-1.0, 1.0] {
            for value in neighbors(center + sign * bound) {
                if (value - center).abs().to_bits() == bound.to_bits() {
                    // If a sum of two T values is exact here, rounding the sum to T
                    // leaves a residual representable in T (the two-term split).
                    let high = T::from_f64(value).to_f64();
                    let low = T::from_f64(value - high).to_f64();
                    assert_ne!((high + low).to_bits(), value.to_bits());
                }
            }
        }
    }

    fn immutable_boundaries<T: Float>() -> TestResult {
        let problems = read_problems::<T>();
        for row in read_rules::<T>()
            .iter()
            .filter(|r| r.rule.starts_with("gk"))
        {
            no_scalar_equality::<T>(row.o_rule, row.tol);
            no_scalar_equality::<T>(row.resabs, row.tol);
        }
        for row in read_cases::<T>().iter().filter(|r| r.converged) {
            let p = problems
                .iter()
                .find(|p| p.id == row.id)
                .ok_or("case problem")?;
            if p.class == "smooth" && p.a.is_finite() && p.b.is_finite() {
                no_sum_equality::<T>(p.o, 2.0 * row.tol);
            }
        }
        for row in read_samples::<T>() {
            no_scalar_equality::<T>(row.o, row.tol);
            no_scalar_equality::<T>(row.x_scipy, row.tol + (row.x_scipy - row.o).abs());
            if row.exact_poly {
                let p = problems
                    .iter()
                    .find(|p| p.id == row.id)
                    .ok_or("sample problem")?;
                no_scalar_equality::<T>(p.o, row.tol);
            }
        }
        for row in read_sequences::<T>() {
            no_scalar_equality::<T>(row.o, row.tol);
            no_scalar_equality::<T>(row.x, row.tol + (row.x - row.o).abs());
        }
        Ok(())
    }

    #[test]
    fn immutable_f64_boundaries_cannot_equal_their_tolerances() -> TestResult {
        if !fixtures_available() {
            return Ok(());
        }
        // Given unchanged f64 fixtures, when candidate edges are checked, then equality is unreachable.
        immutable_boundaries::<f64>()
    }

    #[test]
    fn immutable_f32_boundaries_cannot_equal_their_tolerances() -> TestResult {
        if !fixtures_available() {
            return Ok(());
        }
        // Given unchanged f32 fixtures, when widened edges are checked, then equality is unreachable.
        immutable_boundaries::<f32>()
    }
}
