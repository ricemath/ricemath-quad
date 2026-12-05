Not caught before: 12; killed by this row: 4; listed as equivalent: 8.

The locations below refer to `tests/common/replay.rs`, also compiled through
`capi/src/../../tests/common/replay.rs`. Only the explicitly allowed `#[cfg(test)]` module is extended; production code
and generated fixtures are unchanged. Equivalence here is relative to the immutable fixture inputs of
these replay helpers, whose callers supply results but cannot supply tolerances.
It is not a claim about arbitrary comparisons or future fixture sets.

`capi/tests/mutants_6_replay.rs` supplies the workspace fixture root lexically,
following the existing C replay harness and retaining its lint context. The
new tests live in the existing shared `#[cfg(test)]` module, as permitted by
the task's specific file-set exception. The two `immutable_*_boundaries` tests
check every affected fixture row for both precisions. They bracket each possible
equality at `center +/- bound` with neighboring f64 values before converting to
the result precision. Rounded subtraction is monotone on either side of the
center, so an equality cannot occur beyond this bracket. NaN cannot distinguish
`>` from `>=`, and infinite results exceed these finite bounds under both.
For half-interval additivity, the candidate must also be expressible as a sum of
two results in the selected precision: rounding that sum to the precision must
leave a representable residual. The only f32 fixture with candidate f64 sum
edges is `exp.cm1`; neither edge has such a two-f32 decomposition.

| Location | Mutation | Equivalent: checkable code fact |
|---|---|---|
| `replay_kronrod:358` | `err > row.tol` to `>=` | No result in either precision has absolute difference from any Kronrod `o_rule` equal to its immutable `tol`. |
| `replay_kronrod:364` | resabs comparison `>` to `>=` | No result in either precision has absolute difference from any Kronrod `resabs` equal to its immutable `tol`. |
| `replay_routine:623` | halves comparison `>` to `>=` | No sum of two results in the selected precision differs from a finite smooth problem's oracle by exactly twice its case tolerance. |
| `replay_samples:707` | O comparison `>` to `>=` | No result in either precision differs from any sample oracle by exactly its immutable tolerance. |
| `replay_samples:710` | X comparison `>` to `>=` | No result in either precision differs from any sample scipy reference by exactly its tolerance plus reference discrepancy. |
| `replay_samples:715` | exact-polynomial comparison `>` to `>=` | No result in either precision differs from any applicable problem oracle by exactly the sample tolerance. |
| `replay_sequences:777` | O comparison `>` to `>=` | No result in either precision differs from any sequence oracle by exactly its immutable tolerance. |
| `replay_sequences:783` | X comparison `>` to `>=` | No result in either precision differs from any sequence reference by exactly its tolerance plus reference discrepancy. |

| Location | Mutation | Regression test and distinguishing behavior |
|---|---|---|
| `replay_kronrod:357` | `/` to `%` | `kronrod_report_preserves_normalized_error` compares the report's exact bits with the maximum normalized core error; a remainder loses normalization. |
| `replay_kronrod:357` | `/` to `*` | `kronrod_report_preserves_normalized_error` compares the report's exact bits with the maximum normalized core error; multiplication scales the error down. |
| `replay_routine:593` | X comparison `>` to `>=` | `routine_accepts_reference_error_at_tolerance` supplies the reachable f64 `qagi` reference boundary for a converged row and requires acceptance. |
| `replay_routine:597` | `*` to `/` | `routine_honesty_respects_noise_scale` requires a true-error diagnostic for `power.k1`, whose subunit noise scale becomes an excessive allowance when used as a divisor. |

Validation used cargo-mutants 27.1.0 and two jobs, following the repository CPU
limit. The full original sweep tested 283 mutants: 243 caught, 28 unviable,
11 missed and one timeout at `replay_routine:597:73` (20-second test limit).
The final rerun used the same package/file command with `--iterate` and
`--jobserver-tasks 2`; it excluded the 271 previously caught or unviable mutants
and retested all twelve unresolved cases against the final source. Result:
**4 caught, 8 missed, no timeouts**. The eight missed locations are exactly the
equivalence table above. No production defect was found.

`cargo test --offline --locked -j 2 --workspace` passed. Each of the five new
tests also passed independently in 0.091 to 0.207 seconds. The final C harness
passed all 22 tests, including the existing f64/f32 C-to-core bit comparisons.
`tools/gate.sh` exited 0 and ended with `GATE GREEN`. The successful run set
`XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` to writable directories under `target/`
and preserved the existing `GOCACHE`; the earlier default staticcheck cache was
read-only. No gate or repository configuration was changed.
