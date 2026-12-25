# Integrals in 2 and more dimensions (Rust)

Row QUAD-CUBATURE-RS. Nothing is published. `capi/` and the other language folders are not changed;
the next tasks add them. All items are in the module `cubature` (`ricemath_quad::cubature`), not at the crate root.
`T` is `f32` or `f64` (trait `Float`). No allocation, `no_std`, `libm` only. The caller gives the work memory.

## New signatures

```rust
pub const MAX_DIMENSION: usize = 8;
pub struct CubBox<T>;            // memory of one box; CubBox::new(), Default
pub struct GenzMalikRule<T> { pub dimension: usize, pub a: T, pub b: T, pub c: T, pub w7: [T; 5], pub w5: [T; 4] }
pub struct BoxEstimate<T> { pub value: T, pub error: T, pub axis: usize, pub evaluations: u32 }

pub fn genz_malik_rule<T: Float>(n: usize) -> Result<GenzMalikRule<T>, Error<T>>
pub fn genz_malik_box<T: Float, F: FnMut(&[T]) -> T>(f: F, lower: &[T], upper: &[T]) -> Result<BoxEstimate<T>, Error<T>>
pub fn cubature<T: Float, F: FnMut(&[T]) -> T>(f: F, lower: &[T], upper: &[T], options: &Options<T>, boxes: &mut [CubBox<T>]) -> Result<Integral<T>, Error<T>>
pub fn nested2<T, F, G, H, const N: usize, const M: usize>(f: F, a: T, b: T, lower: G, upper: H, options: &Options<T>, outer: &mut Workspace<T, N>, inner: &mut Workspace<T, M>) -> Result<Integral<T>, Error<T>>
    // F: FnMut(T, T) -> T, G, H: FnMut(T) -> T
pub fn nested3<T, F, G1, H1, G2, H2, const N: usize, const M: usize, const K: usize>(f: F, a: T, b: T, ylo: G1, yhi: H1, zlo: G2, zhi: H2, options: &Options<T>, outer: &mut Workspace<T, N>, middle: &mut Workspace<T, M>, inner: &mut Workspace<T, K>) -> Result<Integral<T>, Error<T>>
    // F: FnMut(T, T, T) -> T, G1, H1: FnMut(T) -> T, G2, H2: FnMut(T, T) -> T
pub fn triangle_sym2<T: Float, F: FnMut(T, T) -> T>(f: F, v: [[T; 2]; 3]) -> Result<T, Error<T>>
pub fn tetrahedron_sym2<T: Float, F: FnMut(T, T, T) -> T>(f: F, v: [[T; 3]; 4]) -> Result<T, Error<T>>
pub fn triangle_gauss<T: Float, F: FnMut(T, T) -> T>(f: F, v: [[T; 2]; 3], order: u32) -> Result<T, Error<T>>
pub fn tetrahedron_gauss<T: Float, F: FnMut(T, T, T) -> T>(f: F, v: [[T; 3]; 4], order: u32) -> Result<T, Error<T>>
```

- `cubature`: 2 to 8 dimensions; a slice of `CubBox` is the list of boxes (its length is the most boxes). The result is
  an `Integral` (`steps` = boxes used). `Converged`, `SubdivisionLimit` (list full, best value) or `EvaluationLimit`.
  Reversed limits give the negative. An infinite limit uses the substitutions in the module text
  (`[a, inf)`: `x = a + t/(1-t)`; `(-inf, b]`: `x = b - t/(1-t)`; whole line: `x = t/(1-t^2)`; the integrand is multiplied by `dx/dt`).
- Errors: `Error::InvalidInput` for wrong lengths, dimension outside 2 to 8, NaN limit, a lower limit of +inf or upper of -inf,
  empty `boxes`, invalid options, `max_evaluations` below one rule application (`2^n + 2n^2 + 2n + 1`), a bad simplex corner or Gauss order;
  `Error::NonFiniteValue` for a non-finite integrand value.
- `nested2`, `nested3`: Gauss-Kronrod 21 (`qag`) on each level; inner tolerance a tenth (a thirtieth for 3 levels) of the outer.
  `max_evaluations` limits each one-dimensional integration, not the total; `evaluations` is the total count of calls of `f`.

## Method and constants

- Pair of degree 7 and 5 (Genz and Malik; cited by name, `read: none`, `locator: missing`). Points on `[-1, 1]^n`: centre, `+-sqrt(a) e_i`,
  `+-sqrt(b) e_i`, `+-sqrt(b)(e_i +- e_j)`, `2^n` vertices `+-sqrt(c)`. The weights are solved from the moment equations of
  `1, x^2, x^4, x^2y^2, x^6, x^4y^2, x^2y^2z^2` (degree 7) and `1, x^2, x^4, x^2y^2` (degree 5, no vertices).
- **Not derived:** the equations leave one free number. `c = 9/19` is a chosen value (it gives `b = 9/10`, `a = 9/70` and positive weights for n = 2 to 8).
  It is not a fitted constant, but another `c` gives another valid rule. The owner may choose another value; `tools/oracle/gen_cubature.py` (`solve_radii`) and `genz_malik_rule` change together.
- The error of a box is `|I7 - I5|`; the split axis has the largest fourth difference `|f(+r3)+f(-r3)-2f(0) - (b/a)(f(+r2)+f(-r2)-2f(0))|`.
- Triangle and tetrahedron: `*_sym2` have degree 2 (edge midpoints; four points `s = (5 - sqrt 5)/20`, from `12 s^2 - 6 s + 3/5 = 0`).
  `*_gauss` collapse the unit square or cube (Duffy map) and use `gauss_legendre`; degree `2 order - 2` (triangle), `2 order - 3` (tetrahedron).
- Dimension: use `cubature` up to 5 or 6 dimensions for smooth integrands. Above 6, or for rough integrands, the library `qmc` is the better choice.

## Measured accuracy

Reference: `tests/fixtures/cubature.tsv` (exact rational moment solution; mpmath 60 digits for closed forms, 22 digits for nested `mpmath.quad`).
- Weights equal the exact weights to 1e-14 (n = 2 to 8). Monomials of total degree up to 7 are exact to 1e-14.
- `exp(sum x)` in 2, 3, 5 dimensions at `epsrel = 1e-8`: converged, true error below the estimate.
- Peaked `prod exp(-25 (x - 1/2)^2)` at `epsrel` 1e-6 (n = 2, 3) and 1e-2 (n = 5): converged, true error below the estimate.
- Corner-singular `prod x^(-1/2)` at `epsrel = 1e-3`: n = 2 error 4.0e-3 (estimate 4.0e-3); n = 3 error 7.3e-3 (estimate 8.0e-3); n = 5 stops at the evaluation limit with error 0.71 (estimate 0.89). The estimate is above the true error in all three, but is near it, so it is no safe bound for a singular corner; the relative error is 0.2 % (n = 2), 0.9 % (n = 3) and 2.2 % (n = 5).
- `nested2` and `nested3` agree with `mpmath.quad` to 1e-9 at `epsrel = 1e-10`. `triangle_gauss` and `tetrahedron_gauss` of order 12 agree to 1e-13 on an exponential; order 4 is exact to 1e-15 on monomials within the degree.
- New tests take about 12 s in the debug profile.

## Left out, with reasons

- `_u` (uncertainty) variants: none of the new functions has one. The closures give values only; a first-order rule needs derivatives of the integrand, and the crate has no `_u` family to follow.
- Higher-degree symmetric rules on the triangle and tetrahedron: their constants cannot be derived in closed form here without a solver in the crate; the Gauss collapsed rules cover higher degree.
- An infinite limit in `nested2`, `nested3` and the simplex rules: not supported (`InvalidInput`); `cubature` supports it on a box.
- Root re-exports and `capi/`, other languages: next tasks.

## Languages that have the functions now

- Go: `NewGenzMalikRule`, `GenzMalikBox`, `Cubature` (`go/cubature.go`, test `go/cubature_test.go`).
- Go: `Nested2`, `Nested3`, `TriangleSym2`, `TetrahedronSym2`, `TriangleGauss`, `TetrahedronGauss` (`go/cubature_nested.go`, test `go/cubature_nested_test.go`).
- WebAssembly and JavaScript: `cubature` only (`wasm/js/quad.js`, test `wasm/tests/oscillating.mjs`). The nested, triangle and tetrahedron functions are not offered there yet; the box function is the one that a page needs most. Excel add-in: not offered, for the same reason as the oscillating functions (a range holds data, not a function). Ada: not yet.
- Ada, WebAssembly and the Excel add-in: not yet.

## Languages (C library)

Rust and the C library have `cubature` (`rm_quad_cubature`, boxes limit 25, 50 or 100) and the four simplex rules, each with `_f32`. `nested2`, `nested3` and `genz_malik_box` are not in the C library yet; the other languages do not have any of these functions yet.
