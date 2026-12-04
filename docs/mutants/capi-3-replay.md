Before: 255 not caught; killed by this row: 0; established equivalent: 0.

# Replay mutation scope blocker

No mutant has been classified as equivalent. The run was stopped after the
scope blocker was confirmed; the original 255 remain unresolved.

cargo-mutants 27.1.0 discovered 283 candidates, rather than the 255 survivors
in the packet. The unmutated C package baseline passed. The run used two jobs
to obey the repository CPU limit. Results below come from structured outcomes,
without reading logfiles.

## Why C export tests cannot observe these changes

`capi/tests/replay.rs:12` imports the shared common module, but uses its
catalog only; its own fixture reader and C/core comparison code do not call
`common::replay`. `capi/src/catalog.rs` likewise uses only `common::catalog`.
The changed helper functions have no exported C callers.

For example, replacing `num` with `0.0` changes parsing of a nonzero number;
it is not an equivalent function. It survives because the selected C package
tests never call it. Adding C boundary assertions cannot expose that change.

Calling the shared replay functions from a new C integration test also requires
solving the fixture root: `read_table` uses `env!("CARGO_MANIFEST_DIR")`, so
in this package it looks under `capi/tests/fixtures`, whereas the fixtures
are under `tests/fixtures`. Changing shared helpers, adding fixture copies,
and changing existing C tests are explicitly forbidden by this packet.

The owner must choose a corrected scope before implementation. Recommended:
a separately planned core-package helper-testing row with permission for
private helper tests. Alternatively, plan a C boundary row targeting C sources.

## Observed survivors in the interrupted run

| Location | Mutation | Checkable reason for survival |
|---|---|---|
| `tests/common/replay.rs:23:5` | `replace num -> f64 with 0.0` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:23:5` | `replace num -> f64 with -1.0` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:29:5` | `replace opt -> Option<f64> with None` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:23:5` | `replace num -> f64 with 1.0` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:29:5` | `replace opt -> Option<f64> with Some(0.0)` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:29:5` | `replace opt -> Option<f64> with Some(1.0)` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:29:5` | `replace opt -> Option<f64> with Some(-1.0)` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:29:12` | `replace != with == in opt` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:33:5` | `replace list -> Vec<f64> with vec![]` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:33:5` | `replace list -> Vec<f64> with vec![0.0]` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:33:5` | `replace list -> Vec<f64> with vec![1.0]` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:33:5` | `replace list -> Vec<f64> with vec![-1.0]` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:33:14` | `replace == with != in list` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:41:5` | `replace file_of -> String with String::new()` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:41:5` | `replace file_of -> String with "xyzzy".into()` | The selected C package does not call this shared replay helper; equivalence is not established. |
| `tests/common/replay.rs:41:27` | `replace == with != in file_of` | The selected C package does not call this shared replay helper; equivalence is not established. |

## Validation

`XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh` exited 0 and
ended with `GATE GREEN`. The first run stopped because staticcheck attempted
cache writes outside the writable checkout; the retry changed only its cache
location. Workspace tests passed. No production code or tests were changed.
