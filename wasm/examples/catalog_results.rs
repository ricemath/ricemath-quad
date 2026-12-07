//! Embedded fixture calls evaluated directly by the Rust core for the Node replay.
#[path = "../../tests/common/mod.rs"]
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
use common::catalog::{PROBLEMS, problem};
use ricemath_quad::{self as quad, Error, Float, Options, Pair, Status, Workspace};
use std::collections::BTreeMap;
use std::io::{self, Write};

/// Result of a step that fails on a malformed fixture row.
type Fallible<T> = Result<T, Box<dyn core::error::Error>>;

trait Bits: Float {
    fn bits(self) -> String;
}
impl Bits for f64 {
    fn bits(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}
impl Bits for f32 {
    fn bits(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}
fn rows(text: &str) -> Fallible<Vec<BTreeMap<&str, &str>>> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines
        .next()
        .ok_or("missing column header")?
        .split('\t')
        .collect();
    Ok(lines
        .map(|line| columns.iter().copied().zip(line.split('\t')).collect())
        .collect())
}
fn number<T: Float>(text: &str) -> Fallible<T> {
    Ok(T::from_f64(text.parse()?))
}
fn list<T: Float>(text: &str) -> Fallible<Vec<T>> {
    if text == "-" {
        Ok(Vec::new())
    } else {
        text.split(',').map(number).collect()
    }
}
fn joined<T: Bits>(values: &[T]) -> String {
    if values.is_empty() {
        "-".into()
    } else {
        values
            .iter()
            .map(|&v| v.bits())
            .collect::<Vec<_>>()
            .join(",")
    }
}
fn code<T: Float, R>(result: &Result<R, Error<T>>) -> Fallible<u8> {
    match result {
        Ok(_) => Ok(0),
        Err(Error::NonFiniteValue { .. }) => Ok(2),
        Err(Error::InvalidInput { .. }) => Ok(3),
        _ => Err("unmapped error".into()),
    }
}
fn cases<T: Bits>(out: &mut impl Write, kind: &str, text: &str, replay: bool) -> Fallible<usize> {
    let rows = rows(text)?;
    for row in &rows {
        let p = problem(row["id"]);
        let index = PROBLEMS
            .iter()
            .position(|v| v.id == p.id)
            .ok_or("unknown problem")?;
        let (a, b) = (T::from_f64(p.a), T::from_f64(p.b));
        let f = |x: T| T::from_f64(p.f(x.to_f64()));
        let mut options = Options::default();
        options.epsabs = number::<T>(row["epsabs"])?;
        options.epsrel = number::<T>(row["epsrel"])?;
        options.max_evaluations = row["max_evals"].parse()?;
        let mut w = Workspace::<T, 50>::new();
        let routine = row["routine"];
        let result = match routine {
            "qag" => quad::qag(f, a, b, Pair::Gk21, &options, &mut w),
            "qags" => quad::qags(f, a, b, &options, &mut w),
            "qagi" => quad::qagi(f, a, b, &options, &mut w),
            "tanh_sinh" => quad::tanh_sinh(f, a, b, &options),
            "exp_sinh" => quad::exp_sinh(f, a, b, &options),
            "sinh_sinh" => quad::sinh_sinh(f, &options),
            "romberg" => quad::romberg(f, a, b, &options),
            "adaptive_simpson" => quad::adaptive_simpson(f, a, b, &options),
            _ => return Err("unknown routine".into()),
        };
        let fields = if result.is_ok() {
            integral_fields(&result).replace(',', "\t")
        } else {
            "-\t-\t-\t-\t-".into()
        };
        if replay {
            let opts = format!(
                "{},{},{}",
                options.epsabs.bits(),
                options.epsrel.bits(),
                options.max_evaluations
            );
            let mut args = vec![index.to_string()];
            if routine != "sinh_sinh" {
                args.extend([a.bits(), b.bits()]);
            }
            if routine == "qag" {
                args.push("2".into());
            }
            args.push(opts);
            if matches!(routine, "qag" | "qags" | "qagi") {
                args.push("50".into());
            }
            emit(
                out,
                kind,
                routine,
                &args,
                &result,
                fields.replace('\t', ","),
            )?;
            if routine == "qags" {
                let points = [a + (b - a) * T::HALF];
                let result = quad::qags::qagp(f, a, b, &points, &options, &mut w);
                args.insert(3, joined(&points));
                emit(out, kind, "qagp", &args, &result, integral_fields(&result))?;
            }
            continue;
        }
        writeln!(
            out,
            "C\t{kind}\t{index}\t{routine}\t{}\t{}\t{}\t{}\t{fields}",
            options.epsabs.bits(),
            options.epsrel.bits(),
            options.max_evaluations,
            code(&result)?
        )?;
    }
    Ok(rows.len()
        + if replay {
            rows.iter().filter(|r| r["routine"] == "qags").count()
        } else {
            0
        })
}
fn samples<T: Bits>(out: &mut impl Write, kind: &str, text: &str, replay: bool) -> Fallible<usize> {
    let rows = rows(text)?;
    for row in &rows {
        let x = list::<T>(row["xs"])?;
        let y = list::<T>(row["ys"])?;
        let dx = if row["dx"] == "-" {
            T::ZERO
        } else {
            number::<T>(row["dx"])?
        };
        let rule = row["rule"];
        let result = match rule {
            "trapezoid" => quad::trapezoid(&y, dx),
            "trapezoid_x" => quad::trapezoid_x(&x, &y),
            "simpson" => quad::simpson(&y, dx),
            _ => return Err("unknown sample rule".into()),
        };
        let spacing = if row["dx"] == "-" {
            "-".into()
        } else {
            dx.bits()
        };
        let value = result.as_ref().map_or_else(|_| "-".into(), |v| v.bits());
        if replay {
            let args = if rule == "trapezoid_x" {
                vec![joined(&x), joined(&y)]
            } else {
                vec![joined(&y), spacing]
            };
            emit(out, kind, rule, &args, &result, value)?;
            continue;
        }
        writeln!(
            out,
            "S\t{kind}\t{rule}\t{spacing}\t{}\t{}\t{}\t{value}",
            joined(&x),
            joined(&y),
            code(&result)?
        )?;
    }
    Ok(rows.len())
}
fn sequences<T: Bits>(out: &mut impl Write, kind: &str, text: &str) -> Fallible<usize> {
    let rows = rows(text)?;
    for row in &rows {
        let terms = list::<T>(row["terms"])?;
        let mut table = quad::EpsilonTable::<T>::new();
        let value = terms
            .iter()
            .map(|&term| table.push(term))
            .last()
            .ok_or("empty sequence")?;
        writeln!(
            out,
            "Q\t{kind}\t{}\t0\t{}\t{}",
            joined(&terms),
            value.value.bits(),
            value.abserr.bits()
        )?;
    }
    Ok(rows.len())
}
// R: precision, public name, pipe-separated arguments, code, result fields,
// then field, reason, expected_value/found_value (f64 bits), expected/found/index.
fn emit<T: Bits, R>(
    out: &mut impl Write,
    kind: &str,
    name: &str,
    args: &[String],
    result: &Result<R, Error<T>>,
    values: String,
) -> Fallible<()> {
    let (code, field, reason, x, value) = match result {
        Ok(_) => (0, "", "", "-".into(), "-".into()),
        Err(Error::NonFiniteValue { x, value }) => {
            (258, "f", "", x.to_f64().bits(), value.to_f64().bits())
        }
        Err(Error::InvalidInput { reason }) => (3, "", *reason, "-".into(), "-".into()),
        _ => return Err("unmapped error".into()),
    };
    let values = if code == 0 { values } else { "-".into() };
    writeln!(
        out,
        "R\t{kind}\t{name}\t{}\t{code}\t{values}\t{field}\t{reason}\t{x}\t{value}\t-\t-\t-",
        args.join("|")
    )?;
    Ok(())
}
fn integral_fields<T: Bits>(result: &Result<quad::Integral<T>, Error<T>>) -> String {
    result.as_ref().map_or_else(
        |_| "-".into(),
        |v| {
            format!(
                "{},{},{},{},{}",
                v.value.bits(),
                v.abserr.bits(),
                v.evaluations,
                v.steps,
                if v.status == Status::EvaluationLimit {
                    6
                } else {
                    v.status.ier()
                }
            )
        },
    )
}
fn rules<T: Bits>(out: &mut impl Write, kind: &str, text: &str) -> Fallible<usize> {
    let rows = rows(text)?;
    for row in &rows {
        let p = problem(row["id"]);
        let index = PROBLEMS
            .iter()
            .position(|v| v.id == p.id)
            .ok_or("unknown problem")?;
        let (a, b) = (T::from_f64(p.a), T::from_f64(p.b));
        let f = |x: T| T::from_f64(p.f(x.to_f64()));
        let rule = row["rule"];
        let n: u32 = rule.get(2..).ok_or("short rule name")?.parse()?;
        let mut args = vec![index.to_string(), a.bits(), b.bits()];
        if rule.starts_with("gl") {
            args.push(n.to_string());
            let result = quad::gauss_legendre(f, a, b, n);
            let value = result.as_ref().map_or_else(|_| "-".into(), |v| v.bits());
            emit(out, kind, "gauss_legendre", &args, &result, value)?;
        } else {
            let pairs = [
                Pair::Gk15,
                Pair::Gk21,
                Pair::Gk31,
                Pair::Gk41,
                Pair::Gk51,
                Pair::Gk61,
            ];
            let i = [15, 21, 31, 41, 51, 61]
                .iter()
                .position(|&v| v == n)
                .ok_or("unknown Kronrod order")?;
            args.push((i + 1).to_string());
            let result = quad::gauss_kronrod(f, a, b, *pairs.get(i).ok_or("unknown Kronrod pair")?);
            let values = result.as_ref().map_or_else(
                |_| "-".into(),
                |v| {
                    format!(
                        "{},{},{},{},{}",
                        v.result.bits(),
                        v.abserr.bits(),
                        v.resabs.bits(),
                        v.resasc.bits(),
                        v.evaluations
                    )
                },
            );
            emit(out, kind, "gauss_kronrod", &args, &result, values)?;
        }
    }
    Ok(rows.len())
}
fn main() -> Fallible<()> {
    let replay = std::env::args().any(|a| a == "--perl-replay");
    let out = &mut io::stdout().lock();
    for (index, p) in PROBLEMS.iter().enumerate() {
        writeln!(
            out,
            "P\t{index}\t{}\t{}\t{}\t{}\t{}",
            p.id,
            p.family.name(),
            p.a.bits(),
            p.b.bits(),
            joined(p.params)
        )?;
    }
    let mut count = cases::<f64>(
        out,
        "f64",
        include_str!("../../tests/fixtures/cases.tsv"),
        replay,
    )?;
    count += cases::<f32>(
        out,
        "f32",
        include_str!("../../tests/fixtures/cases_f32.tsv"),
        replay,
    )?;
    count += samples::<f64>(
        out,
        "f64",
        include_str!("../../tests/fixtures/samples.tsv"),
        replay,
    )?;
    count += samples::<f32>(
        out,
        "f32",
        include_str!("../../tests/fixtures/samples_f32.tsv"),
        replay,
    )?;
    if replay {
        count += rules::<f64>(out, "f64", include_str!("../../tests/fixtures/rules.tsv"))?;
        count += rules::<f32>(
            out,
            "f32",
            include_str!("../../tests/fixtures/rules_f32.tsv"),
        )?;
    } else {
        count += sequences::<f64>(
            out,
            "f64",
            include_str!("../../tests/fixtures/sequences.tsv"),
        )?;
        count += sequences::<f32>(
            out,
            "f32",
            include_str!("../../tests/fixtures/sequences_f32.tsv"),
        )?;
    }
    writeln!(out, "END\t{count}")?;
    Ok(())
}
