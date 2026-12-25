# ricemath_quad for Ada

## New: `Qags` and `Qagi`

Both are in the generic package `Ricemath_Quad.Generic_Qags`. Instantiate it with `Real`, `Types`, `Floats`, `Gauss` and `Kronrod` as in `tests/quad_tests.adb`.

- `Qags (F, A, B, Opts, Capacity)`: adaptive integral over a finite range with Wynn epsilon extrapolation (QUADPACK `dqags`). Use it when the curve is rough near an end. Equal ends give 0 and do not call `F`. Reversed ends negate the value.
- `Qagi (F, A, B, Opts, Capacity)`: adaptive integral over an infinite or half-infinite range (QUADPACK `dqagi`). The ends are not both finite. Reversed ends negate the value.

**Units:** `A` and `B` are in the units of x. The value and `epsabs` have the units of f times x. `epsrel` has no unit.

**Result:** a `Types.Outcome` with the value, an error estimate, the number of calls of `F` and a status (`Converged`, `Subdivision_Limit`, `Roundoff`, `Bad_Integrand`, `No_Convergence`, `Divergent` or `Evaluation_Limit`). Check the status.

**Errors:** `Invalid_Input` for bad options or a bad limit (`Qagi`: a NaN limit, equal limits or two finite limits). `Non_Finite_Value` when `F` returns NaN or infinity. An error in `F` does not cross the call.

**Tests:** `tests/quad_tests.adb` compares both functions with the reference files of `tests/fixtures/` and checks one invalid input. Example: `Qags` on x^3 over [0, 2] gives 4 within the tolerance (the same case as the Rust example of `qags`).
