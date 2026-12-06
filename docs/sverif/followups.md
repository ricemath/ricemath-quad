KEY_TAIL: SVERIF-FIX-1-FINITE-MIDPOINT
TITLE: Keep Gauss rule nodes within large finite intervals
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F1 in src/gauss.rs and shared rule midpoint arithmetic where the same defect is reproduced; allowed files src/gauss.rs, src/kronrod.rs, tests/sverif.rs, tests/gauss_legendre.rs, tests/kronrod.rs and their spec files. Enable tests/sverif.rs::large_finite_midpoint. Preserve required QUADPACK operation ordering for ordinary inputs and existing fixture bits; do not change generated values or widen tolerances. No Petri changes, whole-board reads or tests over one minute.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the large finite interval in tests/sverif.rs::large_finite_midpoint, when the enabled test runs, then it returns the analytic finite integral and every sampled argument is inside the interval.
2. Given f32 and f64 large and reversed intervals, when tests/gauss_legendre.rs and tests/kronrod.rs run, then values and orientation match independent closed forms with the existing rule allowances.
3. Given ordinary fixture inputs, when the project gate runs, then every existing rule and binding replay remains green within one minute per new test.

KEY_TAIL: SVERIF-FIX-2-PRECISION-DOCS
TITLE: State arithmetic precision and current release scope
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F2 in public docs in src/*.rs, spec/*.yaml, PLAN.md and binding docs/stubs; allowed tests tests/doc_examples.rs and tests/sverif.rs. Clarify units, honest citations and caller-type arithmetic versus published coefficient rounding. Reconcile implemented qagp and Python with release scope without changing behavior. No ignored tests to enable. No Petri changes, whole-board reads or tests over one minute.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given public function docs, when tests/doc_examples.rs and the doc checker run, then units/ranges and the f32 convention are explicit and examples compile.
2. Given PLAN.md Scope, when tests/sverif.rs checks the documented function inventory, then present qagp/Python surfaces are classified consistently with their implemented specifications.

KEY_TAIL: SVERIF-FIX-3-INDEPENDENT-COVERAGE
TITLE: Complete skipped oracle and binding status checks
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F3 and F4 using tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, binding tests under capi/tests/, tools/wasm-replay/, go/, python/tests/, python/pyo3/tests/ and docs/sverif/report.md. No ignored tests to enable. Obtain permitted pinned local sources and mpmath, compute fresh weighted sums and upstream values, extend singular/regime/error matrices and independent cgo O/X assertions. Split dependent continuations before writing exceeds 40 minutes. Limits: tests only. No implementation or fixture changes, Petri changes, whole-board reads or new tests over one minute.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given permitted oracle packages and upstream sources, when fresh_points.py and tests/sverif.rs run, then every routine has fresh typed interior/end/regime inputs and independent O/X evidence at unchanged route tolerances.
2. Given present binding surfaces, when their replay tests run, then forced nonconverged statuses and both precision error payloads preserve all fields, including the cgo f32 callback path.
3. Given cgo rule/sample/sequence rows, when go/cgo/quadcgo_test.go runs, then independent O/X references are asserted in addition to parity with Go.
4. Given remaining SKIPPED statement IDs in docs/sverif/report.md, when their named checks run, then each has observed evidence or an explicit remaining source/tool reason, with no claim of exhaustive verification from coverage alone.
