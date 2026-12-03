Previously not caught: 45; killed: pending verification; equivalent: pending verification.

The original locations below refer to the task's mutation list; current locations use
function names and expressions because QAGP and level-based selection were added later.
All changes in `src/qags.rs` are within its test module. The public boundary test is
`tests/mutants_5_qags.rs::initial_error_equal_to_tolerance_needs_no_bisection`.

The unit tests exercise strict child-size boundaries, preservation of a scan in
progress, scan truncation, equal large-interval error, epsilon stagnation at five
and six attempts, equal extrapolation errors, correction addition, zero estimates,
relative-error ties, cancellation and all three divergence boundaries. Expected
state values are exact binary fractions or integer counts rather than fixture data.

## Equivalent mutations

| Original location | Mutation | Code fact making the mutation equivalent |
|---|---|---|
| `prepare`, line 388, scan upper bound | `work.len > 2 + N / 2` to `>=` | At equality `N + 3 - work.len` equals `work.len - 1` for even N and `work.len` for odd N, and equivalence requires checking whether the final ranked interval can affect selection. |

## Timeout investigation

At original `prepare` line 401 (current `self.rank += 1`), replacing `+=` with
`*=` leaves the rank unchanged when multiplying by one. The `while self.rank < upper`
loop has no independent iteration limit: when the selected interval is small and
`erlarg > ertest`, it repeats forever. Workspace capacity and the outer adaptive
loop do not bound this inner loop. Production code is unchanged. The unit test
`prepare_preserves_selection_until_large_intervals_are_exhausted` reaches the scan.

## Verification

Mutation analysis and the project gate are pending.
