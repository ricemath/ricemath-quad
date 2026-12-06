//! Regression checks for the generated Rust table presentation.

#[test]
fn generated_table_literals_have_readable_digit_groups() {
    // Given generated tables, when inspecting float literals, then long digit runs are grouped.
    let source = include_str!("../src/generated/tables.rs");
    let mut count = 0;
    for line in source.lines() {
        let literal = line.trim().trim_end_matches(',');
        if !literal.contains('.') || !literal.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        count += 1;
        assert!(
            literal
                .split(|c: char| !c.is_ascii_digit())
                .all(|run| run.len() <= 3)
        );
        assert!(literal.replace('_', "").parse::<f64>().is_ok());
    }
    assert_eq!(count, 933);
}

#[test]
fn generated_table_docs_escape_code_identifiers() {
    // Given generated rustdoc, when naming code, then paths, types and routines use backticks.
    let source = include_str!("../src/generated/tables.rs");
    for line in source.lines().filter(|line| line.starts_with("//!")) {
        for (index, span) in line.split('`').enumerate() {
            if index % 2 == 0 {
                assert!(!span.contains("tools/oracle/"));
                assert!(!span.contains("f32"));
                assert!(!span.contains("f64"));
                assert!(!span.contains("dqk"));
            }
        }
    }
}
