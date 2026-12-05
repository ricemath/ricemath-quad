//! Reachability proofs for the eight immutable replay tolerance boundaries.
//! Values come from generated fixtures; no reference value is duplicated here.
use ricemath_quad::Float;
use std::collections::BTreeMap;

type Row = BTreeMap<&'static str, &'static str>;
type TestResult = Result<(), &'static str>;

fn rows(text: &'static str) -> Result<Vec<Row>, &'static str> {
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    let columns: Vec<_> = lines.next().ok_or("missing header")?.split('\t').collect();
    lines
        .map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            if fields.len() != columns.len() {
                return Err("wrong field count");
            }
            Ok(columns.iter().copied().zip(fields).collect())
        })
        .collect()
}

fn field(row: &Row, name: &str) -> Result<&'static str, &'static str> {
    row.get(name).copied().ok_or("missing column")
}

fn number(row: &Row, name: &str) -> Result<f64, &'static str> {
    field(row, name)?.parse().map_err(|_| "invalid number")
}

fn neighbors(value: f64) -> [f64; 3] {
    let bits = value.to_bits();
    [
        f64::from_bits(bits.saturating_sub(1)),
        value,
        f64::from_bits(bits.saturating_add(1)),
    ]
}

fn scalar_boundary<T: Float>(center: f64, bound: f64) {
    assert!(center.is_finite() && bound.is_finite() && bound > 0.0);
    for sign in [-1.0, 1.0] {
        // Rounded subtraction is monotone on either side of center. The two
        // neighboring f64 candidates bracket the rounded center +/- bound.
        // Widening f32 results is exact, so checking all f64 candidates also
        // covers the subset of results representable in f32.
        for value in neighbors(center + sign * bound) {
            let rounded = T::from_f64(value).to_f64();
            assert_ne!(
                (rounded - center).abs().to_bits(),
                bound.to_bits(),
                "reachable edge: center={center:e}, bound={bound:e}"
            );
        }
    }
}

fn sum_boundary<T: Float>(center: f64, bound: f64) {
    for sign in [-1.0, 1.0] {
        for value in neighbors(center + sign * bound) {
            if (value - center).abs().to_bits() == bound.to_bits() {
                // An exact sum of two T values admits this two-term split.
                // For f32, adding the widened operands is exact in f64.
                let high = T::from_f64(value).to_f64();
                let low = T::from_f64(value - high).to_f64();
                assert_ne!((high + low).to_bits(), value.to_bits());
            }
        }
    }
}

fn boundaries<T: Float>(
    rules: &'static str,
    cases: &'static str,
    problems: &'static str,
    samples: &'static str,
    sequences: &'static str,
) -> TestResult {
    let problems = rows(problems)?;
    let problem = |id| {
        problems
            .iter()
            .find(|row| field(row, "id") == Ok(id))
            .ok_or("missing problem")
    };
    let mut checked = [0_u32; 4];
    for row in rows(rules)? {
        if field(&row, "rule")?.starts_with("gk") {
            scalar_boundary::<T>(number(&row, "o_rule")?, number(&row, "tol")?);
            scalar_boundary::<T>(number(&row, "resabs")?, number(&row, "tol")?);
            if let Some(count) = checked.get_mut(0) {
                *count += 1;
            }
        }
    }
    for row in rows(cases)? {
        if field(&row, "expect")? == "converged" {
            let p = problem(field(&row, "id")?)?;
            if field(p, "class")? == "smooth"
                && number(p, "a")?.is_finite()
                && number(p, "b")?.is_finite()
            {
                sum_boundary::<T>(number(p, "o")?, 2.0 * number(&row, "tol")?);
                if let Some(count) = checked.get_mut(1) {
                    *count += 1;
                }
            }
        }
    }
    for row in rows(samples)? {
        let o = number(&row, "o")?;
        let x = number(&row, "x")?;
        let tol = number(&row, "tol")?;
        scalar_boundary::<T>(o, tol);
        scalar_boundary::<T>(x, tol + (x - o).abs());
        if field(&row, "exact_poly")? == "1" {
            scalar_boundary::<T>(number(problem(field(&row, "id")?)?, "o")?, tol);
        }
        if let Some(count) = checked.get_mut(2) {
            *count += 1;
        }
    }
    for row in rows(sequences)? {
        let o = number(&row, "o")?;
        let x = number(&row, "x")?;
        let tol = number(&row, "tol")?;
        scalar_boundary::<T>(o, tol);
        scalar_boundary::<T>(x, tol + (x - o).abs());
        if let Some(count) = checked.get_mut(3) {
            *count += 1;
        }
    }
    assert!(checked.into_iter().all(|count| count > 0));
    Ok(())
}

#[test]
fn f64_fixture_boundaries_exclude_all_eight_equalities() -> TestResult {
    // Given immutable f64 fixtures, when boundary candidates are tested, then none equals its bound.
    boundaries::<f64>(
        include_str!("../../tests/fixtures/rules.tsv"),
        include_str!("../../tests/fixtures/cases.tsv"),
        include_str!("../../tests/fixtures/problems.tsv"),
        include_str!("../../tests/fixtures/samples.tsv"),
        include_str!("../../tests/fixtures/sequences.tsv"),
    )
}

#[test]
fn f32_fixture_boundaries_exclude_all_eight_equalities() -> TestResult {
    // Given immutable f32 fixtures, when widened boundary candidates are tested, then none equals its bound.
    boundaries::<f32>(
        include_str!("../../tests/fixtures/rules_f32.tsv"),
        include_str!("../../tests/fixtures/cases_f32.tsv"),
        include_str!("../../tests/fixtures/problems_f32.tsv"),
        include_str!("../../tests/fixtures/samples_f32.tsv"),
        include_str!("../../tests/fixtures/sequences_f32.tsv"),
    )
}
