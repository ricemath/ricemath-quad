Previously missed: 28; killed: pending focused verification; equivalent: pending complete classification.

The full default-feature command was attempted twice. Its first baseline exposed an inherited failing test; the corrected baseline passed. The second run was interrupted after measuring roughly 11 seconds per candidate for 932 candidates. Default features do not compile `src/simd/mod.rs`; SIMD requires `--features simd`. Full results are requested through the input handoff, so these counts are not final.

## Equivalent candidates (public behavior)

| Location | Mutation | Code fact |
|---|---|---|
| `exp_sinh:50` | `<` to `<=` | `check_one_infinite` requires one finite and one infinite limit, so the compared limits cannot be equal. |
| `exp_sinh:53` | `>` to `>=` | `infinite` is an infinity, so it cannot equal zero. |
| `extrapolation:215` | `+` to `-` | This branch accepts two differences bounded by epsilon times adjacent magnitudes, and `estimate` raises either error to at least five epsilons times the returned magnitude. |
| `qagp:116:13` | `<` to `<=` | At equal limits the remaining strict conditions require `a < hi < a`, which is impossible. |
| `qagp:116:45` | `>` to `>=` | At equal limits the remaining strict conditions require `a > hi > a`, which is impossible. |
| `Adaptive::run:353` | `<` to `<=` | Filling the workspace sets `SubdivisionLimit` in `bisect`, and `prepare` stops before the next loop condition. |
| `sinh_sinh:72` | delete minus | This is a node-count pass: the node coordinate is odd and its weight even, so the two signs have equal representable-node counts. |
| `tanh_sinh:69` | `<` to `<=` | Equal limits return before this comparison. |
| `tanh_sinh:130` | `*` to `/` | `sign` is exactly positive or negative one, for which multiplication and division agree. |
| `tanh_sinh:132` | `*` to `/` | `sign` is exactly positive or negative one, for which multiplication and division agree. |
| `Tail::fit:303` | `>` to `>=` | A zero ratio produces a nonfinite power that fails the subsequent strict integrable-power bounds. |

## Timeout loop audit

Locations below use the supplied line numbers and identify the operation, not an asserted current line number. A bound is classified for the mutated loop itself; an outer budget is not a bound when the inner loop cannot return.

| Location | Mutation | Does an iteration limit stop the changed loop? |
|---|---|---|
| `exp_sinh:98` | first `*` to `/` | No explicit limit: division by the index can keep nodes near the endpoint as the index increases, and only a small-term check or nonfinite sum can stop callback evaluation. |
| `exp_sinh:110` | `+=` to `*=` | No explicit limit: at the first level stride is one and the index stays one, so the same node can repeat indefinitely. |
| `Adaptive::prepare:540` | `+=` to `*=` | No explicit limit: rank starts at one and can stay one during the workspace scan. |
| `sinh_sinh:99` | first `*` to `/` | No explicit limit: coordinates tend toward zero as the index increases, preventing the normal overflow termination. |
| `sinh_sinh:111` | `+=` to `*=` | No explicit limit: first-level stride one leaves the index fixed. |
| `tanh_sinh:74` | `-` to `/` | The preflight counts calls against the remaining budget, but a geometry that counts no calls has no independent iteration cap. |
| `tanh_sinh:74` | second `*` to `/` | The preflight counts calls against the remaining budget, but it has no independent iteration cap for a malformed geometry with no counted calls. |
| `tanh_sinh:130` | `*` to `+` | This changes the error, not an index; preflight normally exhausts the evaluation budget, but there is no separate outer level cap. |
| `tanh_sinh:130` | `-` to `/` | This changes the error, not an index; preflight normally exhausts the evaluation budget, but there is no separate outer level cap. |
| `tanh_sinh:136` | delete `!` | Convergence can no longer stop later levels; counted nodes normally exhaust the budget, but empty levels have no separate cap. |
| `level_sum:246` | first `*` to `/` | This changes a weighted term, not traversal; the unchanged grid index advances until `node` returns `None`, with no fixed iteration cap. |
| `level_sum:246` | `+` to `-` | This changes a weighted term, not traversal; the unchanged grid index advances until `node` returns `None`, with no fixed iteration cap. |
| `level_sum:252` | `+=` to `*=` | No explicit limit: first-level stride one leaves the grid index fixed and `level_sum` has no budget check. |

Production code is unchanged. The unbounded-loop risks above are reported for a separate production-code task.

## Hardware-dependent survivors

| Location | Mutation | Reason |
|---|---|---|
| `simd::available:14` | replace with `true` | Both instruction-set probes are true in this run; this is not equivalent on a CPU lacking one required extension. |
| `simd::available:16` | `&&` to `||` | Both instruction-set probes agree in this run; a CPU with only one required extension is needed to exercise the difference. |

`reported_kernel_matches_the_process_override_and_cpu` checks actual availability;
`dispatch_is_checked_in_fresh_processes` covers both scalar and automatic dispatch
without changing the test runner environment or sharing its `OnceLock`.
These two hardware-dependent survivors must not be counted as globally equivalent.
