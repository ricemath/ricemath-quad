Before: 8 not caught; killed by this row: 0; equivalent: 8.

These are the same eight `>` to `>=` changes that `docs/mutants/capi-10-replay.md` lists, in the
test helper `tests/common/replay.rs`. That file is a fixture-side helper that this row may not edit,
and no exported C function calls it. A `>` to `>=` change alters a replay verdict only when the
compared distance equals the tolerance exactly. The tests in `capi/tests/mutants_10_replay.rs`
already check, for the generated fixtures in both precisions, that no row reaches such an equality.
No production defect was found.

| Location in `tests/common/replay.rs` | Mutation | Code fact that makes it equivalent |
| --- | --- | --- |
| `replay_kronrod`, line 358, result O check | `err > row.tol` to `err >= row.tol` | No Kronrod fixture row has a rounded result distance from `o_rule` equal to `tol`, so both operators give the same verdict. |
| `replay_kronrod`, line 364, resabs O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | No Kronrod fixture row has a `resabs` whose rounded distance from the fixture `resabs` equals `tol`. |
| `replay_routine`, line 623, halves sum | `abs(...) > 2.0 * row.tol` to `abs(...) >= 2.0 * row.tol` | No converged smooth fixture row has a sum of two results at distance `2 * tol` from the problem oracle. |
| `replay_samples`, line 707, O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | No sample fixture row has a result at distance `tol` from `o`. |
| `replay_samples`, line 710, X check | `abs(...) > row.tol + abs(...)` to `abs(...) >= row.tol + abs(...)` | No sample fixture row has a result at distance `tol + abs(x_scipy - o)` from `x_scipy`. |
| `replay_samples`, line 715, polynomial check | `abs(...) > row.tol` to `abs(...) >= row.tol` | No exact-polynomial sample fixture row has a result at distance `tol` from the matching problem oracle. |
| `replay_sequences`, line 777, O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | No sequence fixture row has a value at distance `tol` from `o`. |
| `replay_sequences`, line 783, X check | `abs(...) > row.tol + abs(...)` to `abs(...) >= row.tol + abs(...)` | No sequence fixture row has a value at distance `tol + abs(x - o)` from `x`. |
