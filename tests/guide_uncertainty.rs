//! Checks the guide `docs/guide/numbers-with-an-uncertainty.md`: its example output is the real output.

use ricemath_quad::sampled::{trapezoid_x, trapezoid_x_u};

const GUIDE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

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
    assert!(GUIDE.contains(&text));
    assert!(GUIDE.contains(&format!("area: {area:.6} +- {u:.6}")));
}

#[test]
fn guide_explains_std_dev_after_the_plain_call() {
    // Given the guide, when read, then the plain call comes first and std_dev is explained.
    let plain = GUIDE.find("## A plain call").unwrap();
    let second = GUIDE
        .find("## Without uncertainty nothing changes")
        .unwrap();
    let term = GUIDE.find("## What std_dev means").unwrap();
    assert!(plain < second && second < term);
    assert!(GUIDE.contains("A `std_dev` of 0 means that the value is an exact number."));
}

#[test]
fn guide_is_linked() {
    // Given the pages, when scanned, then each links the guide.
    assert!(include_str!("../README.md").contains("numbers-with-an-uncertainty.md"));
    assert!(include_str!("../docs/pages/functions.md").contains("numbers-with-an-uncertainty.md"));
    assert!(include_str!("../docs/guide/index.md").contains("numbers-with-an-uncertainty.md"));
}
