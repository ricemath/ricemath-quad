Previously uncaught: 78; killed: pending final run; equivalent: pending final run.

The regression tests cover endpoint exclusion and evaluation accounting for both
float types, zero values and errors at the bit level, exact budgets, reversal of
singular integrals, tolerance exhaustion, nonfinite anchor errors, tail fitting,
and node underflow boundaries. Production code is unchanged.

The mutation command uses two workers to respect the repository CPU limit and
an explicit ten-second test timeout. The initial baseline run was interrupted
after confirming the supplied survivor and timeout categories; the supplied
78-mutant list defines the comparison baseline. Mutation result JSON, rather
than cargo log files, supplies the classifications below.

## Timeout analysis

None of these paths has an explicit iteration limit independent of node
termination and the evaluation budget. An evaluation budget counts calls, not
iterations; it cannot bound a loop whose nodes require no calls.

| Original location | Mutation | Loop bound |
|---|---|---|
| 61:29 | `-` to `/` | No independent cap: a zero lower limit makes half-width infinite and can leave the node-counting loop returning NaN nodes indefinitely. |
| 146:15 | `+=` to `*=` | No independent cap: first-level stride is one, so the summation index stays one forever. |
| 172:14 | delete unary `-` | No independent cap: growing exponential reaches infinity and NaN distances bypass both termination checks. |
| 172:18 | `*` to `+` | No independent cap: growing exponential reaches infinity and NaN distances bypass both termination checks. |
| 173:30 | `+` to `*` | No independent cap: denominator becomes q and, when q vanishes, distance and weight become NaN. |
| 203:9 | `covers` returns true | No independent cap: covered nodes spend no evaluations, so the budget cannot stop failed convergence. |
| 203:18 | `<` to `>` | No independent cap: default zero-radius tails cover positive distances and bypass evaluation accounting. |

These are mutation-induced risks; this test-only change does not alter the loops.

## Equivalent survivors

Locations refer to the unchanged production source. Strict interior guards and
monotone anchor ordering remain in place on each equivalent comparison.

| Location | Mutation | Code fact |
|---|---|---|
| 56:31 | `<` to `<=` | Equal limits return before this comparison, so its operands differ. |
| 79:22 | `>` to `>=` | If y equals lo, monotone anchor ordering forces x or z to fail its strict lower-bound guard. |
| 80:22 | `<` to `<=` | If y equals hi, monotone anchor ordering forces x or z to fail its strict upper-bound guard. |
| 81:22 | `>` to `>=` | Left z equals lo only when x also equals lo; right z remains near hi because four radii are less than the width. |
| 82:22 | `<` to `<=` | Right z equals hi only when x also equals hi; left z remains near lo because four radii are less than the width. |
| 94:39 | `>` to `>=` | A midpoint rounded to lo implies no representable interior point; charging one phantom call still fits every valid positive budget. |
| 94:54 | `<` to `<=` | A midpoint rounded to hi implies no representable interior point; charging one phantom call still fits every valid positive budget. |
| 114:26 | `>` to `>=` | The same y lower-bound redundancy as 79:22 applies to the guarded fit. |
| 115:26 | `<` to `<=` | The same y upper-bound redundancy as 80:22 applies to the guarded fit. |
| 116:26 | `>` to `>=` | The same z lower-bound redundancy as 81:22 applies to the guarded fit. |
| 117:26 | `<` to `<=` | The same z upper-bound redundancy as 82:22 applies to the guarded fit. |
| 151:26 | `*` to `/` | The sign is exactly +1 or -1, for which multiplication and division give identical bits. |
| 156:20 | `*` to `/` | The sign is exactly +1 or -1, for which multiplication and division give identical bits. |
| 158:30 | `*` to `/` | The sign is exactly +1 or -1, for which multiplication and division give identical bits. |
| 216:18 | `>` to `>=` | A zero ratio has log negative infinity, so power cannot also be strictly greater than -1. |
| 76:19 | `==` to `!=` | Swapping which endpoint is checked preserves the probe count: with one zero endpoint both anchor triples are valid together or both collapse under underflow. |
| 97:81 | `<` to `<=` | A left node cannot reach the far endpoint except on an adjacent interval at a rounded midpoint; such intervals finish after two zero-call levels before that rounding occurs. |
| 98:69 | `>` to `>=` | A right node cannot reach the far endpoint except on an adjacent interval at a rounded midpoint; such intervals finish after two zero-call levels before that rounding occurs. |
| 99:49 | `-` to `+` | The unchanged check after counting still rejects exactly the same incomplete level before any integrand calls. |
| 104:45 | `-` to `+` | The unchanged inner check already rejects every excessive count; without nodes only the first midpoint can cost one call, which every valid initial budget permits. |
