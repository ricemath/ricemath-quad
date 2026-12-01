#![expect(
    clippy::panic,
    clippy::print_stdout,
    clippy::unwrap_used,
    reason = "lint standard v1 baseline: refactory clears it"
)]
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
fn rows(text: &str) -> Vec<BTreeMap<&str, &str>> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    lines
        .map(|line| columns.iter().copied().zip(line.split('\t')).collect())
        .collect()
}
fn number<T: Float>(text: &str) -> T {
    T::from_f64(text.parse().unwrap())
}
fn list<T: Float>(text: &str) -> Vec<T> {
    if text == "-" {
        Vec::new()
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
fn code<T: Float, R>(result: &Result<R, Error<T>>) -> u8 {
    match result {
        Ok(_) => 0,
        Err(Error::NonFiniteValue { .. }) => 2,
        Err(Error::InvalidInput { .. }) => 3,
        _ => panic!("unmapped error"),
    }
}
fn cases<T: Bits>(kind: &str, text: &str) -> usize {
    let rows = rows(text);
    for row in &rows {
        let p = problem(row["id"]);
        let index = PROBLEMS.iter().position(|v| v.id == p.id).unwrap();
        let (a, b) = (T::from_f64(p.a), T::from_f64(p.b));
        let f = |x: T| T::from_f64(p.f(x.to_f64()));
        let mut options = Options::default();
        options.epsabs = number::<T>(row["epsabs"]);
        options.epsrel = number::<T>(row["epsrel"]);
        options.max_evaluations = row["max_evals"].parse().unwrap();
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
            _ => panic!("unknown routine"),
        };
        let fields = match &result {
            Ok(v) => {
                let status = if v.status == Status::EvaluationLimit {
                    6
                } else {
                    v.status.ier()
                };
                format!(
                    "{}\t{}\t{}\t{}\t{status}",
                    v.value.bits(),
                    v.abserr.bits(),
                    v.evaluations,
                    v.steps
                )
            }
            Err(_) => "-\t-\t-\t-\t-".into(),
        };
        println!(
            "C\t{kind}\t{index}\t{routine}\t{}\t{}\t{}\t{}\t{fields}",
            options.epsabs.bits(),
            options.epsrel.bits(),
            options.max_evaluations,
            code(&result)
        );
    }
    rows.len()
}
fn samples<T: Bits>(kind: &str, text: &str) -> usize {
    let rows = rows(text);
    for row in &rows {
        let x = list::<T>(row["xs"]);
        let y = list::<T>(row["ys"]);
        let dx = if row["dx"] == "-" {
            T::ZERO
        } else {
            number::<T>(row["dx"])
        };
        let rule = row["rule"];
        let result = match rule {
            "trapezoid" => quad::trapezoid(&y, dx),
            "trapezoid_x" => quad::trapezoid_x(&x, &y),
            "simpson" => quad::simpson(&y, dx),
            _ => panic!("unknown sample rule"),
        };
        let spacing = if row["dx"] == "-" {
            "-".into()
        } else {
            dx.bits()
        };
        let value = result.as_ref().map_or_else(|_| "-".into(), |v| v.bits());
        println!(
            "S\t{kind}\t{rule}\t{spacing}\t{}\t{}\t{}\t{value}",
            joined(&x),
            joined(&y),
            code(&result)
        );
    }
    rows.len()
}
fn sequences<T: Bits>(kind: &str, text: &str) -> usize {
    let rows = rows(text);
    for row in &rows {
        let terms = list::<T>(row["terms"]);
        let mut table = quad::EpsilonTable::<T>::new();
        let value = terms.iter().map(|&term| table.push(term)).last().unwrap();
        println!(
            "Q\t{kind}\t{}\t0\t{}\t{}",
            joined(&terms),
            value.value.bits(),
            value.abserr.bits()
        );
    }
    rows.len()
}
fn main() {
    for (index, p) in PROBLEMS.iter().enumerate() {
        println!(
            "P\t{index}\t{}\t{}\t{}\t{}\t{}",
            p.id,
            p.family.name(),
            p.a.bits(),
            p.b.bits(),
            joined(p.params)
        );
    }
    let count = cases::<f64>("f64", include_str!("../../tests/fixtures/cases.tsv"))
        + cases::<f32>("f32", include_str!("../../tests/fixtures/cases_f32.tsv"))
        + samples::<f64>("f64", include_str!("../../tests/fixtures/samples.tsv"))
        + samples::<f32>("f32", include_str!("../../tests/fixtures/samples_f32.tsv"))
        + sequences::<f64>("f64", include_str!("../../tests/fixtures/sequences.tsv"))
        + sequences::<f32>(
            "f32",
            include_str!("../../tests/fixtures/sequences_f32.tsv"),
        );
    println!("END\t{count}");
}
