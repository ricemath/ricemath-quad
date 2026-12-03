Mutants not caught before this row: 28; killed by this row: 14; listed as equivalent: 13.

Status: all eight integration regressions and both added private regressions pass. The first full six-file run timed out its baseline; its retry passed the baseline but was stopped after four caught cases because rebuilding all targets exceeded the session budget. A focused run used the relevant unit and integration targets and found 16 caught, 19 missed and one timeout among 36 selected current sites. The final focused rerun, with the strengthened history and probe tests, finished with 23 caught, 15 missed and one timeout among 39 cases; a separate tail-ratio run reported the expected equivalent survivor. These targeted counts include sites outside the original 28 and are not interchangeable with the original-list counts.

Of the original 28, 14 are caught and 13 have the equivalence arguments below; the remaining aarch64 dispatch mutation requires the unavailable aarch64 target. Its regression is written and enabled for that target. No complete 670-case sweep is claimed.

| Original sites caught | Regression coverage |
|---|---|
| Batch chunk multiplication (1) | `gauss_legendre_batch_passes_chunk_start_index` checks chunk starts 0, 64, 128. |
| Epsilon history addition (1) | `settled_history_error_includes_all_three_estimates` checks the exact error and history shift. |
| SIMD body `true` and two `&&` changes (3) | `scalar_override_selects_scalar_kernel` checks the forced kernel in a fresh process. |
| First-level equality (1) | Budget, polynomial and endpoint regressions check refinement and convergence. |
| Four original probe comparisons (4) | `all_three_probes_must_be_strictly_inside` checks each endpoint equality. |
| Four original evaluation-node comparisons (4) | The adjacent-float and endpoint regressions reject endpoint calls; these are now two comparisons in `level_sum`. |

## Equivalent mutations

| Location | Mutation | Reason |
|---|---|---|
| `src/exp_sinh.rs:45` sign selection | `<` to `<=` | Valid limits contain exactly one infinity, so the two limits cannot be equal. |
| `src/exp_sinh.rs:48` direction selection | `>` to `>=` | The selected limit is infinite, so it cannot equal zero. |
| `src/tanh_sinh.rs:66` orientation | `<` to `<=` | Equal limits have already returned before the orientation comparison. |
| `src/tanh_sinh.rs` `Tail::fit`, ratio comparison | `>` to `>=` | At a zero ratio the logarithmic power is non-finite and fails the required open integrable-power interval. |

| `src/sinh_sinh.rs:69` preflight side | delete `-` | Node validity is even in the side, so counting the positive side twice gives the same count as counting both sides. |
| `src/sinh_sinh.rs:71` preflight coordinate | first `*` to `+` | On the symmetric uniform grid, shifting the two side traversals by opposite unit offsets makes one gain exactly the nodes the other loses. |
| `src/tanh_sinh.rs:97` centre preflight | `>` to `>=`; `<` to `<=` (two mutants) | A midpoint equal to an endpoint leaves no representable interior nodes, and reserving one unused call cannot exceed the required positive budget. |
| `src/tanh_sinh.rs:212` left cross-bound check | `<` to `<=` | A valid left node lies below the upper endpoint unless the interval has no representable interior, where no actual calls occur. |
| `src/tanh_sinh.rs:213` right cross-bound check | `>` to `>=` | A valid right node lies above the lower endpoint unless the interval has no representable interior, where no actual calls occur. |
| `src/tanh_sinh.rs:122`, `:127`, `:129` orientation arithmetic | `*` to `/` (three mutants) | Each changed operand is the orientation sign, which is exactly positive or negative one. |

The SIMD mutations are not equivalent: CPU capability and architecture restrictions are coverage limits. `scalar_override_selects_scalar_kernel` starts a fresh process with the scalar override set before dispatch is cached; it checks the observable kernel name without changing the parent environment.

## Other reported survivors

| Location | Mutation | Reason and coverage |
|---|---|---|
| `src/simd/mod.rs:20` | `!=` to `==` | This aarch64-only arm is absent on the available target; the scalar-override subprocess test covers the contract when run on aarch64, and this is not classified as equivalent. |
| `src/simd/mod.rs:7` | body replaced by `false` | This additional mutant bypasses acceleration while preserving numerical results; the current checks do not require the automatic kernel to be accelerated. |
| `src/exp_sinh.rs:61` | delete `abserr` field | This additional mutant changes the initial unknown error to zero; the retained budget checks do not assert the initial error for a level that could not start. |

The first focused run also reported the history sum (`src/extrapolation.rs:179`, `+` to `-`) and four strict probe checks (`src/tanh_sinh.rs:192`, columns 50, 60, 70, 80, inclusive comparisons). The new private tests exercise these exact boundaries and history contributions. The final rerun caught all five; it also caught both current evaluation-loop endpoint comparisons, which replace four original sites.

## Timeout audit

Locations below use the original packet's line numbers; the implementation has since split the finite rule into helpers. None of these loops has an independent iteration cap. The table identifies the remaining termination mechanism rather than claiming that a timeout proves an infinite loop.

| Original location and mutation | Remaining termination mechanism |
|---|---|
| `exp_sinh:109`, `*` to `/` | Preflight counts the unmodified grid, but the evaluation loop has only node exhaustion or term stopping; changing its grid can defeat both. |
| `exp_sinh:121`, `+=` to `*=` | The node index can stay at one; the evaluation loop has no budget check of its own. |
| `sinh_sinh:96`, `*` to `/` | Preflight counts the unmodified grid, but the evaluation loop has only node exhaustion or term stopping; changing its grid can defeat both. |
| `sinh_sinh:108`, `+=` to `*=` | The node index can stay at one; the evaluation loop has no budget check of its own. |
| `tanh_sinh:83`, first `*` to `+` | Width arithmetic can invalidate node exhaustion; preflight stops on budget only when nodes require calls. |
| `tanh_sinh:83`, first `*` to `/` | Width arithmetic can invalidate node exhaustion; preflight stops on budget only when nodes require calls. |
| `tanh_sinh:83`, `-` to `/` | Width arithmetic can invalidate node exhaustion; preflight stops on budget only when nodes require calls. |
| `tanh_sinh:83`, second `*` to `+` | Width arithmetic can invalidate node exhaustion; preflight stops on budget only when nodes require calls. |
| `tanh_sinh:83`, second `*` to `/` | Width arithmetic can invalidate node exhaustion; preflight stops on budget only when nodes require calls. |
| `tanh_sinh:168`, `+=` to `*=` | Call accounting can remain zero; the outer loop then depends on convergence and representable-node exhaustion. |
| `tanh_sinh:178`, `*` to `+` | The outer loop still charges calls, but has no step cap if later levels require no calls and fail convergence. |
| `tanh_sinh:178`, `-` to `/` | The outer loop still charges calls, but has no step cap if later levels require no calls and fail convergence. |
| `tanh_sinh:180`, `*` to `+` | The outer loop still charges calls, but has no step cap if later levels require no calls and fail convergence. |
| `tanh_sinh:183`, `+=` to `*=` | Evaluation accounting can remain zero; the outer loop then depends on convergence and representable-node exhaustion. |
| `tanh_sinh:184`, delete `!` | Convergence can be suppressed on refined levels; the budget applies only to nodes that require calls. |
| `tanh_sinh:184`, `<=` to `>` | Zero-error levels can fail the mutated stop test indefinitely when no further calls are needed. |
| `tanh_sinh:188`, `*=` to `+=` | The grid grows instead of refining, so levels can require no calls while the outer loop has no independent step cap. |

Locations to report: the evaluation loops of `exp_sinh` and `sinh_sinh`, and the outer loop and node traversal helpers of `tanh_sinh`, rely on arithmetic progress, node exhaustion, convergence or correctly charged calls rather than independent iteration caps. Production code is unchanged.

The additional `level_sum:243` multiplication-to-division case timed out at 15 seconds. Node traversal has no independent iteration cap; extrapolated tails can avoid charging evaluations, so the outer budget is not a general step bound.

Validation: `nice -n 10 env XDG_CACHE_HOME="$PWD/target/cache" GOLANGCI_LINT_CACHE="$PWD/target/cache/golangci-lint" tools/gate.sh` exited 0 with last line `GATE GREEN`. Writable cache overrides address the sandbox's read-only default staticcheck cache. All eight integration regressions finished in 0.51 seconds in the focused run; the two added private tests each finished in at most 0.01 seconds. Source comparison with the retained head changes only `#[cfg(test)]` modules.
