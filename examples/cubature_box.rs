//! Integral of `exp(x + y + z)` over the unit cube with `cubature` (plain call).

use ricemath_quad::Options;
use ricemath_quad::cubature::{CubBox, cubature};

fn main() {
    let mut boxes = [CubBox::<f64>::new(); 500];
    let r = cubature(
        |x: &[f64]| (x[0] + x[1] + x[2]).exp(),
        &[0.0; 3],
        &[1.0; 3],
        &Options::default(),
        &mut boxes,
    )
    .expect("valid input");
    println!("{} +- {} after {} calls", r.value, r.abserr, r.evaluations);
}
