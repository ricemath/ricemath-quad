Before: 8 not caught; killed by this row: 0; equivalent: 8.

The eight listed mutations change fixture-side checks in `tests/common/replay.rs`.
A `>` to `>=` replacement changes a verdict only at exact equality. The existing
`capi/tests/mutants_10_replay.rs` tests check that equality is unreachable for every
applicable generated fixture row, in both sealed float types. They read generated
values rather than copying constants. No exported C function calls these replay
helpers, so adding C ABI error-code tests cannot distinguish these mutations.
No production change or duplicate test is needed.

| Location in `tests/common/replay.rs` | Mutation | Checkable reason for equivalence with the unchanged fixtures |
| --- | --- | --- |
| `replay_kronrod`, line 358, result O check | `err > row.tol` to `err >= row.tol` | `scalar_boundary` excludes a representable result at rounded distance `tol` from `o_rule` for every Kronrod row. |
| `replay_kronrod`, line 364, resabs O check | `abs(resabs - row.resabs) > row.tol` to `>=` | `scalar_boundary` excludes a representable `resabs` at rounded distance `tol` from the fixture `resabs` for every Kronrod row. |
| `replay_routine`, line 623, halves sum | `abs(s - prow.o) > 2.0 * row.tol` to `>=` | `sum_boundary` excludes a sum of two results at distance `2 * tol` from the problem oracle for every converged finite smooth row. |
| `replay_samples`, line 707, O check | `abs(y - row.o) > row.tol` to `>=` | `scalar_boundary` excludes a representable sample result at rounded distance `tol` from `o` for every sample row. |
| `replay_samples`, line 710, X check | `abs(y - row.x_scipy) > row.tol + abs(row.x_scipy - row.o)` to `>=` | `scalar_boundary` excludes a representable sample result at rounded distance `tol + abs(x_scipy - o)` from `x_scipy` for every sample row. |
| `replay_samples`, line 715, polynomial check | `abs(y - o) > row.tol` to `>=` | `scalar_boundary` excludes a representable sample result at rounded distance `tol` from the matching problem oracle for every exact-polynomial row. |
| `replay_sequences`, line 777, O check | `abs(v - row.o) > row.tol` to `>=` | `scalar_boundary` excludes a representable sequence result at rounded distance `tol` from `o` for every sequence row. |
| `replay_sequences`, line 783, X check | `abs(v - row.x) > row.tol + abs(row.x - row.o)` to `>=` | `scalar_boundary` excludes a representable sequence result at rounded distance `tol + abs(x - o)` from `x` for every sequence row. |

The scalar proof checks the adjacent representable candidates on both sides of
each boundary; rounded subtraction is monotone on each side. The sum proof also
checks whether a boundary candidate can be represented as the sum of two values
of the tested precision. These tests establish equivalence for the fixed fixtures,
not for arbitrary replacement fixtures. Fixture files and replay code are unchanged.

Validation results will be recorded after the mutation campaigns and gate finish.
