Before: 8 not caught; killed by this row: 0; equivalent: 8.

The eight mutations are in the shared test harness `tests/common/replay.rs`. The package
`ricemath-quad-capi` compiles that file into its test targets through
`#[path = "../../tests/common/mod.rs"]`. In those targets `env!("CARGO_MANIFEST_DIR")` is the
`capi` folder. So `read_table` (line 72) looks for `capi/tests/fixtures/<name>`. That folder
does not exist, and the `assert!(text.is_ok(), ...)` at line 77 stops the helper before it
reads a row. Thus no test of this package can run a mutated comparison. The C ABI replay
(`capi/tests/replay.rs`) embeds the fixture text with `include_str!` and does not call these
helpers. The `mutation_tests` module of `tests/common/replay.rs` returns early in this package
because `fixtures_available()` is false.

`capi/tests/mutants_14_replay.rs` proves this fact for each helper. It calls each helper with a
kernel that records a call. Then it checks that the helper panics with the path of the missing
folder and that the kernel never ran. It checks `f64` and `f32` where the helper has both.
The tests also fail if a later row adds the folder, and then a new row can kill these mutants.

The line numbers in the list came from an earlier commit. The table gives the current lines,
found by the function and the operator.

| Location in `tests/common/replay.rs` | Mutation | Reason for equivalence in this package |
| --- | --- | --- |
| `replay_kronrod`, line 389 (list: 358), result O check | `err > row.tol` to `>=` | `replay_kronrod` calls `rule_rows`, which calls `read_rules` and so `read_table`, and that panics on the missing `capi/tests/fixtures/rules.tsv` before line 389. |
| `replay_kronrod`, line 395 (list: 364), resabs O check | `(resabs - row.resabs).abs() > row.tol` to `>=` | The same `read_table` panic in `rule_rows` occurs before line 395. |
| `replay_routine`, line 682 (list: 623), halves sum | `(s - prow.o).abs() > 2.0 * tol` to `>=` | `replay_routine` calls `read_cases`, which calls `read_table`, and that panics on the missing `capi/tests/fixtures/cases.tsv` before it runs a solver. |
| `replay_samples`, line 764 (list: 707), O check | `(y - row.o).abs() > row.tol` to `>=` | `replay_samples` calls `read_samples`, which calls `read_table`, and that panics on the missing `capi/tests/fixtures/samples.tsv` before line 764. |
| `replay_samples`, line 767 (list: 710), X check | `(y - row.x_scipy).abs() > row.tol + (row.x_scipy - row.o).abs()` to `>=` | The same `read_samples` panic occurs before line 767. |
| `replay_samples`, line 775 (list: 715), polynomial check | `(y - o).abs() > row.tol` to `>=` | The same `read_samples` panic occurs before line 775. |
| `replay_sequences`, line 840 (list: 777), O check | `(v - row.o).abs() > row.tol` to `>=` | `replay_sequences` calls `read_sequences`, which calls `read_table`, and that panics on the missing `capi/tests/fixtures/sequences.tsv` before line 840. |
| `replay_sequences`, line 846 (list: 783), X check | `(v - row.x).abs() > row.tol + (row.x - row.o).abs()` to `>=` | The same `read_sequences` panic occurs before line 846. |

In the root package `ricemath-quad`, the fixtures resolve and these comparisons run. There,
the `immutable_*_boundaries_cannot_equal_their_tolerances` tests in the `mutation_tests`
module and `capi/tests/mutants_10_replay.rs` show that no generated fixture row reaches
equality at these bounds.

Validation: `cargo test --offline -p ricemath-quad-capi --test mutants_14_replay` passed
(5 new tests, 0.00 s). The `cargo mutants` command of the row needed an approval that this
session did not have, so the result above comes from reading the code and from the
reachability tests.
