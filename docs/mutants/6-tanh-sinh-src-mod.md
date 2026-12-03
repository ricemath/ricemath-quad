Mutants not caught before this row: 28; killed by this row: measurement pending; listed as equivalent: 4.

Status: the eight integration tests pass, including budget, endpoint, orientation, chunk-index, error-sign and scalar-dispatch checks. The retained private tail tests also pass in the workspace suite. Cargo-mutants 27.1.0 is available: the first full attempt timed out its unmutated baseline at 15 seconds, and the retry passed that baseline with a 120-second timeout. Full and original-site mutation results remain pending; no kill count is inferred from passing unmutated tests.

## Equivalent mutations

| Location | Mutation | Reason |
|---|---|---|
| `src/exp_sinh.rs:45` sign selection | `<` to `<=` | Valid limits contain exactly one infinity, so the two limits cannot be equal. |
| `src/exp_sinh.rs:48` direction selection | `>` to `>=` | The selected limit is infinite, so it cannot equal zero. |
| `src/tanh_sinh.rs:66` orientation | `<` to `<=` | Equal limits have already returned before the orientation comparison. |
| `src/tanh_sinh.rs` `Tail::fit`, ratio comparison | `>` to `>=` | At a zero ratio the logarithmic power is non-finite and fails the required open integrable-power interval. |

The SIMD mutations are not equivalent: CPU capability and architecture restrictions are coverage limits. `scalar_override_selects_scalar_kernel` starts a fresh process with the scalar override set before dispatch is cached; it checks the observable kernel name without changing the parent environment.

## Loops that made a run longer than 120 seconds

| Location | Has an iteration limit? |
|---|---|
| `tanh_sinh` outer `loop` (`result.evaluations += calls`, `calls += 3`, `*calls`, `needed` arithmetic) | The only limit is `options.max_evaluations`. A mutant that makes `evaluations` or `calls` stay at zero or shrink removes that limit; the loop then ends only when the level difference meets the tolerance. Not bounded by a step count. |
| `tanh_sinh` `level_needed` and `level_sum` loops (`j += stride`, `step *= HALF`) | They end when `node` returns `None` (distance zero or weight below the smallest normal value). A mutant on `step` or on the node arithmetic can keep `node` returning `Some`, so the limit is lost. |
| `exp_sinh` and `sinh_sinh` outer `loop` and inner `loop` (`sum += h * term` to `*=`, node weight `*` to `/`) | The outer loop is stopped only by the budget and by convergence. The inner loop is stopped by `node` returning `None` or by the term test. A mutant that breaks the sum or the weight can disable both. |

Location to report to the owner: the outer `loop` of `tanh_sinh`, `exp_sinh` and `sinh_sinh` has no step cap of its own; it relies on `max_evaluations` being charged correctly. No code change is made in this row.
