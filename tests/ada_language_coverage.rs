//! The Ada coverage exceptions must close the six native API naming gaps.

use core::error::Error;
use std::fs;
use std::path::Path;

#[test]
fn ada_native_api_coverage_has_reasons_and_no_gaps() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("ada").is_dir() {
        assert!(!root.join(".git").exists(), "Ada sources are missing");
        return Ok(());
    }
    let coverage = fs::read_to_string(root.join("docs/language-coverage.md"))?;
    let gaps = fs::read_to_string(root.join("tools/language_gaps/ada.txt"))?;
    let expected = [
        ("code_name", "Types.Error"),
        ("epsilon_limit", "Generic_Qags"),
        (
            "gauss_legendre_order",
            "Ricemath_Quad.Gauss_Legendre_Orders",
        ),
        (
            "gauss_legendre_order_count",
            "Ricemath_Quad.Gauss_Legendre_Orders'Length",
        ),
        ("options_default", "Types.Default_Options"),
        ("pair_points", "Generic_Kronrod.Kronrod_Points"),
    ];
    for (function, native_api) in expected {
        let rows: Vec<_> = coverage
            .lines()
            .map(|line| line.split('|').map(str::trim).collect::<Vec<_>>())
            .filter(|cells| cells.len() == 5 && cells[1] == "ada" && cells[2] == function)
            .collect();
        assert_eq!(rows.len(), 1, "expected one Ada reason for {function}");
        assert!(
            rows.first()
                .and_then(|cells| cells.get(3))
                .is_some_and(|reason| reason.contains(native_api)),
            "Ada reason for {function} must identify {native_api}"
        );
        assert!(
            !gaps.lines().any(|line| line == function),
            "Ada gap still contains {function}"
        );
    }
    Ok(())
}
