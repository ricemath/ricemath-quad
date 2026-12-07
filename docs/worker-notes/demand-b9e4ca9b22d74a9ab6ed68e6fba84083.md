# demand-b9e4ca9b worker notes

Plan: check which lint sites remain in the 5 files (replay, threads, adaptive_simpson, validation_report, catalog_results),
fix the remaining ones without changing arithmetic, lower tools/lint/baseline.txt, run gate.
Previous attempt commits (a08597f9) may have done most of the work; verify first.
- 2026-12-07T19:44:04Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: README.md, capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-b9e4ca9b22d74a9ab6ed68e6fba84083.md, examples/validation_report.rs, tests/features/project_progress.feature, wasm/examples/catalog_results.rs.
- 2026-12-07T19:47:05Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: README.md, capi/src/catalog.rs, capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-b9e4ca9b22d74a9ab6ed68e6fba84083.md, examples/validation_report.rs, tests/common/catalog.rs, tests/common/replay.rs, tests/features/project_progress.feature, tools/lint/baseline.txt, wasm/examples/catalog_results.rs.
- gate failed: mutants_4_catalog unreachable_pub (from prior attempt) + unfulfilled expects in capi/src/catalog.rs; swapped to unreachable_pub, baseline 4->3; rerun gate
- 2026-12-07T19:48:35Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: README.md, capi/src/catalog.rs, capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-b9e4ca9b22d74a9ab6ed68e6fba84083.md, examples/validation_report.rs, tests/common/catalog.rs, tests/common/replay.rs, tests/features/project_progress.feature, tools/lint/baseline.txt, wasm/examples/catalog_results.rs.
