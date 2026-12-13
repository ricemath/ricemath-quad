Previously uncaught: 28; killed by this row: 7; equivalent: 17 (four more were already caught by earlier tests).

Locations below use the supplied mutation inventory's line and column numbers.
Only test modules and the named regression test are changed.
The dispatcher is feature-gated: its mutation checks require `--features simd`;
the unfiltered default-feature command does not compile that module.

## Equivalent mutants

| Location | Mutation | Code fact |
|---|---|---|
| exp_sinh:50:21 | `<` to `<=` | `check_one_infinite` ensures one finite and one infinite bound, so the bounds cannot be equal. |
| exp_sinh:53:33 | `>` to `>=` | The checked infinite bound is either positive or negative infinity and cannot equal zero. |
| extrapolation diagonal:215:31 | `+` to `-` | On this converged branch both differences are at most one epsilon of adjacent magnitudes, so the public five-epsilon error floor dominates either expression. |
| qagp:116:13 | `<` to `<=` | With equal outer bounds the remaining strict comparisons require a point both above and below that same bound. |
| qagp:116:45 | `>` to `>=` | With equal outer bounds the remaining strict comparisons require a point both below and above that same bound. |
| Adaptive::run:353:24 | `<` to `<=` | Filling the workspace sets a nonconverged status and `prepare` stops before the loop can retest a full workspace. |
| sinh_sinh:72:22 | delete `-` | Preflight only counts nodes, whose finiteness is symmetric in `t`, so counting the positive side twice gives the same bound. |
| sinh_sinh:74:29 | `*` to `+` | At dyadic steps, shifting this counting grid by one redistributes the symmetric finite tails without changing their total count; on the first grid a finite zero replaces a finite unit node. |
| tanh_sinh:69:31 | `<` to `<=` | Equal bounds return before orientation is selected. |
| tanh_sinh:100:39 | `>` to `>=` | A midpoint rounded to the lower endpoint leaves no interior midpoint or first-level nodes, and the extra preflight count fits every valid positive budget. |
| tanh_sinh:100:54 | `<` to `<=` | A midpoint rounded to the upper endpoint leaves no interior midpoint or first-level nodes, and the extra preflight count fits every valid positive budget. |
| tanh_sinh:125:26 | `*` to `/` | The orientation sign is exactly positive or negative one, for which multiplication and division give identical floating-point results. |
| tanh_sinh:130:20 | `*` to `/` | The orientation sign is exactly positive or negative one, for which multiplication and division give identical floating-point results. |
| tanh_sinh:132:30 | `*` to `/` | The orientation sign is exactly positive or negative one, for which multiplication and division give identical floating-point results. |
| level_needed:215:76 | `<` to `<=` | A left node can round to the opposite upper endpoint only without an interior float, and such an interval converges before reaching that fine grid. |
| level_needed:216:59 | `>` to `>=` | A right node can round to the opposite lower endpoint only without an interior float, and such an interval converges before reaching that fine grid. |
| Tail::fit:303:18 | `>` to `>=` | A zero ratio produces a nonfinite logarithmic power that fails the subsequent integrable-power checks. |

## Caught mutants

| Location | Mutation | Regression evidence |
|---|---|---|
| select_simd:10:5 | return false | Existing `other_overrides_preserve_cpu_detection` requires true for an available CPU. |
| select_simd:10:5 | return true | Existing `scalar_override_skips_simd_detection` requires false for the scalar override. |
| select_simd:10:15 | `!=` to `==` | Existing override tests cover both scalar and automatic requests. |
| select_simd:10:33 | `&&` to `||` | Existing scalar override tests require skipping the CPU probe. |
| available:14:5 | return false | `runtime_dispatch_reports_the_selected_kernel` checks the reported capabilities on the host. |
| available:14:5 | return true | `dispatch_checks_cpus_missing_one_required_feature` runs the probe on CPUs missing a required capability. |
| available:16:47 | `&&` to `||` | The emulated CPU probes separately disable AVX2 and FMA. |
| enabled:28:5 | return false | The runtime dispatch test requires acceleration when supported and requested. |
| enabled:28:5 | return true | The emulated CPU probes require scalar selection when either capability is absent. |
| kernel_name:42:5 | return empty string | The runtime dispatch test checks the complete selected kernel name. |
| kernel_name:42:5 | return xyzzy | The runtime dispatch test checks the complete selected kernel name. |

The CPU emulation test uses `qemu-x86_64` when installed; the native capability
and override tests still run without it. All new integration tests are in
`tests/mutants_11_src_mod_tanh_sinh.rs`. Private checks live in their module's
`#[cfg(test)]` block. The reversed-limit test also checks the exact error-tolerance
boundary without requiring a stored floating-point result.

## Timeout inventory

An evaluation budget is not an iteration bound when a loop does not spend calls.
These statements describe the changed loop, rather than assuming a timeout is a kill.

| Location | Mutation | Does an iteration limit stop the changed loop? |
|---|---|---|
| exp_sinh:98:30 | `*` to `/` | No explicit limit: as `i` grows, reciprocal arguments approach zero and the node can remain finite forever. |
| exp_sinh:110:19 | `+=` to `*=` | No explicit limit: first-level stride one leaves `i` at one, so a non-negligible term can repeat forever. |
| Adaptive::prepare:540:27 | `+=` to `*=` | No explicit limit: rank one remains one while `rank < upper` stays true if that segment is not large. |
| sinh_sinh:99:30 | `*` to `/` | No explicit limit: reciprocal arguments approach zero and the node can remain finite forever. |
| sinh_sinh:111:19 | `+=` to `*=` | No explicit limit: first-level stride one leaves `i` at one, so a non-negligible term can repeat forever. |
| tanh_sinh:74:29 | `-` to `/` | No explicit limit: an infinite half-width can make node distances and weights NaN, bypassing the node stop and counting no calls. |
| tanh_sinh:74:34 | `*` to `/` | No explicit limit: an invalid half-width can keep nodes alive while no interior evaluations are counted. |
| tanh_sinh:130:20 | `*` to `+` | No explicit level limit: with no representable interior nodes, levels can spend no budget while the changed error stays above tolerance. |
| tanh_sinh:130:27 | `-` to `/` | No explicit level limit: zero values can produce NaN error on a zero-call grid and never satisfy convergence. |
| tanh_sinh:136:12 | delete `!` | No explicit level limit: after the first level, convergence is disabled and a zero-call grid can refine forever. |
| level_sum:246:21 | `*` to `/` | Yes, through the unchanged preflight and evaluation budget: only term arithmetic changes, while the counted node traversal and its cutoff remain unchanged. |
| level_sum:246:72 | `+` to `-` | Yes, through the unchanged preflight and evaluation budget: only term arithmetic changes, while the counted node traversal and its cutoff remain unchanged. |
| level_sum:252:11 | `+=` to `*=` | No explicit limit: stride one leaves `j` at one, repeating the same nonterminal node forever. |

No production repair is included. The unbounded-loop locations above are follow-up
findings, not changes to the quadrature algorithms.

## Additional generated mutants

| Location | Mutation | Regression evidence |
|---|---|---|
| exp_sinh:66:9 | delete `abserr` initializer | `insufficient_exp_budget_reports_unknown_error_without_callbacks` requires unknown error (`MAX`) before any complete grid. |
| exp_sinh:67:9 | delete `status` initializer | The same budget test requires `EvaluationLimit` before any complete grid. |

## Verification

The final feature-enabled targeted run tested 30 candidates in five minutes:
13 caught, 17 missed, no timeout or unviable result. Every missed candidate is
listed in the equivalent table. Of the original 28, eleven SIMD mutations were
caught: seven by this row and four by the existing override tests. The two
additional initializer deletions were also caught by the final regression suite.
The separate dispatch-only run caught all seven new SIMD regressions in 43 seconds.

The unfiltered command discovered 932 candidates and was interrupted before
finishing. Its full results are still required; the targeted results do not claim
to cover mutations outside this inventory. The initial targeted baseline invocation
also failed because its Cargo/test-harness separator was incorrect; the completed
runs above used the corrected command and selected build targets.

The project gate passed native, no_std, SIMD, ARM QEMU and C checks, then was
stopped during WebAssembly checks at the session deadline; it did not reach
`GATE GREEN`. Full gate completion remains required.
