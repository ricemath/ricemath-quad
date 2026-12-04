Implement the two QAGP C exports using the existing C boundary conventions.
Add unit and fixture replay coverage first, then header, link, smoke, and API documentation updates.
Verify focused C API tests and the declared project gate; preserve the existing error model and fixture sources.
Read the plan, provenance, QAGP core and current ABI helpers; next add macro-based contract and replay tests before exports.
Added precision-shared contract tests, fixture replay and C smoke coverage; running the expected missing-export failure before implementing the macro.
Confirmed tests fail on missing QAGP symbols, then added the shared export macro and C declarations/docs/link entries; focused C API tests pass, including 26 QAGP fixture rows. Full gate is running.
The first gate caught the replay helper exceeding the 80-line lint limit. Moved its context and callback to module scope; the rerun passes clippy and the unchanged lint baseline, and is running workspace checks.
C99/C11/C++11 header checks, 38-symbol link check, 169-check C smoke, and Rust/WASM checks passed. Gate stopped on a read-only staticcheck cache; rerun with XDG_CACHE_HOME in writable /tmp.
The writable cache resolves staticcheck; Go static analysis reports zero issues. The gate has passed all C checks again and is finishing Go race tests and the remaining binding checks.
Go race tests and cross builds pass, and ctypes tests pass (36 tests). The gate is building and checking the existing pyo3 binding before its final Perl checks.
Finished: focused C API tests pass and the full gate exits 0 with final line GATE GREEN using the writable XDG cache. Existing Perl dependency/tool skips remain; implementation, tests, declarations, link/smoke checks and docs are complete.
