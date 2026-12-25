# Cauchy principal value (Rust)

Module `principal_value`. Row QUAD-CAUCHY-PRINCIPAL-VALUE-RS. Later tasks for the C library and the
other languages read these signatures.

## Signatures

```rust
pub fn cauchy_pv<T: Float, F: FnMut(T) -> T, const N: usize>(
    f: F, a: T, b: T, c: T, options: &Options<T>, work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>>

pub fn cauchy_pv_infinite<T: Float, F: FnMut(T) -> T, const N: usize>(
    f: F, c: T, options: &Options<T>, work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>>
```

`f` is the integrand without the factor `1 / (x - c)`. Units: value and `abserr` are in units of
`f` times units of `x`. `evaluations` counts calls of `f` (a difference quotient counts two).

Errors (`Error::InvalidInput`): bad options, a non-finite `a`, `b` or `c`, `a >= b`, `c == a`,
`c == b`. `Error::NonFiniteValue` when `f` is not finite at `c`, `c - d`, `c + d` or at a point
of the rule. `c` outside `[a, b]` gives the ordinary integral of `f(x) / (x - c)` through `qags`.

## Method

`d = min(c - a, b - c)`. Symmetric part: the integral from 0 to `d` of `(f(c+t) - f(c-t)) / t`.
Rest: the ordinary integral of `f(x) / (x - c)` over the part of `[a, b]` outside `[c-d, c+d]`.
Both use `qags` and the caller's workspace (one after the other). The whole line uses `qagi`.

Rounding noise: the quotient has a rounding error of about `EPSILON |f(c)| / t` near 0. The
absolute tolerance of the symmetric part is raised to `1000 EPSILON F` (`F` = largest of
`|f(c)|`, `|f(c-d)|`, `|f(c+d)|`), so the division stops at that level; the level is added to
`abserr`. The rounded end `c + d` adds `EPSILON max(|a|,|b|,|c|) F / d` to `abserr` (this matters
when `c` is very near an end).

## Measured accuracy

`tests/fixtures/principal_value.tsv` (made by `tools/oracle/gen_principal_value.py`, mpmath at 60
digits; the closed forms are the logarithm, polynomial division and the exponential integral Ei;
the Hilbert transform of `1/(1+x^2)` is `-pi c/(1+c^2)`, confirmed there with `mpmath.quad`).
The 36 valid rows (f = 1, x^n, exp(x), c near an end down to 1e-9, c outside the range and the
whole line) agree within `4 max(epsabs, epsrel |o|)` at `epsabs = epsrel = 1e-11`, and `abserr` is
not below the true error in any row (`tests/principal_value.rs`).

## Left out

- `_u` and `_propagate` versions: the first-order rule needs `f'`, which a closure does not give.
- `_f32` functions: the functions are generic, `T = f32` works (one test).
- Singular `f` at `c` or an algebraic end singularity: use `qagp` or `tanh_sinh` for such an
  outer part; not covered here.
- C library, Python and other languages: see the next section.

## Languages that have the functions now

- C library (`rm_quad_cauchy_pv`, `rm_quad_cauchy_pv_infinite`, each also `_f32`), C#, Java, Python
  (ctypes and pyo3), MATLAB and Octave: both functions, double and single precision.
- Perl: both functions, double and `_f32`.
- R: both functions, double only (R has no single precision number).
- Fortran: both functions in module `ricemath_quad`, double only; the `_f32` C names are declared in
  `ricemath_quad_c`.
- Go and Ada: both functions, native ports of the Rust code (Go: `CauchyPV` and `CauchyPVInfinite`, generic over `float32` and `float64`; Ada: `Cauchy_Pv` and `Cauchy_Pv_Infinite` in `Generic_Principal_Value`).
- WebAssembly and JavaScript: `cauchyPv` and `cauchyPvInfinite` in `quad.f64` and `quad.f32` (exports `rm_quad_wasm_cauchy` and `_f32`).
- COBOL and Excel: not offered. Both need a callback, which these languages cannot give (see the
  pages of the languages).

