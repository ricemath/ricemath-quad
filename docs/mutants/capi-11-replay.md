Before: 8 not caught; killed by this row: 0; equivalent: 8.

The eight listed mutations are equivalent for the immutable generated fixtures,
in both precisions. Each changes `>` to `>=`, so it can change the verdict only
when the computed distance equals the tolerance exactly. The existing tests
`f64_fixture_boundaries_exclude_all_eight_equalities` and
`f32_fixture_boundaries_exclude_all_eight_equalities` in
`capi/tests/mutants_10_replay.rs` check all eight boundaries using embedded
fixtures, without the shared reader's manifest-directory skip. No fixture
values, tolerances or production code are changed by this row.

| Location in `tests/common/replay.rs` | Mutation | Checkable reason for equivalence |
| --- | --- | --- |
| `replay_kronrod`, line 358, result O check | `err > row.tol` to `err >= row.tol` | For every Kronrod fixture row, `scalar_boundary` excludes a result in either precision whose rounded distance from `o_rule` equals `tol`. |
| `replay_kronrod`, line 364, resabs O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | For every Kronrod fixture row, `scalar_boundary` excludes a `resabs` in either precision whose rounded distance from the fixture `resabs` equals `tol`. |
| `replay_routine`, line 623, halves sum | `abs(...) > 2.0 * row.tol` to `abs(...) >= 2.0 * row.tol` | For every converged finite smooth fixture row, `sum_boundary` excludes a sum of two results in the tested precision whose rounded distance from the problem oracle equals `2 * tol`. |
| `replay_samples`, line 707, O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | For every sample fixture row, `scalar_boundary` excludes a result in either precision whose rounded distance from `o` equals `tol`. |
| `replay_samples`, line 710, X check | `abs(...) > row.tol + abs(...)` to `abs(...) >= row.tol + abs(...)` | For every sample fixture row, `scalar_boundary` excludes a result in either precision whose rounded distance from `x_scipy` equals `tol + abs(x_scipy - o)`. |
| `replay_samples`, line 715, polynomial check | `abs(...) > row.tol` to `abs(...) >= row.tol` | For every exact-polynomial sample fixture row, `scalar_boundary` excludes a result in either precision whose rounded distance from the matching problem oracle equals `tol`. |
| `replay_sequences`, line 777, O check | `abs(...) > row.tol` to `abs(...) >= row.tol` | For every sequence fixture row, `scalar_boundary` excludes a result in either precision whose rounded distance from `o` equals `tol`. |
| `replay_sequences`, line 783, X check | `abs(...) > row.tol + abs(...)` to `abs(...) >= row.tol + abs(...)` | For every sequence fixture row, `scalar_boundary` excludes a result in either precision whose rounded distance from `x` equals `tol + abs(x - o)`. |

Rounded subtraction is monotone on either side of each reference. The boundary
tests check the rounded reference plus or minus the bound and both adjacent
f64 values, converted to the tested precision. The sum check additionally
excludes a two-term split in the tested precision for a candidate that attains
equality. Both tests assert that every fixture family was visited.

These comparisons belong to test support rather than the exported C
implementation. Existing `mutants_7_replay` and `mutants_8_replay` targets also
run the shared replay self-tests with the root fixtures available. The
classification therefore does not rely on those helpers being unused by the
original C fixture harness. It does not claim equivalence for replacement
fixtures. There is no production defect to report and no new regression test
is needed for an unreachable equality already covered by these tests.

Validation: cargo-mutants 27.1.0 ran offline for package
`ricemath-quad-capi` and file `capi/src/../../tests/common/replay.rs`, without
shuffle and with two jobs to follow the repository CPU limit. The initial
campaign tested 283 mutants in 11 minutes: 245 caught, 30 unviable and exactly
the eight table entries missed, with no timeouts. Repeating that selection
with `--iterate` excluded 275 previously caught or unviable mutants and
reported the same eight survivors in 47 seconds, with no timeouts. Both runs
returned exit code 2 because of these documented equivalents.

The focused command
`cargo test --offline --locked -j 2 -p ricemath-quad-capi --test mutants_10_replay`
passed both boundary proof tests in 0.01 seconds.

The full project gate passed with exit code 0 and final line `GATE GREEN`,
including `cargo test --offline --locked -j 2 --workspace`. It ran as
`nice -n 10 env XDG_CACHE_HOME="$PWD/target/gate-cache" tools/gate.sh` so the
cache stayed in writable, ignored build storage. Only this report and the
required worker notes were added; existing tests supply the equivalence proof.
