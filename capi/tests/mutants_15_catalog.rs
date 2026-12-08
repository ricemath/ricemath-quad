//! Kills the empty `Display` of the catalog problem class.
//!
//! Given the generated problem fixture, when each catalog problem class is
//! written with `{}`, then the text is the `class` column of its fixture row.
//! Replacing `Class::fmt` with `Ok(Default::default())` writes nothing and
//! fails this.
#[path = "../../tests/common/mod.rs"]
mod common;

use common::catalog::PROBLEMS;

/// The `(id, class)` columns of each data row of the fixture.
fn fixture_classes() -> Vec<(&'static str, &'static str)> {
    let mut lines = include_str!("../../tests/fixtures/problems.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'));
    let header: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    let id_col = header.iter().position(|c| *c == "id");
    let class_col = header.iter().position(|c| *c == "class");
    assert!(
        id_col.is_some() && class_col.is_some(),
        "fixture header {header:?} has no id or class column"
    );
    let (id_col, class_col) = (id_col.unwrap_or(0), class_col.unwrap_or(0));
    lines
        .map(|line| {
            let cols: Vec<&str> = line.split('\t').collect();
            (
                cols.get(id_col).copied().unwrap_or(""),
                cols.get(class_col).copied().unwrap_or(""),
            )
        })
        .collect()
}

#[test]
fn class_display_writes_the_fixture_class_name() {
    // Given the fixture rows, when each catalog problem class is formatted,
    // then the text is the non-empty class column of the row with that id.
    let rows = fixture_classes();
    assert_eq!(rows.len(), PROBLEMS.len(), "fixture and catalog row counts");
    for (problem, (id, class)) in PROBLEMS.iter().zip(rows) {
        assert_eq!(problem.id, id, "row order");
        assert!(!class.is_empty(), "{id}: empty fixture class");
        let shown = format!("{}", problem.class);
        assert_eq!(shown, class, "{id}: Display of {:?}", problem.class);
        // A padded write goes through the same `fmt`, so the width applies to the name.
        let padded = format!("[{:>15}]", problem.class);
        assert_eq!(padded, format!("[{class:>15}]"), "{id}: padded Display");
    }
}
