Previously uncaught: 78; killed: pending final run; equivalent: pending final run.

Counts cover the supplied 78 MISSED mutations; the seven supplied TIMEOUT cases are separate.
Tests check exact zero and endpoint-power integrals, value/error bits, work and level counts,
maximal and exact budgets, nonfinite anchors, tail fits, and node underflow boundaries.
Public regressions have a two-second bound; their unmutated suite ran in 0.01 seconds.
Mutation checks use cargo-mutants 27.1.0, two workers, and a ten-second test timeout.
Interrupted exploratory runs feed the final full-suite iterations through `--iterate`;
only previously caught or unviable mutants are cached, covering all 286 mutations together.

```sh
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-quad -f src/tanh_sinh.rs --no-shuffle --iterate -j 2 --jobserver-tasks 2 --timeout 10 -o target/mutants-tanh-sinh-focused
```

## Timeout analysis

No listed path has an independent iteration cap; a call budget cannot bound zero-call iterations.
| Original location | Mutation | Loop bound |
|---|---|---|
| 61:29 | `-` to `/` | No independent cap: a zero lower limit makes half-width infinite and can leave the node-counting loop returning NaN nodes indefinitely. |
| 146:15 | `+=` to `*=` | No independent cap: first-level stride is one, so the summation index stays one forever. |
| 172:14 | delete unary `-` | No independent cap: growing exponential reaches infinity and NaN distances bypass both termination checks. |
| 172:18 | `*` to `+` | No independent cap: growing exponential reaches infinity and NaN distances bypass both termination checks. |
| 173:30 | `+` to `*` | No independent cap: denominator becomes q and, when q vanishes, distance and weight become NaN. |
| 203:9 | `covers` returns true | No independent cap: covered nodes spend no evaluations, so the budget cannot stop failed convergence. |
| 203:18 | `<` to `>` | No independent cap: default zero-radius tails cover positive distances and bypass evaluation accounting. |

These are mutation-induced risks; production code is unchanged.

## Equivalent survivors

Locations refer to unchanged production source; every final MISSED mutation appears below.

| Location | Mutation | Code fact |
|---|---|---|
| 56:31 | `<` to `<=` | Equal limits return before this comparison, so its operands differ. |
| 76:19 | `==` to `!=` | Swapping which endpoint is checked preserves the probe count: with one zero endpoint both anchor triples are valid together or both collapse under underflow. |
| 79:22 | `>` to `>=` | If y equals lo, monotone anchor ordering forces x or z to fail its strict lower-bound guard. |
| 80:22 | `<` to `<=` | If y equals hi, monotone anchor ordering forces x or z to fail its strict upper-bound guard. |
| 81:22 | `>` to `>=` | Left z equals lo only when x also equals lo; right z remains near hi because four radii are less than the width. |
| 82:22 | `<` to `<=` | Right z equals hi only when x also equals hi; left z remains near lo because four radii are less than the width. |
| 94:39 | `>` to `>=` | A midpoint rounded to lo implies no representable interior point; charging one phantom call still fits every valid positive budget. |
| 94:54 | `<` to `<=` | A midpoint rounded to hi implies no representable interior point; charging one phantom call still fits every valid positive budget. |
| 97:81 | `<` to `<=` | A left node cannot reach the far endpoint except on an adjacent interval at a rounded midpoint; such intervals finish after two zero-call levels before that rounding occurs. |
| 98:69 | `>` to `>=` | A right node cannot reach the far endpoint except on an adjacent interval at a rounded midpoint; such intervals finish after two zero-call levels before that rounding occurs. |
| 114:26 | `>` to `>=` | The same y lower-bound redundancy as 79:22 applies to the guarded fit. |
| 115:26 | `<` to `<=` | The same y upper-bound redundancy as 80:22 applies to the guarded fit. |
| 116:26 | `>` to `>=` | The same z lower-bound redundancy as 81:22 applies to the guarded fit. |
| 117:26 | `<` to `<=` | The same z upper-bound redundancy as 82:22 applies to the guarded fit. |
| 151:26 | `*` to `/` | The sign is exactly +1 or -1, for which multiplication and division give identical bits. |
| 156:20 | `*` to `/` | The sign is exactly +1 or -1, for which multiplication and division give identical bits. |
| 158:30 | `*` to `/` | The sign is exactly +1 or -1, for which multiplication and division give identical bits. |
| 216:18 | `>` to `>=` | A zero ratio has log negative infinity, so power cannot also be strictly greater than -1. |
