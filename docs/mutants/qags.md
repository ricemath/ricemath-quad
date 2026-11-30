Previously missed: 109; newly killed: pending measurement; proven equivalent: pending review.

The baseline cargo-mutants 27.1.0 scan reproduced 109 missed, 127 caught,
14 unviable and one timeout among 251 mutations. Both scans use two workers,
following the repository CPU limit. Production code is unchanged.

The new integration tests check every f64 QAGS fixture's independent SciPy
status and evaluation count, integer-polynomial result bits, partition levels,
exact tolerance and evaluation-budget boundaries, and nonfinite refinement.
Private tests use controlled estimates to reach roundoff counters and an exact
geometric limit of zero, including the cancellation/divergence distinction.

The mutation at src/qags.rs:242:22 replaces `rank += 1` with `rank *= 1`.
There is no independent iteration limit on this inner search: rank starts at
one and multiplying by one never advances it when the inspected interval is
small. The outer workspace limit does not stop an inner loop that never returns.
Production code is unchanged, as required by this tests-only row.
