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
