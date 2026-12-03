Previously not caught: 45; killed by this row: 44; equivalent: 1.

The counts refer to the supplied list; QAGP was added after that list and contributes additional mutations below. Original locations are retained because functions moved. Only cfg(test) code changes in src/qags.rs.

| Equivalent location | Mutation | Checkable reason |
|---|---|---|
| Original adaptive:131, now Adaptive::run, while work.len < N | < to <= | A bisection reaching capacity sets SubdivisionLimit and prepare stops before the condition is checked again; initially full workspaces return before run. |
| qagp:105, a < b | < to <= | At a == b, lo < hi && hi < b is impossible starting with lo == a. |
| qagp:105, a > b | > to >= | At a == b, lo > hi && hi > b is impossible starting with lo == a. |

Every other MISSED entry from the complete scan is covered by the following tests (unit tests are in src/qags.rs; public tests are in tests/mutants_5_qags.rs).

| Scan location and mutation | Regression and observable outcome |
|---|---|
| qagp:105, && to OR; lo > hi to >=; hi > b to >= | break_points_reject_endpoints_duplicates_and_wrong_order_before_evaluation rejects invalid points before any call. |
| qagp:132, += to -= or *= | cancelling_endpoint_singularities_are_not_divergent converges to the exact antisymmetric integral zero. |
| qagp:141, && to OR; != to ==; == to != | saturated_pieces_share_priority_and_smooth_pieces_keep_their_error checks which half receives evaluations. |
| qagp:152, * to /; > to == or >= | break_point_roundoff_distinguishes_tolerance_equality uses amplitude two and checks strict tolerance equality and initial evaluation counts. |
| qagp:159, != to == | The priority test keeps a smooth half at its initial 21 evaluations. |
| Adaptive::large:362, > to >=; < to <= | prepare_selected_width_equal_to_small_enters_extrapolation checks width and level equality. |
| Adaptive::prepare:504, < to > | prepare_tracks_only_errors_on_strictly_large_children checks levels below, on and above the child threshold. |
| Adaptive::extrapolate:545, * to / | extrapolation_stagnation_requires_six_strictly_small_errors includes errsum two to distinguish multiplication from division. |

At original prepare:401 (scan prepare:529), += to *= leaves rank unchanged in while rank < upper. There is no independent iteration limit: a small selected interval can repeat forever. The outer workspace limit does not bound this loop. Production code is unchanged; the mutation times out after 30 seconds in verification.

The tests also cover scan truncation and continuation, equal large-interval errors, epsilon-error ties, correction addition, relative-error ties, zero estimates and strict divergence boundaries. Expected values use exact mathematics or stated state/count boundaries; no fixture values were entered.

Verification: complete 341-mutation scan followed by survivor reruns and an incremental scan reusing 321 caught/unviable cases; merged results are 293 caught, 44 unviable, three equivalent MISSED entries and one timeout. The last amplitude-two rerun caught the final non-equivalent survivor. Mutation builds select --lib and tests mutants_5_qags, qags, qagp, qagi, skip unrelated simd:: unit tests, use two workers and a 30-second mutation timeout. The full gate exited zero with GATE GREEN, retains all SIMD checks and redirects read-only tool caches under target/ with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE.
