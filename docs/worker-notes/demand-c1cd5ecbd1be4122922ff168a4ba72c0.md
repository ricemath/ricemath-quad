Reproduce sampled_rules_exact with 200000 cases and capture the exact failing input.
Add a normal-suite regression, then fix the smallest demonstrated cause.
Restore the original case count and seeds; preserve fixture and generated files.
Run focused Rust tests and the declared tools/gate.sh gate.
Raised CASES temporarily and added bit-level failure diagnostics; focused reproduction is running. CodeGraph has no indexed Rust symbols, so inspected the named files directly.
Captured case 7160 as exact float bits and confirmed its new regression fails before the fix. Rational arithmetic shows zero Simpson accumulation error; rounded sampling and the analytic reference contribute the discrepancy. Adding a coefficient-based rounding allowance only to the polynomial comparison.
All three sampled tests pass at 200000 cases (1.81 seconds). Restored CASES=2000 with original seeds, formatted the regression, and started tools/gate.sh; library and fixture files remain unchanged.
Gate passed fixture integrity, specification checks, formatting, Clippy, and language lint checks; workspace test compilation is still running. Regression also covers reversed spacing and f32.
First gate reached Go staticcheck after Rust, no_std, ARM emulation, C, and WebAssembly checks passed; staticcheck failed writing its default cache on a read-only filesystem. Rerunning the unchanged gate with XDG_CACHE_HOME inside target/.
Writable cache resolved staticcheck; Go static analysis reports zero issues. The repeated gate has passed Rust, C, ARM, and WebAssembly checks and is now running Go race tests and remaining checks.
Go race tests and all cross builds passed; Python ctypes checks passed all 36 tests. The gate is compiling and checking the pyo3 binding package.
Gate stopped at eight pyo3 batch tests: empty Python buffers report insufficient alignment for f32/f64; 48 pyo3 tests passed. No binding or production code changed in this task. Recording this unrelated gate blocker rather than changing binding behavior outside the property fix.
Final: property correction and exact-bit regression are complete; 200000-case sampled tests pass, normal count and seeds are restored, and no production code changed. Full gate remains blocked by eight unrelated pyo3 empty-buffer alignment failures and did not print GATE GREEN.
