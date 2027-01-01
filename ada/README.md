# ricemath_quad for Ada

## Native helper names

Ada uses records, enumerations and arrays for the C helpers below. `Types` is an
instance of `Ricemath_Quad.Generic_Types`; `Generic_Kronrod` names an instance of
`Ricemath_Quad.Generic_Kronrod`.

| C helper (without `rm_quad_`) | Ada API or technical reason |
|---|---|
| `code_name` | Results contain typed `Types.Error` values instead of C integer return codes. Use `Types.Message` to format an error. |
| `epsilon_limit` | The epsilon table and its operations are private to the body of `Generic_Qags`. Ada has no public sequence-extrapolation API. `Qags` and `Qagi` use this table internally. |
| `gauss_legendre_order` | `Ricemath_Quad.Gauss_Legendre_Orders (Index)` gives the order. Indices start at 1; iterate over the array's `'Range` to stay within bounds. |
| `gauss_legendre_order_count` | `Ricemath_Quad.Gauss_Legendre_Orders'Length` gives the number of supported orders. |
| `options_default` | `Types.Default_Options` gives the default tolerances and evaluation budget for the instance's real type. |
| `pair_points` | `Generic_Kronrod.Kronrod_Points (P)` gives the Kronrod point count for a `Pair_Id`. |

`tests/ricemath_tests.adb` checks default options, order counts and error text.
`tests/tables_tests.adb` replays the node tables and checks their shapes.
`tests/quad_tests.adb` replays the Kronrod rules and the extrapolating integrators.
The shared reasons are in `docs/language-coverage.md`.

## New: `Qags` and `Qagi`

Both are in the generic package `Ricemath_Quad.Generic_Qags`. Instantiate it with `Real`, `Types`, `Floats`, `Gauss` and `Kronrod` as in `tests/quad_tests.adb`.

- `Qags (F, A, B, Opts, Capacity)`: adaptive integral over a finite range with Wynn epsilon extrapolation (QUADPACK `dqags`). Use it when the curve is rough near an end. Equal ends give 0 and do not call `F`. Reversed ends negate the value.
- `Qagi (F, A, B, Opts, Capacity)`: adaptive integral over an infinite or half-infinite range (QUADPACK `dqagi`). The ends are not both finite. Reversed ends negate the value.

**Units:** `A` and `B` are in the units of x. The value and `epsabs` have the units of f times x. `epsrel` has no unit.

**Result:** a `Types.Outcome` with the value, an error estimate, the number of calls of `F` and a status (`Converged`, `Subdivision_Limit`, `Roundoff`, `Bad_Integrand`, `No_Convergence`, `Divergent` or `Evaluation_Limit`). Check the status.

**Errors:** `Invalid_Input` for bad options or a bad limit (`Qagi`: a NaN limit, equal limits or two finite limits). `Non_Finite_Value` when `F` returns NaN or infinity. An error in `F` does not cross the call.

**Tests:** `tests/quad_tests.adb` compares both functions with the reference files of `tests/fixtures/` and checks one invalid input. Example: `Qags` on x^3 over [0, 2] gives 4 within the tolerance (the same case as the Rust example of `qags`).
