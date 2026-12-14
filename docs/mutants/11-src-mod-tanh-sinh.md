Previously missed: 28; killed: 9; equivalent: 13; unresolved: 6 (partial audit).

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

| `sinh_sinh:74:29` | `*` to `+` | For dyadic steps, `side + i*h` enumerates the same absolute odd-grid nodes twice across the two scans as `side*i*h`, and this pass only counts finite nodes. |
| `tanh_sinh:125:26` | `*` to `/` | This operator applies to `sign`, which is exactly positive or negative one. |

## Remaining boundary classifications

| Location | Mutation | Current evidence and remaining work |
|---|---|---|
| `tanh_sinh:100:39` | `>` to `>=` | This only counts the center; adjacent-limit tests pass, but a complete reachability proof or distinguishing budget case remains to be written. |
| `tanh_sinh:100:54` | `<` to `<=` | This only counts the center; adjacent-limit tests pass, but a complete reachability proof or distinguishing budget case remains to be written. |
| `level_needed:215:76` | `<` to `<=` | This changes the count when the left node equals the opposite endpoint; valid-grid reachability still needs a proof or distinguishing case. |
| `level_needed:216:59` | `>` to `>=` | This changes the count when the right node equals the opposite endpoint; valid-grid reachability still needs a proof or distinguishing case. |

## Caught supplied mutations

| Location | Mutation | Test evidence |
|---|---|---|
| `select_simd:10` | replace with `true` or `false`; `!=` to `==`; `&&` to `||` | The scalar short-circuit and non-scalar CPU-selection tests distinguish all four changes. |
| `available:14` | replace with `false` | The detected CPU has both required extensions and the diagnostic test requires availability. |
| `enabled:28` | replace with `true` or `false` | Fresh scalar and automatic child processes require opposite dispatch states on this CPU. |
| `kernel_name:42` | replace with empty string or `xyzzy` | The diagnostic test checks the complete kernel name. |

Two additional field-deletion mutations (`exp_sinh:66` error and `exp_sinh:67` status) survived the first restricted scan and are caught by `half_line_budget_stop_reports_no_completed_work` in a separate two-mutant run; they are excluded from the supplied count of 28.

The initial 34-candidate focused scan used both `--lib` and `--test`, and did not exercise the public boundary assertions. Its 21 misses are covered by the tables here; its three additional timeouts changed `*` to `+` at `tanh_sinh:125`, `130`, and `132`. The public candidates were rerun using only `--test mutants_11_src_mod_tanh_sinh`. The nine SIMD kills were verified with `--features simd`; default-feature scans cannot exercise that module.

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

## Validation status

Five focused integration tests pass in under one second; four SIMD dispatch tests pass in under one second. The two additional exp-sinh field deletions are caught. Clippy with SIMD enabled passes. The gate passed Rust, no_std, SIMD, AArch64 emulation, wasm and Go checks through cross builds, then stopped in the existing standalone Go module archive step with `tar: This does not look like a tar archive`; it did not reach `GATE GREEN`. The Go lint cache required writable per-process cache paths under `target/`.
