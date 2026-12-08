Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

# Mutants of `src/qagi.rs`

No test can kill the one mutant of this row, so the row adds no test file.

## Equivalent mutants

| Location | Mutation | Why it is equal |
|---|---|---|
| `src/qagi.rs` line 63, `qagi`, `let reversed = b < a;` | `<` to `<=` | The guard on line 58 returns `Error::InvalidInput` when `a == b` (and when either limit is NaN), so at line 63 `b <= a` and `b < a` have the same value. |
