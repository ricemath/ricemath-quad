Previously uncaught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
| --- | --- | --- |
| `src/qagi.rs:63`, `qagi`, `let reversed = b < a` | `<` to `<=` | The preceding validation returns `InvalidInput` for NaN or equal limits, so every pair reaching this comparison is ordered and unequal, making `<` and `<=` identical for both supported float types. |

No regression test is added because this mutation cannot change observable behavior.
The existing `tests/qagi.rs::invalid_limits` test covers equal finite limits,
equal infinities and NaN limits; `reversed_tails_errors_and_budget` covers both
orientations of valid half-infinite and whole-line intervals for `f32` and `f64`.

Validation with cargo-mutants 27.1.0: a focused rerun reported this exact
mutation as `MISSED` after its baseline passed, consistent with equivalence.
The full sweep completed with 74 caught and 76 unviable mutations; its build
failures limit that sweep, so the comparison was rechecked separately using
temporary storage on the checkout filesystem. Existing QAGI tests passed
(25 tests, 0.62 seconds).
