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
