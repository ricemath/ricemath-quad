# Numbers with an uncertainty

This guide shows how to get an area and its uncertainty from measured data with `ricemath-quad`.

## A plain call

A plain call gives one number. This call finds the trapezoid area under three measured points at uneven positions.

```rust
use ricemath_quad::sampled::trapezoid_x;

let x = [0.0_f64, 1.0, 3.0];
let y = [1.0_f64, 2.0, 4.0];
let plain = trapezoid_x(&x, &y).unwrap();
println!("plain: {plain}");
```

```text
plain: 7.5
```

## Without uncertainty nothing changes

A call with no uncertainty is the plain call above. Its result does not change when this guide is read or when the uncertain calls exist. Giving an uncertainty of 0 to each value gives the same area and an uncertainty of 0.

## Which form this library has

The functions of the `sampled` module take an array of standard deviations beside the data: `u_y` has one entry for each value of `y`. They return the pair `(area, uncertainty)`. The library has no call that takes one standard deviation for all inputs.

- `trapezoid_x_u(x, y, u_y)` and `simpson_x_u(x, y, u_y, work)`: independent errors of the values.
- `trapezoid_xy_u`: independent errors of the positions and of the values.
- `integral_u_with_common`: independent errors and one shared error.
- `integral_u_cov`: a covariance matrix, for values whose errors depend on each other.

Use an uncertain call when you must report the error of the area, for example for a measured curve.

## What std_dev means

`std_dev` (the standard deviation, written `u_y` in Rust) is the size of the random error of one measured value, in the unit of that value. About two thirds of repeated measurements fall within one standard deviation of the true value. The uncertainty of the area is in the unit of the area, that is the unit of `y` times the unit of `x`.

A `std_dev` of 0 means that the value is an exact number.

## An example from daily work

A flow meter gives 1.0, 2.0 and 4.0 litres per minute at the minutes 0, 1 and 3. Each reading has a standard deviation of 0.1. The total volume is the area under the curve.

```rust
use ricemath_quad::sampled::{trapezoid_x, trapezoid_x_u};

let x = [0.0_f64, 1.0, 3.0];
let y = [1.0_f64, 2.0, 4.0];
let plain = trapezoid_x(&x, &y).unwrap();
println!("plain: {plain}");
let (area, u) = trapezoid_x_u(&x, &y, &[0.1; 3]).unwrap();
println!("with uncertainty: {area} +- {u}");
let (area0, u0) = trapezoid_x_u(&x, &y, &[0.0; 3]).unwrap();
println!("exact inputs: {area0} +- {u0}");
```

```text
plain: 7.5
with uncertainty: 7.5 +- 0.18708286933869708
exact inputs: 7.5 +- 0
```

The same call in Python, which has this call in its page `python/README.md`:

```python
import pyrmathquad as quad

value, uncertainty = quad.trapezoid_x_u([0.0, 1.0, 3.0], [1.0, 2.0, 4.0], [0.1, 0.1, 0.1])
print(f"area: {value:.6f} +- {uncertainty:.6f}")
```

```text
area: 7.500000 +- 0.187083
```

The language folders `r/`, `java/`, `php/`, `go/`, `wasm/`, `matlab/`, `fortran/`, `perl/`, `swift/`, `excel-xll/` and `cobol/` have their own pages; see each page for its call.

## Warnings and unavailable results

The uncertain functions give no warning status. A bad input gives `Error::InvalidInput`: slices of different lengths, a value that is not finite, a negative or not finite standard deviation, or positions that do not rise. There is then no area and no uncertainty. The area and the uncertainty are always given together.

## Inputs that depend on each other

The call with `u_y` assumes that the errors are independent. When the errors depend on each other, use `integral_u_cov` with the covariance matrix, or `integral_u_with_common` for one shared error such as a calibration error. Independent errors with a shared error that you leave out give an uncertainty that is too small.

## The method is first order

The uncertainty follows the first-order rule of propagation: `u^2 = sum (dI/dy_i)^2 u_i^2`. The area is linear in the values, so for the values this rule is exact and the weights `w_i` are the derivatives. For uncertain positions (`trapezoid_xy_u`) the area is not linear in `x`, so the result is a first-order estimate, good when the position errors are small against the spacing. The trapezoid or Simpson rule has its own error for a curve that is not smooth enough; the uncertainty does not include it.

## Settings

The calls have no tolerance setting. The weights and the formula are exact. The standard deviations are measured values that you supply; the library does not check them against the data.
