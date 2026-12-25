# Sampled data: weights, running integrals and exact uncertainty (Rust)

Row: QUAD-SAMPLED-DATA-WITH-UNCERTAINTY-RS. Module `ricemath_quad::sampled` (`src/sampled.rs`), 13 new
functions, `no_std`, no allocation (the caller gives every output and work slice), generic over `f32`
and `f64`. The present functions `trapezoid`, `trapezoid_x` and `simpson` are unchanged.
Later tasks for other languages read the signatures below.

## Notes of the row

- **Draft names.** The draft `docs/sverif/proposed/cumulative_trapezoid.yaml` has the same job and the
  same arguments as `cumulative_trapezoid(y, dx, out)` of the task text. One function was built; the
  draft was moved to `spec/cumulative_trapezoid.yaml` and its name and argument order were kept. The
  expansion note also names `cumulative_simpson`; it is built as `cumulative_simpson_x(x, y, out)` (uneven
  points). The drafts `romb_samples`, `qag_to_digits`, `qawo` and `qng` are other jobs and stay where they are.
- **Sources.** Every formula is derived for the task text (piecewise-linear and piecewise-parabolic
  integration and first-order propagation of a linear sum); each spec cites the task text with `read: via`.
  No source code of another library was read. The rule of the first strip of `cumulative_simpson_x` (the
  parabola through the first three points, integrated over the first strip) is the mirror of the
  last-interval formula of the text; it is derived, not read.
- **Reference values.** `tools/oracle/gen_sampled.py` (standard library, exact fractions, seed in the file)
  writes `tests/data/sampled_cases.tsv`: 80 cases (40 uneven grids of 2 to 200 points with neighbour step
  ratios up to 1e6 inside the range 1e-3 to 1e3, 20 polynomial cases, 10 peaks, 10 cut-limit cases;
  covariance cases for n <= 12). It shares no code with the crate: weights come from integrating Lagrange
  basis polynomials, the x-derivatives from the coefficients of the integral as a polynomial in x, the peak
  weights from the area applied to unit vectors. `tests/sampled_data.rs` replays them.
- **Measured accuracy.** All 80 cases agree within 1e-13 relative to the stated scale (the sum of
  |weight| times the largest |y|; for an uncertainty, the uncertainty itself). The hand cases of the task
  text agree exactly (`I = 7.5`, `u = 0.18708286933869708`, Simpson 9 against trapezoid 10.5).
  A specs fixture key (`samples/all`) is the only fixture the checker accepts; the real reference is the
  file above because `tests/fixtures/` may not change in this row.
- **Left out, with the reason.** `_f32` versions: not needed, every function is generic over `f32` and `f64`
  (`single_precision_works`). `_propagate` for the running integrals (`cumulative_*`): the uncertainty of
  every output value needs the whole covariance of the running sums; the caller can use `weights_between`
  with `integral_u_cov` for one limit. No uncertainty with uncertain `x` for Simpson: the
  derivative rule of the text is for the trapezoid only. The C library and the other languages: later tasks.

## Signatures and descriptions

### sampled::weights_trapezoid_x

**In plain words:** Gives the weight of each measured value in the trapezoid area, so that the area is the sum of weight times value. Use it to reuse the weights for many value lists or for uncertainty.

**Call:**

```text
pub fn weights_trapezoid_x<T: Float>(x: &[T], out: &mut [T]) -> Result<(), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `out`: type `&mut [T]`; unit X. Output weights. Same length as `x`.

**Result:** `Result<(), Error<T>>`: `out[i]` holds the weight of sample `i`. End samples get half a strip; inner samples get half the sum of the two strips next to them.

**Errors:** `InvalidInput`: supply finite positions that rise strictly, and an output slice of the same length.

**Example:**

```rust
use ricemath_quad::sampled::weights_trapezoid_x;
fn main() {
    let mut w = [0.0_f64; 3];
    weights_trapezoid_x(&[0.0, 1.0, 3.0], &mut w).unwrap();
    println!("{w:?}");
}
```

```text
[0.5, 1.5, 1.0]
```

**Method:** It adds half of each strip width to the two samples at the ends of the strip.

### sampled::cumulative_trapezoid_x

**In plain words:** Gives the running area under measured values at uneven positions. Use it to see how much has built up at each reading, such as energy so far.

**Call:**

```text
pub fn cumulative_trapezoid_x<T: Float>(x: &[T], y: &[T], out: &mut [T]) -> Result<(), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `x`; finite.
- `out`: type `&mut [T]`; unit I (Y times X). Output. Same length as `x`.

**Result:** `Result<(), Error<T>>`: `out[0]` is zero and `out[i]` is the trapezoid area from `x[0]` to `x[i]`.

**Errors:** `InvalidInput`: supply equal-length slices, finite values and positions that rise strictly.

**Example:**

```rust
use ricemath_quad::sampled::cumulative_trapezoid_x;
fn main() {
    let mut out = [0.0_f64; 3];
    let x = [0.0, 1.0, 3.0];
    cumulative_trapezoid_x(&x, &[1.0, 2.0, 4.0], &mut out).unwrap();
    println!("{out:?}");
}
```

```text
[0.0, 1.5, 7.5]
```

**Method:** It adds one strip at a time: width times the mean of the two values.

### sampled::cumulative_trapezoid

**In plain words:** Gives the running area under measured values that are the same distance apart. Use it for readings taken every second, to see the total so far.

**Call:**

```text
pub fn cumulative_trapezoid<T: Float>(y: &[T], dx: T, out: &mut [T]) -> Result<(), Error<T>>;
```

**Inputs:**

- `y`: type `&[T]`; unit Y. Measured values. At least one; finite.
- `dx`: type `T`; unit X. Space between samples. Finite; zero and negative values allowed.
- `out`: type `&mut [T]`; unit I (Y times X). Output. Same length as `y`.

**Result:** `Result<(), Error<T>>`: `out[0]` is zero and `out[i] = out[i-1] + dx (y[i-1] + y[i]) / 2`.

**Errors:** `InvalidInput`: supply nonempty finite samples, a finite `dx` and an output slice of the same length.

**Example:**

```rust
use ricemath_quad::sampled::cumulative_trapezoid;
fn main() {
    let mut out = [0.0_f64; 3];
    cumulative_trapezoid(&[0.0, 1.0, 2.0], 1.0, &mut out).unwrap();
    println!("{out:?}");
}
```

```text
[0.0, 0.5, 2.0]
```

**Method:** It adds one strip at a time: `dx` times the mean of the two values.

### sampled::weights_simpson_x

**In plain words:** Gives the weight of each measured value in Simpson's rule for uneven positions. Use it to reuse the weights or to find the uncertainty of the area.

**Call:**

```text
pub fn weights_simpson_x<T: Float>(x: &[T], out: &mut [T]) -> Result<(), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `out`: type `&mut [T]`; unit X. Output weights. Same length as `x`.

**Result:** `Result<(), Error<T>>`: weights `w` so that the area is the sum of `w[i] y[i]`. Two points give the trapezoid weights.

**Errors:** `InvalidInput`: supply finite positions that rise strictly, and an output slice of the same length.

**Example:**

```rust
use ricemath_quad::sampled::weights_simpson_x;
fn main() {
    let mut w = [0.0_f64; 3];
    weights_simpson_x(&[0.0, 1.0, 3.0], &mut w).unwrap();
    println!("{w:?}");
}
```

```text
[0.0, 2.25, 0.75]
```

**Method:** It integrates the parabola through each group of three points over two strips. With an odd number of strips, the last strip alone uses the parabola through the last three points.

### sampled::simpson_x

**In plain words:** Adds up the area under measured values at uneven positions with a rule that follows curves. Use it when the data is smooth and the readings are not evenly spaced.

**Call:**

```text
pub fn simpson_x<T: Float>(x: &[T], y: &[T]) -> Result<T, Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `x`; finite.

**Result:** `Result<T, Error<T>>`: the area in I (Y times X). It is exact for a parabola.

**Errors:** `InvalidInput`: supply equal-length slices, finite values and positions that rise strictly.

**Example:**

```rust
use ricemath_quad::sampled::simpson_x;
fn main() {
    let x = [0.0_f64, 1.0, 3.0];
    let area = simpson_x(&x, &[0.0, 1.0, 9.0]).unwrap();
    println!("{area}");
}
```

```text
9
```

**Method:** It sums the weights of `weights_simpson_x` times the values.

### sampled::cumulative_simpson_x

**In plain words:** Gives the running area under measured values at uneven positions with a rule that follows curves. Use it to see the total so far when the data is smooth.

**Call:**

```text
pub fn cumulative_simpson_x<T: Float>(x: &[T], y: &[T], out: &mut [T]) -> Result<(), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `x`; finite.
- `out`: type `&mut [T]`; unit I (Y times X). Output. Same length as `x`.

**Result:** `Result<(), Error<T>>`: `out[0]` is zero and `out[i]` is the area from `x[0]` to `x[i]`. It is exact for a parabola.

**Errors:** `InvalidInput`: supply equal-length slices, finite values and positions that rise strictly.

**Example:**

```rust
use ricemath_quad::sampled::cumulative_simpson_x;
fn main() {
    let mut out = [0.0_f64; 3];
    let x = [0.0, 1.0, 3.0];
    cumulative_simpson_x(&x, &[0.0, 1.0, 9.0], &mut out).unwrap();
    println!("{:.6} {:.6}", out[1], out[2]);
}
```

```text
0.333333 9.000000
```

**Method:** Strip `i` (from `x[i]` to `x[i+1]`, `i >= 1`) uses the parabola through `x[i-1]`, `x[i]` and `x[i+1]`. The first strip uses the parabola through the first three points. Two points use the trapezoid rule.

### sampled::weights_between

**In plain words:** Gives the weights for the area between two positions that need not be measured positions. Use it to integrate over a part of the data, such as a time window.

**Call:**

```text
pub fn weights_between<T: Float>(x: &[T], a: T, b: T, out: &mut [T]) -> Result<(), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `a`: type `T`; unit X. Lower limit. Not below `x[0]`; below `b`.
- `b`: type `T`; unit X. Upper limit. Not above the last position.
- `out`: type `&mut [T]`; unit X. Output weights. Same length as `x`.

**Result:** `Result<(), Error<T>>`: weights for the area of the straight-line interpolation from `a` to `b`. A cut point shares its weight between its two neighbours.

**Errors:** `InvalidInput`: supply limits with `x[0] <= a < b <= x[n-1]` and the checks of `weights_trapezoid_x`.

**Example:**

```rust
use ricemath_quad::sampled::weights_between;
fn main() {
    let mut w = [0.0_f64; 3];
    weights_between(&[0.0, 1.0, 3.0], 0.5, 2.0, &mut w).unwrap();
    println!("{w:?}");
}
```

```text
[0.125, 1.125, 0.25]
```

**Method:** For each strip it integrates the straight line between the two values over the part of the strip inside `a` to `b`.

### sampled::trapezoid_x_u

**In plain words:** Gives the trapezoid area and its uncertainty when each measured value has an independent uncertainty. Use it to report a result with its error.

**Call:**

```text
pub fn trapezoid_x_u<T: Float>(x: &[T], y: &[T], u_y: &[T]) -> Result<(T, T), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `x`; finite.
- `u_y`: type `&[T]`; unit Y. Standard uncertainty of each value. Same length; finite; not negative.

**Result:** `Result<(T, T), Error<T>>`: the area and its standard uncertainty, `sqrt(sum w_i^2 u_i^2)`.

**Errors:** `InvalidInput`: supply equal-length slices, finite values, non-negative uncertainties and positions that rise strictly.

**Example:**

```rust
use ricemath_quad::sampled::trapezoid_x_u;
fn main() {
    let x = [0.0_f64, 1.0, 3.0];
    let y = [1.0, 2.0, 4.0];
    let (i, u) = trapezoid_x_u(&x, &y, &[0.1; 3]).unwrap();
    println!("{i} {u:.6}");
}
```

```text
7.5 0.187083
```

**Method:** The area is a weighted sum of the values, so the uncertainty follows exactly from the weights.

### sampled::simpson_x_u

**In plain words:** Gives the Simpson area at uneven positions and its uncertainty for independent value uncertainties. Use it for smooth data when you must report the error.

**Call:**

```text
pub fn simpson_x_u<T: Float>(x: &[T], y: &[T], u_y: &[T], work: &mut [T]) -> Result<(T, T), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `x`; finite.
- `u_y`: type `&[T]`; unit Y. Standard uncertainty of each value. Same length; finite; not negative.
- `work`: type `&mut [T]`; unit X. Memory for the weights. Same length as `x`.

**Result:** `Result<(T, T), Error<T>>`: the area and its standard uncertainty.

**Errors:** `InvalidInput`: the checks of `simpson_x` and `trapezoid_x_u`, and a `work` slice of the wrong length.

**Example:**

```rust
use ricemath_quad::sampled::simpson_x_u;
fn main() {
    let mut work = [0.0_f64; 3];
    let x = [0.0, 1.0, 3.0];
    let y = [0.0, 1.0, 9.0];
    let (i, u) = simpson_x_u(&x, &y, &[0.1; 3], &mut work).unwrap();
    println!("{i} {u:.6}");
}
```

```text
9 0.237171
```

**Method:** It computes the weights of `weights_simpson_x` in `work`, then the weighted sums.

### sampled::integral_u_cov

**In plain words:** Gives an area and its uncertainty when the errors of the measured values are linked. Use it when you know the covariance matrix of the values.

**Call:**

```text
pub fn integral_u_cov<T: Float>(weights: &[T], y: &[T], cov: &[T]) -> Result<(T, T), Error<T>>;
```

**Inputs:**

- `weights`: type `&[T]`; unit X. Weights of the rule. Finite.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `weights`; finite.
- `cov`: type `&[T]`; unit Y squared. Covariance matrix, row by row, `n * n` values. Symmetric, positive semidefinite.

**Result:** `Result<(T, T), Error<T>>`: the area `sum w y` and its uncertainty `sqrt(w' V w)`.

**Errors:** `InvalidInput`: supply matching lengths, finite values, a non-negative diagonal and a matrix that is not clearly indefinite.

**Example:**

```rust
use ricemath_quad::sampled::integral_u_cov;
fn main() {
    let cov = [1.0_f64; 4];
    let w = [0.5, 0.5];
    let (i, u) = integral_u_cov(&w, &[1.0, 3.0], &cov).unwrap();
    println!("{i} {u}");
}
```

```text
2 1
```

**Method:** It evaluates the quadratic form of the weights and the covariance matrix.

### sampled::integral_u_with_common

**In plain words:** Gives an area and its uncertainty when each value has its own error and all values share one more error. Use it for a common calibration error.

**Call:**

```text
pub fn integral_u_with_common<T: Float>(weights: &[T], y: &[T], u_y: &[T], u_common: T) -> Result<(T, T), Error<T>>;
```

**Inputs:**

- `weights`: type `&[T]`; unit X. Weights of the rule. Finite.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `weights`; finite.
- `u_y`: type `&[T]`; unit Y. Independent uncertainty of each value. Same length; finite; not negative.
- `u_common`: type `T`; unit Y. Shared uncertainty of all values. Finite; not negative.

**Result:** `Result<(T, T), Error<T>>`: the area and `sqrt(sum w_i^2 u_i^2 + (u_common sum w_i)^2)`.

**Errors:** `InvalidInput`: supply matching lengths, finite values and non-negative uncertainties.

**Example:**

```rust
use ricemath_quad::sampled::integral_u_with_common;
fn main() {
    let w = [0.5_f64, 0.5];
    let y = [1.0, 3.0];
    let (i, u) = integral_u_with_common(&w, &y, &[0.0; 2], 0.1).unwrap();
    println!("{i} {u:.3}");
}
```

```text
2 0.100
```

**Method:** The shared error moves all values together, so it adds the square of `u_common` times the sum of the weights.

### sampled::trapezoid_xy_u

**In plain words:** Gives the trapezoid area and its uncertainty when both the positions and the values are uncertain. Use it when the clock or the scale also has an error.

**Call:**

```text
pub fn trapezoid_xy_u<T: Float>(x: &[T], u_x: &[T], y: &[T], u_y: &[T]) -> Result<(T, T), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `u_x`: type `&[T]`; unit X. Standard uncertainty of each position. Same length; finite; not negative.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `x`; finite.
- `u_y`: type `&[T]`; unit Y. Standard uncertainty of each value. Same length; finite; not negative.

**Result:** `Result<(T, T), Error<T>>`: the area and its uncertainty. All errors are independent.

**Errors:** `InvalidInput`: supply equal-length slices, finite values, non-negative uncertainties and positions that rise strictly.

**Example:**

```rust
use ricemath_quad::sampled::trapezoid_xy_u;
fn main() {
    let (x, u_x) = ([0.0_f64, 1.0], [0.1, 0.1]);
    let y = [1.0, 1.0];
    let (i, u) = trapezoid_xy_u(&x, &u_x, &y, &[0.0; 2]).unwrap();
    println!("{i} {u:.6}");
}
```

```text
1 0.141421
```

**Method:** The slope of the area with respect to each position is `-(y0+y1)/2` at the first position, `(y[i-1]-y[i+1])/2` inside and `(y[n-2]+y[n-1])/2` at the last position.

### sampled::peak_area_with_baseline

**In plain words:** Gives the area of a peak above a straight baseline, with its uncertainty. Use it for a peak in a chromatogram or a spectrum.

**Call:**

```text
pub fn peak_area_with_baseline<T: Float>(x: &[T], y: &[T], u_y: &[T], i_start: usize, i_end: usize, n_base: usize) -> Result<(T, T), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `x`; finite.
- `u_y`: type `&[T]`; unit Y. Standard uncertainty of each value. Same length; finite; not negative.
- `i_start`: type `usize`; unit index. First sample of the peak. Below `i_end`.
- `i_end`: type `usize`; unit index. Last sample of the peak. Below `x.len()`.
- `n_base`: type `usize`; unit count. Samples in each baseline group. At least one; both groups must lie inside the data.

**Result:** `Result<(T, T), Error<T>>`: the trapezoid area of `y` minus the baseline from `x[i_start]` to `x[i_end]`, and its exact uncertainty.

**Errors:** `InvalidInput`: supply indices in range, `n_base >= 1`, a baseline window inside the data and the checks of `trapezoid_x_u`.

**Example:**

```rust
use ricemath_quad::sampled::peak_area_with_baseline;
fn main() {
    let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
    let y = [1.0, 1.0, 3.0, 1.0, 1.0];
    let uy = [0.1; 5];
    let (a, u) = peak_area_with_baseline(&x, &y, &uy, 1, 3, 1).unwrap();
    println!("{a} {u:.6}");
}
```

```text
2 0.122474
```

**Method:** The baseline is the line through the mean position and mean value of the `n_base` samples that end at `i_start` and of the `n_base` samples that start at `i_end`. The area is a weighted sum of the values, so the uncertainty is exact.


## Languages that have these functions now

C library (`rm_quad_*` and `rm_quad_*_f32`, 26 exports), Java, C# and Python (ctypes and pyo3) have all 13 functions. Go (`go/sampled_uncertainty.go`), Ada (`Ricemath_Quad.Generic_Sampled`), WebAssembly with JavaScript (`wasm/js/quad.js`, one module export per precision) and the Excel add-in (13 custom functions) have all 13 functions too. Perl, MATLAB and Octave, R, Fortran, COBOL and the Excel XLL do not have them yet. The pyo3 layer copies its input; only the ctypes layer reads NumPy arrays without a copy.
