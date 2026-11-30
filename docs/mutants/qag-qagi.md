Previously uncaught: 63; killed by this row: 62; equivalent: 1.

| Location | Mutation | Equivalence reason |
|---|---|---|
| `src/qagi.rs:44:22` | `<` to `<=` | The preceding validation rejects equal limits and NaNs, so both comparisons give the same result for every pair reaching this line. |

The integration tests cover exact tolerance equality, child ordering and levels,
roundoff stopping counts, saturated and equal child errors, collapsed intervals,
and all three infinite ranges with reversed limits. Private rule tests compare
mapped polynomials with the finite rule, check opposite evaluation nodes, and
exercise exact underflow-floor equality and nonzero subnormal errors at zero deviation.

The 63 listed mutations were replayed individually in an isolated checkout copy.
The last arithmetic survivor, `src/qag.rs:115:65` (`*` to `/`), was then caught
by cargo-mutants 27.1.0 after adding the slow-drift case of
`qag_guards_roundoff_counters`: the correct relative threshold stops at eight
intervals (315 evaluations). The full rerun started before that final case;
its arithmetic survivor is superseded by this targeted cargo-mutants rerun.
Mutation runs use two workers to obey the repository CPU limit.

Exhaustive results (263 mutations): baseline 175 caught, 63 missed, 25 unviable;
rerun 236 caught, 2 missed, 25 unviable, no timeouts. The final isolated replay
of the original 63 gives 62 killed and only the equivalent comparison surviving.
