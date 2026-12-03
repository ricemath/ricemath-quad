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

## Remaining mutations

| Original location | Mutation | Code fact making the mutation equivalent |
|---|---|---|
| `adaptive`, line 131 (now `Adaptive::run`, `while work.len < N`) | `<` to `<=` | Every bisection reaching capacity sets `SubdivisionLimit`, and `prepare` returns `Stop` before the loop condition is rechecked; initial full workspaces return before `run`. |

The scan-boundary test includes even capacity eight with lengths five through eight,
so it distinguishes both branches of the truncated ranking bound at equality.
Additional QAGP survivors introduced after the supplied list will be recorded
separately; they do not change the original set's denominator of 45.

## Timeout investigation

At original `prepare` line 401 (current `self.rank += 1`), replacing `+=` with
`*=` leaves the rank unchanged when multiplying by one. The `while self.rank < upper`
loop has no independent iteration limit: when the selected interval is small and
`erlarg > ertest`, it repeats forever. Workspace capacity and the outer adaptive
loop do not bound this inner loop. Production code is unchanged. The unit test
`prepare_preserves_selection_until_large_intervals_are_exhausted` reaches the scan.

## Verification

Mutation analysis and the project gate are pending.
