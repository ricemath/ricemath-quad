Before: 8 not caught; killed by this row: 0; equivalent: 8.

All eight mutations are equivalent for the immutable fixture inputs in both
precisions. The comparisons occur in shared test support, not the exported C
implementation. Changing `>` to `>=` changes behavior only at exact equality.
The existing `immutable_f64_boundaries_cannot_equal_their_tolerances` and
`immutable_f32_boundaries_cannot_equal_their_tolerances` tests in
`tests/common/replay.rs` prove that equality is unreachable for these inputs.

| Location in `tests/common/replay.rs` | Mutation | Checkable reason for equivalence |
| --- | --- | --- |
| `replay_kronrod`, line 358, result O check | `err > row.tol` to `err >= row.tol` | `no_scalar_equality` excludes a result in either precision whose rounded distance from each fixed Kronrod `o_rule` equals `tol`. |
| `replay_kronrod`, line 364, resabs O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | `no_scalar_equality` excludes a `resabs` in either precision whose rounded distance from each fixed Kronrod reference equals `tol`. |
| `replay_routine`, line 623, halves sum | `abs(...) > 2.0 * row.tol` to `abs(...) >= 2.0 * row.tol` | `no_sum_equality` excludes a sum of two values in the tested precision whose rounded distance from the oracle equals `2 * tol` for every converged finite smooth case. |
| `replay_samples`, line 707, O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | `no_scalar_equality` excludes a sampled result in either precision whose rounded distance from the fixed oracle equals `tol`. |
| `replay_samples`, line 710, X check | `abs(...) > row.tol + abs(...)` to `abs(...) >= row.tol + abs(...)` | `no_scalar_equality` excludes a sampled result in either precision whose rounded distance from `x_scipy` equals the computed X allowance. |
| `replay_samples`, line 715, exact polynomial check | `abs(...) > row.tol` to `abs(...) >= row.tol` | `no_scalar_equality` excludes a result in either precision whose rounded distance from the problem oracle equals `tol` for every exact-polynomial sample row. |
| `replay_sequences`, line 777, O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | `no_scalar_equality` excludes a sequence result in either precision whose rounded distance from the fixed oracle equals `tol`. |
| `replay_sequences`, line 783, X check | `abs(...) > row.tol + abs(...)` to `abs(...) >= row.tol + abs(...)` | `no_scalar_equality` excludes a sequence result in either precision whose rounded distance from `x` equals the computed X allowance. |

The scalar proof brackets both subtraction boundaries with adjacent f64
values and uses monotonic rounded subtraction to exclude equality. The sum
proof also checks whether any equality candidate can be a sum of two f32
values. Both proofs examine every applicable fixture row.

The existing `capi/tests/mutants_8_replay.rs` target supplies the repository
root to the shared fixture reader at compile time and asserts that the fixture
directory exists. This runs the shared proofs without their missing-directory
early return, alongside C ABI/core bit comparisons. No new test is needed for
an equivalent mutation; another copy of this harness would add no coverage.
No fixture, tolerance, protected source, or existing test was changed.

Validation:

- Both existing immutable-boundary proofs passed in 0.10 seconds with
  `cargo test --offline --locked -j 2 -p ricemath-quad-capi --test mutants_8_replay immutable_`.
- The full project gate exited 0 and ended with `GATE GREEN`, including
  `cargo test --offline --locked -j 2 --workspace`.
- Mutation checks used cargo-mutants 27.1.0, offline and at nice level 10,
  with `-j 2` to obey the repository CPU limit. The initial full-package run
  checked 230 candidates before stopping (202 caught, 24 unviable, four
  documented survivors, no timeouts). The iterate continuation uses
  `-C=--test=mutants_8_replay`, which contains all the shared replay tests.
- An additional full-package run selects the eight boundary comparisons
  using `-F 'replay.rs:(358|364|623|707|710|715|777|783):.*replace > with >='`;
  cargo-mutants also selects eight match-arm deletion candidates with this
  expression. Output stays under `target/mutants-capi-9-final`.

The gate used writable caches via `XDG_CACHE_HOME` and
`GOLANGCI_LINT_CACHE` under `target/gate-cache`; no configuration file was changed.

Combined mutation coverage: 270 distinct candidates; {'CaughtMutant': 235, 'Unviable': 28, 'MissedMutant': 7}. Continuation completed: False.
The additional full-package boundary recheck was still running at the session limit; it is not counted as a completed run.
