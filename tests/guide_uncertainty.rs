//! Checks the guide `docs/guide/numbers-with-an-uncertainty.md`: its example output is the real output.

use ricemath_quad::sampled::{trapezoid_x, trapezoid_x_u};

/// Reads a repository file at run time. `None` when the folder is absent (unpacked crate).
fn read(dir: &str, file: &str) -> Option<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(dir).is_dir() {
        eprintln!("folder {dir} is not here (unpacked crate); test skipped");
        return None;
    }
    let path = root.join(dir).join(file);
    Some(std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
}

fn guide() -> Option<String> {
    read("docs/guide", "numbers-with-an-uncertainty.md")
}

#[test]
fn guide_example_output_is_on_the_page() {
    // Given the guide, when its example runs, then each output line is on the page.
    let x = [0.0_f64, 1.0, 3.0];
    let y = [1.0_f64, 2.0, 4.0];
    let plain = trapezoid_x(&x, &y).unwrap();
    let (area, u) = trapezoid_x_u(&x, &y, &[0.1; 3]).unwrap();
    let (area0, u0) = trapezoid_x_u(&x, &y, &[0.0; 3]).unwrap();
    let text =
        format!("plain: {plain}\nwith uncertainty: {area} +- {u}\nexact inputs: {area0} +- {u0}\n");
    let Some(guide) = guide() else { return };
    assert!(guide.contains(&text));
    assert!(guide.contains(&format!("area: {area:.6} +- {u:.6}")));
}

#[test]
fn guide_explains_std_dev_after_the_plain_call() {
    // Given the guide, when read, then the plain call comes first and std_dev is explained.
    let Some(guide) = guide() else { return };
    let plain = guide.find("## A plain call").unwrap();
    let second = guide
        .find("## Without uncertainty nothing changes")
        .unwrap();
    let term = guide.find("## What std_dev means").unwrap();
    assert!(plain < second && second < term);
    assert!(guide.contains("A `std_dev` of 0 means that the value is an exact number."));
}

#[test]
fn guide_is_linked() {
    // Given the pages, when scanned, then each links the guide.
    for (dir, file) in [
        ("docs/guide", "index.md"),
        ("docs/pages", "functions.md"),
        (".", "README.md"),
    ] {
        if let Some(text) = read(dir, file) {
            assert!(
                text.contains("numbers-with-an-uncertainty.md"),
                "{dir}/{file}"
            );
        }
    }
}
