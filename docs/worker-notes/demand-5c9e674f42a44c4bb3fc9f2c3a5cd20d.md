Resume: prior snapshots hold harness + cfg(test) tests. Plan: run capi focused tests, mutants sweep if available, finalize docs/mutants/capi-5-replay.md counts, run gate.
- 2026-12-05T02:12:15Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-5c9e674f42a44c4bb3fc9f2c3a5cd20d.md, tests/common/replay.rs.
- 2026-12-05T02:13:16Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/worker-notes/demand-5c9e674f42a44c4bb3fc9f2c3a5cd20d.md, tests/common/replay.rs.
- 2026-12-05T02:14:17Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: docs/worker-notes/demand-5c9e674f42a44c4bb3fc9f2c3a5cd20d.md, tests/common/replay.rs.
- 2026-12-05T02:15:17Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: docs/worker-notes/demand-5c9e674f42a44c4bb3fc9f2c3a5cd20d.md, tests/common/replay.rs.
Fixed clippy redundant closure in cfg(test) of tests/common/replay.rs; 17 capi tests pass; gate GREEN. cargo-mutants needs approval here so final sweep not run. Done.
