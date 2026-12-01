Plan: resolve merge conflict markers in src/batch.rs (merge of origin/dev-002), keep both sides' intent.
Also check capi/tests/smoke.c and tools/lint/baseline.txt for conflicts (task lists them); run gate/tests after.
Done: src/batch.rs batch_kernel doc: kept HEAD assertion (scalar | x86-64-v3 avx2) plus the `use` line from dev-002; prose updated to match.
No other conflict markers in the tree (smoke.c and baseline.txt are clean). `cargo test` passes (unit, integration, doctests).
tools/gate.sh needs approval here, so it was not run; the launcher gate must confirm GATE GREEN.
