64 not caught before; killed and equivalent counts pending the final mutation run.

The regression suite is `tests/mutants_other_rules.rs`. Production source is unchanged.
The full nine-file sweep uses cargo-mutants 27.1.0 with four workers sharing two
jobserver CPU slots and an eight-second test timeout. Results are provisional until
that sweep and any survivor reruns finish.

| Timeout location | Mutation | Loop limit review |
|---|---|---|
| `src/exp_sinh.rs:89:30` | `*` to `/` | No iteration cap: reciprocal indices approach the center while the inner sampling loop has no budget check. |
| `src/exp_sinh.rs:101:19` | `+=` to `*=` | No iteration cap: on the first level stride is one, so multiplying leaves index one unchanged. |
| `src/sinh_sinh.rs:76:30` | `*` to `/` | No iteration cap: reciprocal indices approach the center while the inner sampling loop has no budget check. |
| `src/sinh_sinh.rs:88:19` | `+=` to `*=` | No iteration cap: on the first level stride is one, so multiplying leaves index one unchanged. |

Tail stopping or a nonfinite sum can exit these loops, but neither is a fixed iteration
limit. No production fix is included in this tests-only row.
