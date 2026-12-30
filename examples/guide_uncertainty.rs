//! Example for docs/guide/numbers-with-an-uncertainty.md: plain and uncertain area side by side.

use ricemath_quad::sampled::{trapezoid_x, trapezoid_x_u};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let x = [0.0_f64, 1.0, 3.0];
    let y = [1.0_f64, 2.0, 4.0];
    let mut out = std::io::stdout().lock();
    let plain = trapezoid_x(&x, &y)?;
    writeln!(out, "plain: {plain}")?;
    let (area, u) = trapezoid_x_u(&x, &y, &[0.1; 3])?;
    writeln!(out, "with uncertainty: {area} +- {u}")?;
    let (area0, u0) = trapezoid_x_u(&x, &y, &[0.0; 3])?;
    writeln!(out, "exact inputs: {area0} +- {u0}")?;
    Ok(())
}
