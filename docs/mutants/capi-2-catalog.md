Previously uncaught: 139; killed by this row: 139; proven equivalent: 0.

All 139 listed survivors are caught; none is equivalent or unresolved.
Both offline cargo-mutants 27.1.0 runs tested 140 candidates: 139 caught,
one unviable, zero missed, zero timeouts. The unviable candidate is outside
this row's original survivor inventory.

Tests live only in the owner-authorized `#[cfg(test)]` module of
`tests/common/catalog.rs`; production catalog code and C exports are unchanged.
The C replay and thread test binaries already import this module, so the C package
runs these tests without a new integration test file or a lint exception.

Given generated metadata and probes, when every catalog problem is looked up and
evaluated, then `generated_metadata_and_probes_match_catalog` checks IDs, lookup
identity, family and class names, parameter values, bound bits, difficulty flags,
and independent oracle probes from `tests/fixtures/problems.tsv`.
Given each step threshold, when evaluated at equality and adjacent floats,
then `step_at_and_immediately_around_each_threshold` checks its exact jump.
Given an absent ID, when looked up, then `unknown_problem_id_is_rejected` checks
the documented panic. These tests run in 0.01 seconds together in the focused run.
No fixture values were typed or regenerated, and no production defect was found.

Reproduce with the packet's command, using two jobs to obey the repository CPU limit:

```sh
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-quad-capi -f capi/src/../../tests/common/catalog.rs --no-shuffle -j 2 -o target/mutants-capi-2
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-quad-capi --test replay mutation_tests
nice -n 10 tools/gate.sh
```

The table retains every original survivor location and mutation; all entries are
killed, not equivalence claims. Locations refer to the unchanged production code.

| Location | Mutation | Checkable reason the new tests catch it |
|---|---|---|
| `tests/common/catalog.rs:43:9` | `replace Family::name -> &'static str with ""` | Generated fixture family/class names differ from the replacement string. |
| `tests/common/catalog.rs:75:9` | `replace Family::f -> f64 with 0.0` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:75:9` | `replace Family::f -> f64 with 1.0` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:75:9` | `replace Family::f -> f64 with -1.0` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:43:9` | `replace Family::name -> &'static str with "xyzzy"` | Generated fixture family/class names differ from the replacement string. |
| `tests/common/catalog.rs:79:29` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:79:29` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:80:26` | `replace / with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:80:26` | `replace / with % in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:80:33` | `replace + with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:80:33` | `replace + with - in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:80:44` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:80:44` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:80:40` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:80:40` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:81:29` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:81:29` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:82:23` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:82:23` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:82:34` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:82:34` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:83:28` | `replace / with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:83:28` | `replace / with % in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:83:55` | `replace + with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:83:55` | `replace + with - in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:83:42` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:83:42` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:83:34` | `replace - with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:83:34` | `replace - with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:83:47` | `replace - with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:83:47` | `replace - with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:83:62` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:83:62` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:85:36` | `replace / with % in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:85:36` | `replace / with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:85:28` | `replace - with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:85:28` | `replace - with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:86:25` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:86:21` | `delete - in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:86:25` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:88:34` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:88:34` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:89:26` | `replace / with % in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:89:43` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:89:26` | `replace / with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:89:43` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:89:38` | `replace - with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:89:38` | `replace - with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:89:50` | `replace + with - in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:89:50` | `replace + with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:90:32` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:90:32` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:90:39` | `replace - with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:90:39` | `replace - with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:91:32` | `replace / with % in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:91:32` | `replace / with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:91:39` | `replace + with - in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:91:39` | `replace + with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:92:32` | `replace + with - in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:92:32` | `replace + with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:93:28` | `replace / with % in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:93:28` | `replace / with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:94:30` | `replace - with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:94:30` | `replace - with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:95:24` | `replace - with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:95:24` | `replace - with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:96:31` | `replace / with % in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:96:31` | `replace / with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:96:41` | `replace - with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:96:41` | `replace - with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:98:22` | `replace < with == in Family::f` | The step test checks the threshold and its immediately adjacent floats, distinguishing all comparison changes. |
| `tests/common/catalog.rs:98:22` | `replace < with > in Family::f` | The step test checks the threshold and its immediately adjacent floats, distinguishing all comparison changes. |
| `tests/common/catalog.rs:98:22` | `replace < with <= in Family::f` | The step test checks the threshold and its immediately adjacent floats, distinguishing all comparison changes. |
| `tests/common/catalog.rs:104:38` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:104:38` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:104:44` | `delete - in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:105:31` | `replace / with % in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:105:31` | `replace / with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:105:44` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:105:44` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:105:39` | `replace + with - in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:105:39` | `replace + with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:106:34` | `replace / with % in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:106:34` | `replace / with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:106:41` | `replace + with - in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:106:41` | `replace + with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:106:45` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:106:45` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:107:25` | `replace / with % in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:107:25` | `replace / with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:108:25` | `replace / with % in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:108:38` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:108:25` | `replace / with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:108:38` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:108:33` | `replace + with - in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:108:33` | `replace + with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:108:45` | `replace + with - in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:109:25` | `replace / with % in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:108:45` | `replace + with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:109:25` | `replace / with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:109:32` | `replace + with - in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:109:44` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:109:32` | `replace + with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:109:44` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:109:40` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:109:40` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:109:36` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:109:36` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:110:31` | `replace * with + in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:110:31` | `replace * with / in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:110:27` | `delete - in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:111:23` | `replace / with % in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:111:23` | `replace / with * in Family::f` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:131:9` | `replace Class::name -> &'static str with ""` | Generated fixture family/class names differ from the replacement string. |
| `tests/common/catalog.rs:131:9` | `replace Class::name -> &'static str with "xyzzy"` | Generated fixture family/class names differ from the replacement string. |
| `tests/common/catalog.rs:159:9` | `replace Problem::f -> f64 with 0.0` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:159:9` | `replace Problem::f -> f64 with 1.0` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:159:9` | `replace Problem::f -> f64 with -1.0` | Independent generated probes across all 82 problems reject the changed integrand or constant result. |
| `tests/common/catalog.rs:167:24` | `replace == with != in problem` | Lookup must return the identical catalog entry for each generated ID and reject an absent ID. |
| `tests/common/catalog.rs:249:12` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:258:12` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:275:19` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:294:12` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:303:12` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:312:12` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:321:12` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:330:12` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:456:12` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:491:19` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:500:19` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:509:19` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:518:19` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:545:19` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:555:12` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:636:12` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:690:12` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:698:19` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:707:19` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |
| `tests/common/catalog.rs:815:19` | `delete -` | Generated metadata checks compare the signed bound or parameter with the independent fixture. |

Verification: workspace tests, Clippy, and host no_std tests pass.
The final-source mutation repeat also passed: 139 caught, one unviable,
zero missed, zero timeouts. The gate passed Rust, C, Go, ctypes (36 tests), pyo3 (56 tests), and Perl
checks, then failed Prettier on unchanged `excel/tests/addin.test.ts`, outside
this row's permitted paths. GATE GREEN was not reached. The required post-mutation gate
repeat reached the same Prettier failure after the same preceding checks passed.
The protected Excel test file was not changed.
