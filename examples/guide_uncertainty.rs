//! Example for docs/guide/numbers-with-an-uncertainty.md: plain and uncertain area side by side.

use ricemath_quad::sampled::{trapezoid_x, trapezoid_x_u};

fn main() {
    let x = [0.0_f64, 1.0, 3.0];
    let y = [1.0_f64, 2.0, 4.0];
    let plain = trapezoid_x(&x, &y).unwrap();
    println!("plain: {plain}");
    let (area, u) = trapezoid_x_u(&x, &y, &[0.1; 3]).unwrap();
    println!("with uncertainty: {area} +- {u}");
    let (area0, u0) = trapezoid_x_u(&x, &y, &[0.0; 3]).unwrap();
    println!("exact inputs: {area0} +- {u0}");
}
