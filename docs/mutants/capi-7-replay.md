Before: 8 not caught; killed by this row: 0; equivalent: 8.

These are equivalent for the immutable fixture inputs, in both precisions.
Changing `>` to `>=` changes a diagnostic only when the computed absolute
error equals its tolerance exactly; the shared tests
`immutable_f64_boundaries_cannot_equal_their_tolerances` and
`immutable_f32_boundaries_cannot_equal_their_tolerances` check that no such
value is representable for these rows.

| Location in `tests/common/replay.rs` | Mutation | Code fact that makes it equivalent |
| --- | --- | --- |
| `replay_kronrod`, line 358, result O check | `err > row.tol` to `err >= row.tol` | For every fixed Kronrod row, `no_scalar_equality` rules out a result in the tested precision whose rounded distance from `o_rule` equals `tol`. |
| `replay_kronrod`, line 364, resabs O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | For every fixed Kronrod row, `no_scalar_equality` rules out a `resabs` in the tested precision whose rounded distance from the reference equals `tol`. |
| `replay_routine`, line 623, halves sum | `abs(...) > 2.0 * row.tol` to `abs(...) >= 2.0 * row.tol` | For every converged finite smooth row, `no_sum_equality` rules out a sum of two values in the tested precision whose rounded distance from the problem oracle equals `2 * tol`. |
| `replay_samples`, line 707, O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | For every fixed sample row, `no_scalar_equality` rules out a value in the tested precision whose rounded distance from `o` equals `tol`. |
| `replay_samples`, line 710, X check | `abs(...) > row.tol + abs(...)` to `abs(...) >= row.tol + abs(...)` | For every fixed sample row, `no_scalar_equality` rules out equality to the computed X allowance about `x_scipy`. |
| `replay_samples`, line 715, exact polynomial check | `abs(...) > row.tol` to `abs(...) >= row.tol` | For every exact polynomial sample row, `no_scalar_equality` rules out equality to `tol` about the problem oracle. |
| `replay_sequences`, line 777, O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | For every fixed sequence row, `no_scalar_equality` rules out a value in the tested precision whose rounded distance from `o` equals `tol`. |
| `replay_sequences`, line 783, X check | `abs(...) > row.tol + abs(...)` to `abs(...) >= row.tol + abs(...)` | For every fixed sequence row, `no_scalar_equality` rules out equality to the computed X allowance about `x`. |

The checks live in the test support, not the exported C functions. They are
not equivalent for arbitrary replacement fixtures. Fixtures are immutable in
this row; no fixture or tolerance was changed.

The new `capi/tests/mutants_7_replay.rs` target reuses the existing C fixture
harness, which calls exported functions and compares their results with the
core crate. It supplies the repository root as the shared reader's compile-time
manifest directory. Previously the shared tests returned early because the C
package has no `tests/fixtures` directory. The new target also asserts that the
resolved fixture directory exists, so a missing directory cannot silently skip
its shared boundary checks. It changes no runtime environment or working directory.

The scalar checks examine both rounded endpoints and their neighboring f64
values; monotonic rounded subtraction brackets all possible equality cases.
For f32 sums, the sum check also tests whether the candidate has a two-f32
split. The tests cover all fixture rows relevant to the eight comparisons.

Validation with cargo-mutants 27.1.0: both full scans tested 283 mutations,
with 8 missed, 247 caught, 28 unviable and no timeouts. The missed set in both
runs is exactly the eight rows above; exit code 2 reflects those equivalents.
Both scans used `--no-shuffle -j 2` to respect the repository CPU limit, with
output under `target/mutants-capi-7` and `target/mutants-capi-7-final`.
The new C target's 23 tests passed in the workspace gate, including both
immutable-boundary proofs and the fixture-directory assertion.

The full gate exited 0 and ended with `GATE GREEN` using writable caches:

```sh
nice -n 10 env XDG_CACHE_HOME="$PWD/target/gate-cache" \
  GOLANGCI_LINT_CACHE="$PWD/target/gate-cache/golangci-lint" tools/gate.sh
```

The first gate attempt stopped at staticcheck because its default cache was
read-only; the rerun changed only cache environment variables.
