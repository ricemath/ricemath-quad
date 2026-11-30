64 not caught before; 58 killed by this row; 6 equivalent.

These counts cover the 64 original MISSED entries, excluding the four original
TIMEOUT entries. Regression tests are in `tests/mutants_other_rules.rs`.
Production code and generated fixtures are unchanged.

| Location | Mutation | Code fact that makes the mutation equivalent |
|---|---|---|
| `src/exp_sinh.rs:33:21` | `<` to `<=` | Limit validation requires exactly one finite endpoint, so the endpoints cannot compare equal. |
| `src/exp_sinh.rs:36:33` | `>` to `>=` | The selected infinite endpoint is positive or negative infinity and cannot equal zero. |
| `src/extrapolation.rs:106:31` | `+` to `-` | Both differences satisfy their relative epsilon bounds here, so the five-epsilon floor in `estimate` masks either their sum or their difference. |
| `src/kronrod.rs:211:26` | `&&` to `||` | A zero raw error remains zero through rescaling, while zero absolute deviation means constant samples whose roundoff error is covered by the subsequent error floor. |
| `src/sinh_sinh.rs:49:22` | delete unary `-` | Preflight only counts nodes, and finiteness of the odd position and even weight is symmetric in the two sides. |
| `src/sinh_sinh.rs:51:29` | `*` to `+` | Adding the sides shifts the dyadic counting grids by opposite integer numbers of strides, transferring central nodes between sides without changing the total preflight count. |

The last mutation changes only counting; the integration loop still samples the
original nodes, and nodes between the shifted grid origins are finite.
The zero-deviation Kronrod case includes zero divided by zero: `Float::min`
selects its finite operand, leaving zero after multiplication and before the floor.

| Original timeout location | Mutation | Iteration limit review |
|---|---|---|
| `src/exp_sinh.rs:89:30` | `*` to `/` | No iteration cap: reciprocal indices approach the center, and the sampling loop has no evaluation-budget check. |
| `src/exp_sinh.rs:101:19` | `+=` to `*=` | No iteration cap: first-level stride is one, so index one never advances. |
| `src/sinh_sinh.rs:76:30` | `*` to `/` | No iteration cap: reciprocal indices approach the center, and the sampling loop has no evaluation-budget check. |
| `src/sinh_sinh.rs:88:19` | `+=` to `*=` | No iteration cap: first-level stride is one, so index one never advances. |

Tail stopping and nonfinite sums can exit these loops but impose no iteration
limit. All four mutations timed out with an eight-second test limit.
Targeted full-suite runs account for all 68 original entries. The broader nine-file
sweep uses focused tests first, followed by full-suite survivor checks.
