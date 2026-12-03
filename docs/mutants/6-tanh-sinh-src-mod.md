Mutants not caught before this row: 28; killed by this row: not measured (no cargo on this machine); listed as equivalent: 4 (candidates below).

Status: the tests in `tests/mutants_6_tanh_sinh_src_mod.rs` were written but not run, because `cargo` and `cargo mutants` could not be started in the session. The line numbers of the task list did not match the current files, so each place is named by function and operator.

## Equivalent candidates

| Location | Mutation | Reason |
|---|---|---|
| `src/simd/mod.rs` `enabled` (x86_64 arm) | `&&` to `||` (two places) | The test machine has AVX2 and FMA, so both detections are true and the result only differs on a machine without them. |
| `src/simd/mod.rs` `enabled` (whole function) | body replaced by `true` | On a machine with AVX2 and FMA and without `RICEMATH_QUAD_BATCH_KERNEL=scalar`, the real value is already `true`; the value is cached in a `OnceLock`, so a test cannot set the variable after first use. |
| `src/simd/mod.rs` `enabled` (aarch64 arm) | `!=` to `==` | This arm is compiled only for aarch64 with NEON; it is not built on the x86_64 test machine. |

## Loops that made a run longer than 120 seconds

| Location | Has an iteration limit? |
|---|---|
| `tanh_sinh` outer `loop` (`result.evaluations += calls`, `calls += 3`, `*calls`, `needed` arithmetic) | The only limit is `options.max_evaluations`. A mutant that makes `evaluations` or `calls` stay at zero or shrink removes that limit; the loop then ends only when the level difference meets the tolerance. Not bounded by a step count. |
| `tanh_sinh` `level_needed` and `level_sum` loops (`j += stride`, `step *= HALF`) | They end when `node` returns `None` (distance zero or weight below the smallest normal value). A mutant on `step` or on the node arithmetic can keep `node` returning `Some`, so the limit is lost. |
| `exp_sinh` and `sinh_sinh` outer `loop` and inner `loop` (`sum += h * term` to `*=`, node weight `*` to `/`) | The outer loop is stopped only by the budget and by convergence. The inner loop is stopped by `node` returning `None` or by the term test. A mutant that breaks the sum or the weight can disable both. |

Location to report to the owner: the outer `loop` of `tanh_sinh`, `exp_sinh` and `sinh_sinh` has no step cap of its own; it relies on `max_evaluations` being charged correctly. No code change is made in this row.
