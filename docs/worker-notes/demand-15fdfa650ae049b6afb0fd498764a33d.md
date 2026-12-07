# demand-15fdfa650ae049b6afb0fd498764a33d
Task: QUAD-REFACTORY-9 clear lint v1 findings in replay.rs, threads.rs, validation_report.rs, catalog_results.rs, adaptive_simpson.rs.
Plan: list #[expect] sites and baseline counts, fix in code without changing arithmetic, remove expects, lower tools/lint/baseline.txt, run gate.
- threads.rs: removed crate expect; fixed casts via from_ne_bytes, &raw borrows, split unsafe block. Next replay.rs.
- replay.rs, validation_report.rs, adaptive_simpson.rs edited; running clippy; catalog_results next.
- catalog_results.rs: Fallible results + writeln; clippy clean. Comparing outputs old vs new.
- baseline lowered by 25; mod common expects remain (tests/common out of scope). Running gate.
- 2026-12-07T18:17:12Z launcher: no commit for 60 s; 247 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-15fdfa650ae049b6afb0fd498764a33d.md, examples/validation_report.rs, tests/adaptive_simpson.rs, tools/lint/baseline.txt, wasm/examples/catalog_results.rs.
- 2026-12-07T18:18:13Z launcher: no commit for 60 s; 307 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-15fdfa650ae049b6afb0fd498764a33d.md, examples/validation_report.rs, tests/adaptive_simpson.rs, tools/lint/baseline.txt, wasm/examples/catalog_results.rs.
- 2026-12-07T18:19:13Z launcher: no commit for 60 s; 367 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-15fdfa650ae049b6afb0fd498764a33d.md, examples/validation_report.rs, tests/adaptive_simpson.rs, tools/lint/baseline.txt, wasm/examples/catalog_results.rs.
- 2026-12-07T18:20:14Z launcher: no commit for 60 s; 428 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-15fdfa650ae049b6afb0fd498764a33d.md, examples/validation_report.rs, tests/adaptive_simpson.rs, tools/lint/baseline.txt, wasm/examples/catalog_results.rs.
- 2026-12-07T18:21:14Z launcher: no commit for 60 s; 488 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-15fdfa650ae049b6afb0fd498764a33d.md, examples/validation_report.rs, tests/adaptive_simpson.rs, tools/lint/baseline.txt, wasm/examples/catalog_results.rs.
