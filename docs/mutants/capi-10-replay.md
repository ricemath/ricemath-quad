Before: 8 not caught; killed by this row: 0; equivalent: 8.

All eight changes are equivalent for the immutable generated fixtures in both
precisions. A `>` to `>=` change alters the replay verdict only at exact equality.
The new tests in `capi/tests/mutants_10_replay.rs` embed the generated fixture
files directly, so their checks run under the C package manifest without a
fixture-directory skip. They check candidate values at both tolerance edges
and their adjacent f64 values; subtraction is monotone on each side of the
reference. For sums, any candidate attaining equality is checked for a split
into two values of the tested precision, matching the widened addition in
`replay_routine`.

| Location in `tests/common/replay.rs` | Mutation | Code fact that makes it equivalent |
| --- | --- | --- |
| `replay_kronrod`, line 358, result O check | `err > row.tol` to `err >= row.tol` | For every Kronrod fixture row, `scalar_boundary` excludes a result whose rounded distance from `o_rule` equals `tol`. |
| `replay_kronrod`, line 364, resabs O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | For every Kronrod fixture row, `scalar_boundary` excludes a `resabs` whose rounded distance from the fixture `resabs` equals `tol`. |
| `replay_routine`, line 623, halves sum | `abs(...) > 2.0 * row.tol` to `abs(...) >= 2.0 * row.tol` | For every converged finite smooth fixture row, `sum_boundary` excludes a sum of two results in the tested precision at distance `2 * tol` from the problem oracle. |
| `replay_samples`, line 707, O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | For every sample fixture row, `scalar_boundary` excludes a result at distance `tol` from `o`. |
| `replay_samples`, line 710, X check | `abs(...) > row.tol + abs(...)` to `abs(...) >= row.tol + abs(...)` | For every sample fixture row, `scalar_boundary` excludes a result at distance `tol + abs(x - o)` from the scipy reference `x`. |
| `replay_samples`, line 715, polynomial check | `abs(...) > row.tol` to `abs(...) >= row.tol` | For every exact-polynomial sample fixture row, `scalar_boundary` excludes a result at distance `tol` from the matching problem oracle. |
| `replay_sequences`, line 777, O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | For every sequence fixture row, `scalar_boundary` excludes a result at distance `tol` from `o`. |
| `replay_sequences`, line 783, X check | `abs(...) > row.tol + abs(...)` to `abs(...) >= row.tol + abs(...)` | For every sequence fixture row, `scalar_boundary` excludes a result at distance `tol + abs(x - o)` from the shanks reference `x`. |

Given the generated f64 or f32 fixtures, when the corresponding
`f64_fixture_boundaries_exclude_all_eight_equalities` or
`f32_fixture_boundaries_exclude_all_eight_equalities` test runs, then no listed
equality is reachable. Both tests assert that every fixture family was visited.
These are test-harness comparisons, with no exported C caller that can expose
a difference for the fixed fixtures. No production defect was found. The claim
does not extend to replacement fixtures, which this task forbids changing.

Validation used cargo-mutants 27.1.0, offline, with two jobs to respect the
repository CPU limit. The initial 283-mutant campaign reported the listed
survivors but hit a disk quota error near its end. Repeating the same file and
package selection with `--iterate` skipped 274 previously caught or unviable
mutants and completed the remaining nine: eight missed, one caught, no timeouts.
The eight missed locations are exactly the eight table entries above; exit code
2 on the completed rerun indicates the documented survivors. Both new tests
passed in 0.08 seconds together, and workspace tests and Clippy passed. The full
gate reached `GATE GREEN` with `XDG_CACHE_HOME` under ignored `target/`, needed
because the default staticcheck cache is read-only in the sandbox.
