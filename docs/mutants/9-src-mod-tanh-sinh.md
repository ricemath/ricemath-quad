Mutants not caught before this row: 28; killed by this row: 1; listed as equivalent: 27 (12 of them only because the command does not compile `src/simd/`).

# Mutants of src/simd/mod.rs, tanh_sinh, qags, exp_sinh, sinh_sinh and extrapolation

`cargo mutants` was installed, but this session was not allowed to run it. The table below
comes from the row's list. I found each mutant by hand at the current lines. The killed mutant
was applied by hand, and it fails `tests/mutants_9_src_mod_tanh_sinh.rs`.

## Killed

| Location | Mutation | Test |
|---|---|---|
| `src/sinh_sinh.rs` `sinh_sinh`, count loop `node(side * T::from_u32(i) * h)` | first `*` to `+` | `sinh_sinh_level_count_is_exact_when_no_tail_stops` |

Row 7 listed this mutant as equivalent. That is true only at stride 1. At stride 2 the shifted
points `(±1 + i) * h` count the even multiples of `h`, not the odd ones, so the count is off by
one. The test finds the smallest budget that lets each level run and checks that the level uses
exactly that budget.

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/exp_sinh.rs` `exp_sinh`, `let sign = if b < a` | `<` to `<=` | `check_one_infinite` requires exactly one infinite limit, so `a == b` cannot get to this line. |
| `src/exp_sinh.rs` `exp_sinh`, `infinite > T::ZERO` | `>` to `>=` | `infinite` is always ±infinity, never zero. |
| `src/extrapolation.rs` `EpsilonTable::diagonal`, `abserr = err2 + err3` | `+` to `-` | `err2 <= eps*\|e2\|` and `err3 <= eps*max(\|e1\|,\|e0\|)`, so both sums are below the floor `5*eps*\|value\|` that `estimate` applies. |
| `src/qags.rs` `qagp`, `a < b && lo < hi && hi < b` | `<` to `<=` | When `a == b` the next terms need `a < p < a`, which is false, and with no points the closure does not run. |
| `src/qags.rs` `qagp`, `a > b && lo > hi && hi > b` | first `>` to `>=` | The same: with `a == b`, `a > p > a` is false. |
| `src/qags.rs` `Adaptive::run`, `while work.len < N` | `<` to `<=` | `bisect` sets `SubdivisionLimit` when the workspace fills, and `prepare` returns `Stop` for any status other than `Converged`, so the loop never tests again at `len == N`. |
| `src/sinh_sinh.rs` `sinh_sinh`, count loop `for side in [-T::ONE, T::ONE]` | delete `-` | `node` makes `x` odd and `weight` even in `t`, so `node(t).is_some() == node(-t).is_some()` and both sides count the same nodes (checked by hand: all tests pass). |
| `src/tanh_sinh.rs` `tanh_sinh`, `if a < b` (orders the limits) | `<` to `<=` | `a == b` returns before this line. |
| `src/tanh_sinh.rs` `tanh_sinh`, `needed` uses `center > lo` | `>` to `>=` | `center == lo` only for adjacent floats; then no probe or node is usable, so `needed <= 1`, and `Options::validate` rejects a budget of 0. |
| `src/tanh_sinh.rs` `tanh_sinh`, `needed` uses `center < hi` | `<` to `<=` | The same: the extra count of 1 never exceeds a budget of at least 1. |
| `src/tanh_sinh.rs` `tanh_sinh`, `result.value * sign * T::HALF` | first `*` to `/` | `sign` is exactly ±1, and `x / ±1 == x * ±1` bit for bit. |
| `src/tanh_sinh.rs` `tanh_sinh`, `(value * sign - result.value)` | `*` to `/` | `sign` is exactly ±1. |
| `src/tanh_sinh.rs` `tanh_sinh`, `result.value = value * sign` | `*` to `/` | `sign` is exactly ±1. |
| `src/tanh_sinh.rs` `level_needed`, `left < grid.hi` | `<` to `<=` | `distance = half*2q/(1+q)`, and `q` rounds to 1 only at steps below about 2^-50, which the budget never lets a level reach; before that `left` rounds to at most the centre, which is below `hi`. |
| `src/tanh_sinh.rs` `level_needed`, `right > grid.lo` | `>` to `>=` | Mirror of the line above: `right >= centre > lo`. |
| `src/tanh_sinh.rs` `Tail::fit`, `ratio > T::ZERO` | `>` to `>=` | `ratio == 0` gives `power = -inf`, which fails `power > -T::ONE`. |
| `src/simd/mod.rs` `select_simd` | `-> false`, `-> true`, `!=` to `==`, `&&` to `\|\|` | `src/lib.rs` compiles `mod simd` only with feature `simd`, which the command does not turn on; the `#[cfg(test)]` tests in the file kill all four under `--features simd`. |
| `src/simd/mod.rs` `available` | `-> false`, `-> true` | Not compiled by the command (feature `simd` is off); `tests/batch.rs` `kernel_name` compares with the CPU probe under `--features simd`. |
| `src/simd/mod.rs` `available` | `&&` to `\|\|` | Not compiled by the command; on a CPU with both AVX2 and FMA, or with neither, `&&` and `\|\|` give the same value. |
| `src/simd/mod.rs` `enabled` | `-> false`, `-> true` | Not compiled by the command; `tests/batch.rs` `kernel_name` sees the change under `--features simd`. |
| `src/simd/mod.rs` `kernel_name` | `-> ""`, `-> "xyzzy"` | Not compiled by the command; `tests/batch.rs` `kernel_name` compares the exact string under `--features simd`. |

## Timeouts (13): does an iteration limit stop the loop?

| Location | Mutation | Limit |
|---|---|---|
| `src/exp_sinh.rs` `exp_sinh`, evaluation loop `t = side * T::from_u32(i) * h` | first `*` to `/` | **No useful limit.** `t = ±h/i` goes to 0, so `node` never returns `None`. The budget is counted in a separate loop that is not changed, and the tail stop needs about 1/eps terms. Only the `u32` overflow of `i` (after about 4e9 calls) stops it. |
| `src/exp_sinh.rs` `exp_sinh`, `sum += h * term` | `+=` to `*=` | Yes. The node loop ends when `node` is `None`, and the value never converges, so the level count stops at the `max_evaluations` budget. |
| `src/qags.rs` `Adaptive::prepare`, counter `+=` | `+=` to `*=` | Yes: `while work.len < N` in `run` stops it when the workspace fills. |
| `src/sinh_sinh.rs` `sinh_sinh`, evaluation loop `t = side * T::from_u32(i) * h` | first `*` to `/` | **No useful limit.** As for `exp_sinh`: `t` goes to 0, `node` stays `Some`, and the budget count loop is not changed. |
| `src/sinh_sinh.rs` `sinh_sinh`, `sum += h * term` | `+=` to `*=` | Yes, the `max_evaluations` count before each level. |
| `src/tanh_sinh.rs` `tanh_sinh`, `half = hi * T::HALF - lo * T::HALF` (2 mutants) | `-` to `/`, `*` to `/` | Yes. A wrong `half` does not converge, and `level_needed` stops at the budget. |
| `src/tanh_sinh.rs` `tanh_sinh`, `(value * sign - result.value).abs()` (2 mutants) | `*` to `+`, `-` to `/` | Yes, the budget check of `level_needed`. |
| `src/tanh_sinh.rs` `tanh_sinh`, `!first && abserr <= tol` | delete `!` | Yes. Only the first level, with `abserr = T::MAX`, can converge, so the budget check of `level_needed` stops it. |
| `src/tanh_sinh.rs` `level_sum`, tail term `tail.power * (...)` and `+ weight.ln()` (2 mutants) | `*` to `/`, `+` to `-` | Yes. The node loop ends at `node == None`, and the budget limits the levels. |
| `src/tanh_sinh.rs` `level_sum`, `j += grid.stride` | `+=` to `*=` | **No.** `j` stays 1, and the `while let` loop calls `f` at the same node with no iteration limit or budget check. |
