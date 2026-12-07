Mutants not caught before this row: 31; killed by this row: 3; listed as equivalent: 28 (12 of them only because the command does not compile `src/simd/`).

# Mutants of src/simd/mod.rs, tanh_sinh, exp_sinh, extrapolation, qags and sinh_sinh

This row ran without `cargo mutants`: the tool was present, but this session was not allowed
to run it. The table below came from the row's list. I re-derived each mutant by hand at the
current lines; the old line numbers have moved, so every location names its function and code.
The killed mutants were applied by hand and confirmed to fail
`tests/mutants_7_src_mod_tanh_sinh.rs`.

## Killed

| Location | Mutation | Test |
|---|---|---|
| `src/exp_sinh.rs` `exp_sinh`, `abserr: T::MAX` in the first `Integral` | delete field (takes `blank()`'s 0) | `exp_sinh_budget_stop_reports_the_largest_error` |
| `src/extrapolation.rs` `compact`, `(num - 1) / 2` | `-` to `+` | `epsilon_table_keeps_extrapolating_when_the_table_is_full` |
| `src/extrapolation.rs` `compact`, `(num - 1) / 2` | `-` to `/` | `epsilon_table_keeps_extrapolating_when_the_table_is_full` |

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/exp_sinh.rs` `exp_sinh`, `let sign = if b < a` | `<` to `<=` | `check_one_infinite` rejects `a == b` (both finite or both infinite) before this line. |
| `src/exp_sinh.rs` `exp_sinh`, `infinite > T::ZERO` | `>` to `>=` | `infinite` is always ±infinity, never zero. |
| `src/extrapolation.rs` `diagonal`, `abserr = err2 + err3` | `+` to `-` | `err2 <= eps*|e2|` and `err3 <= eps*max(|e1|,|e0|)`, so either value is below the floor `5*eps*|value|` that `estimate` applies. |
| `src/qags.rs` `qagp`, `a < b && lo < hi && hi < b` | `<` to `<=` | When `a == b` the next terms need `a < p < a`, so `ordered` is `None` either way. |
| `src/qags.rs` `qagp`, `a > b && lo > hi && hi > b` | `>` to `>=` | Same: with `a == b`, `a > p > a` is false. |
| `src/qags.rs` `Adaptive::run`, `while work.len < N` | `<` to `<=` | `bisect` sets `SubdivisionLimit` when the workspace fills (`src/qags.rs` near line 436), and `prepare` returns `Stop` for any status other than `Converged`, so the loop never re-tests at `len == N`. |
| `src/sinh_sinh.rs` `sinh_sinh`, count loop `for side in [-T::ONE, T::ONE]` | delete `-` | The `node` closure is odd in `x` and even in `weight`, so `node(t).is_some() == node(-t).is_some()`, and both sides count the same nodes. |
| `src/sinh_sinh.rs` `sinh_sinh`, count loop `node(side * T::from_u32(i) * h)` | `*` to `+` | The shifted points `±1 + i*h` move the same number of nodes, `1/h`, out of one side and into the other, so the budget count does not change. |
| `src/tanh_sinh.rs` `tanh_sinh`, `if a < b` (orders the limits) | `<` to `<=` | `a == b` returns before this line. |
| `src/tanh_sinh.rs` `tanh_sinh`, `needed` uses `center > lo` | `>` to `>=` | `center == lo` only for adjacent floats; then no probe or node is usable, so `needed <= 1 <= max_evaluations`, and `Options::validate` rejects a budget of 0. |
| `src/tanh_sinh.rs` `tanh_sinh`, `needed` uses `center < hi` | `<` to `<=` | Same: the extra count of 1 never exceeds a budget of at least 1. |
| `src/tanh_sinh.rs` `tanh_sinh`, `result.value * sign * T::HALF` | `*` to `/` | `sign` is exactly ±1, and `x / ±1 == x * ±1` bit for bit. |
| `src/tanh_sinh.rs` `tanh_sinh`, `(value * sign - result.value)` | `*` to `/` | `sign` is exactly ±1. |
| `src/tanh_sinh.rs` `tanh_sinh`, `result.value = value * sign` | `*` to `/` | `sign` is exactly ±1. |
| `src/tanh_sinh.rs` `level_needed`, `left < grid.hi` | `<` to `<=` | `distance = half*2q/(1+q) < half`, so `left` rounds to at most the centre, which is below `hi` at every level that is reached. |
| `src/tanh_sinh.rs` `level_needed`, `right > grid.lo` | `>` to `>=` | Mirror of the line above: `right >= centre > lo`. |
| `src/tanh_sinh.rs` `Tail::fit`, `ratio > T::ZERO` | `>` to `>=` | `ratio == 0` gives `power = -inf`, which fails `power > -T::ONE`. |
| `src/simd/mod.rs` `select_simd` | `-> false`, `-> true`, `!=` to `==`, `&&` to `\|\|` | The module is compiled only with feature `simd`, which the command does not enable; the `#[cfg(test)]` tests in the file kill all four under `--features simd`. |
| `src/simd/mod.rs` `available` | `-> false`, `-> true` | Not compiled by the command (feature `simd` off); `tests/batch.rs` `kernel_name` compares with the CPU probe under `--features simd`. |
| `src/simd/mod.rs` `available` | `&&` to `\|\|` | Not compiled by the command. On a CPU with both AVX2 and FMA, or with neither, `&&` and `\|\|` give the same value. |
| `src/simd/mod.rs` `enabled` | `-> false`, `-> true` | Not compiled by the command; `tests/batch.rs` `kernel_name` sees the change under `--features simd`. |
| `src/simd/mod.rs` `kernel_name` | `-> ""`, `-> "xyzzy"` | Not compiled by the command; `tests/batch.rs` `kernel_name` compares the exact string under `--features simd`. |

## Timeouts (21): is the loop limited?

| Location | Mutation | Limit |
|---|---|---|
| `src/exp_sinh.rs` `exp_sinh`, `t = side * T::from_u32(i) * h` | `*` to `/` | Yes. Inner loop ends when `node` is `None`; outer levels stop at the `max_evaluations` check (`count_nodes`). |
| `src/exp_sinh.rs` `exp_sinh`, `sum += h * term` | `+=` to `*=` | Yes. It never converges, so it runs until `count_nodes` exceeds the `max_evaluations` budget. |
| `src/qags.rs` `Adaptive::prepare`, counter `+=` | `+=` to `*=` | Yes: `while work.len < N` and the evaluation-budget check in `run`. |
| `src/sinh_sinh.rs` `sinh_sinh`, `t = side * T::from_u32(i) * h` | `*` to `/` | Yes, the `max_evaluations` count loop. |
| `src/sinh_sinh.rs` `sinh_sinh`, `sum += h * term` | `+=` to `*=` | Yes, the `max_evaluations` count loop. |
| `src/tanh_sinh.rs` `tanh_sinh`, `half` and `center` (5 mutants) | `*`/`-` to `+`/`/` | Yes. A wrong value does not converge, and `level_needed` stops at the budget. |
| `src/tanh_sinh.rs` `tanh_sinh`, `value` and `abserr` formulas (3 mutants) | `*` to `+`, `-` to `/` | Yes, the budget check of `level_needed`. |
| `src/tanh_sinh.rs` `tanh_sinh`, `result.steps += 1` | `+=` to `*=` | Yes. Every level is a "first" level that calls `f`, so the budget stops it. |
| `src/tanh_sinh.rs` `tanh_sinh`, `!first && abserr <= tol` (2 mutants) | delete `!`, `<=` to `>` | Yes, the budget check of `level_needed`. |
| `src/tanh_sinh.rs` `tanh_sinh`, `grid.step *= T::HALF` | `*=` to `+=` | No budget limit. The step grows, levels soon need 0 calls, and the loop stops only when the halved value underflows to 0 (about 1100 levels). |
| `src/tanh_sinh.rs` `level_sum`, `sum +=` tail term (2 mutants) | `*` to `/`, `+` to `-` | Yes. The node loop ends at `node == None`, and the budget limits the levels. |
| `src/tanh_sinh.rs` `level_sum`, `j += grid.stride` | `+=` to `*=` | **No.** At stride 1, `j` stays 1, and the `while let` loop calls `f` with no iteration limit or budget check. |
| `src/tanh_sinh.rs` `node`, weight `*` | `*` to `+` | Yes. `node` gives `None` when `q` underflows, and the budget limits the levels. |
