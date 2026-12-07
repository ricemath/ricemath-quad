KEY_TAIL: SVERIF-FIX-R2-1-SCIPY-ORACLE-ROUTES
TITLE: Add SciPy and upstream oracle routes to fresh points
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F3 (statements still SKIPPED in docs/sverif/report.md). No ignored test is turned on; the row adds checks. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given scipy and mpmath in the permitted interpreter, when `fresh_points.py --require-oracles` runs, then it exits 0 and writes the TSV.
2. Given the new rows, when `cargo test --offline --test sverif` runs, then each routine has SciPy or mpmath O/X evidence at unchanged route tolerances.
3. Given the SKIPPED ids of F3, when the report is read, then each is yes or SKIPPED with a reason.
KEY_TAIL: SVERIF-FIX-R2-2-BINDING-FORCED-STATUS
TITLE: Force each nonconverged status in wasm and pyo3 tests
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F4 (D5.6, D5.16, D5.13) with forced-status tests for the wasm and pyo3 bindings and a LibraryNotFoundError test. Files it may change: tools/wasm-replay/, capi/tests/, python/tests/, python/pyo3/tests/, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given forced budget, roundoff, workspace, small-interval, level and divergent cases, when the wasm replay runs, then each status is returned in both precisions with every field kept.
2. Given the same cases, when the pyo3 tests run, then each status is returned through computing calls.
3. Given a missing library, when the ctypes tests run, then LibraryNotFoundError is raised.
