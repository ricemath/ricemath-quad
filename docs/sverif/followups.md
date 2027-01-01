KEY_TAIL: SVERIF-FIX-R4-1-INFINITE-RANGE-SCIPY-ROUTES
DISPOSITION: repaired
PROOF: `python3 -I tools/sverif/fresh_points.py --require-oracles` exits 0 with SciPy 1.16.3 and mpmath 1.3.0. `tests/sverif.rs::fresh_route_coverage_is_complete` requires X for every fresh infinite-range and tanh_sinh row; `fresh_f64` and `fresh_f32` replay O and X at unchanged tolerances. X uses SciPy quad for qagi and SciPy tanhsinh for the three double exponential rules; cusps are split and square-root endpoint distances are translated before rounding.
TITLE: Add SciPy X values for qagi, exp_sinh and sinh_sinh fresh rows
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the D2.5, D2.7 and D2.8 part of F3, and the D2.6 tanhsinh part. No ignored test is turned on; the row adds checks. Write a SciPy X value (integrate.quad on the infinite range, and integrate.tanhsinh where SciPy has it) for the fresh qagi, exp_sinh and sinh_sinh rows, and a tanhsinh X value for the tanh_sinh rows; add asymmetric whole-line and left and right half-line rows with nonzero bounds. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given mpmath and SciPy in the permitted interpreter, when `fresh_points.py --require-oracles` runs, then it exits 0 and no qagi, exp_sinh, sinh_sinh or tanh_sinh row has upstream `-`.
2. Given the new rows, when `cargo test --offline --test sverif` runs, then each f32 and f64 result is within the unchanged route tolerance of the O and X values.
3. Given D2.5 to D2.8, when docs/sverif/report.md is read, then each is yes with the test name, or SKIPPED with a reason.
KEY_TAIL: SVERIF-FIX-R4-2-QAG-QAGS-PAIR-REGIMES
DISPOSITION: repaired
PROOF: `tests/sverif.rs::fresh_route_coverage_is_complete` requires peak, cusp and exp for all six qag pairs in both precisions. `fresh_f64` and `fresh_f32` pass O/X, including qags endpoint-singular inputs. `qag_largest_error_trace_f64` and `qag_largest_error_trace_f32` compare each new callback block with the previous largest-error segment, using increasing evaluation budgets.
TITLE: Run difficult fresh regimes through qag with every pair
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the D2.3 and D2.4 part of F3. No ignored test is turned on; the row adds checks. Run the fresh peak, cusp and exp regimes through qag with each of the six pairs, add a qags endpoint-singular row family with mpmath O and SciPy quad X, and record the bisection order (the largest-error interval is split first) by a callback trace. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given fresh peak, cusp and exp inputs, when `cargo test --offline --test sverif` runs, then qag with each of the six pairs meets the O and X route tolerances in f32 and f64.
2. Given a qag callback trace, when the test runs, then each new pair of evaluations lies in the interval with the largest error before the split.
3. Given fresh endpoint-singular inputs, when the test runs, then qags meets the O and X route tolerances.
4. Given D2.3 and D2.4, when docs/sverif/report.md is read, then each is yes with the test name, or SKIPPED with a reason.
KEY_TAIL: SVERIF-FIX-R4-3-SAMPLED-EPSILON-QAGP-X
DISPOSITION: repaired
PROOF: `fresh_route_coverage_is_complete`, `fresh_f64` and `fresh_f32` pass with SciPy X for all sampled rows, Shanks X for all epsilon rows, and qagp SciPy quad with limit=50. The generated zero_long family pushes 80 terms in each precision; epsilon_boundary checks capacity at every push and fresh compares the final value with O/X.
TITLE: Complete route X for sampled, epsilon table and qagp rows
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the D2.11 to D2.14 part of F3. No ignored test is turned on; the row adds checks. Write SciPy trapezoid and simpson X values for the linear sampled rows, mpmath.shanks X values for the linear epsilon_table rows, a fresh sequence longer than 50 terms that makes the table compact, and SciPy quad X with points and limit=50 for the qagp rows. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given mpmath and SciPy, when `fresh_points.py --require-oracles` runs, then no trapezoid, trapezoid_x, simpson, epsilon_table or qagp row has upstream `-`.
2. Given a fresh sequence of more than 50 terms, when `cargo test --offline --test sverif` runs, then the epsilon table result is within the sequence O and X tolerances in f32 and f64.
3. Given the qagp rows, when the test runs, then each result is within the route tolerance of SciPy quad with limit=50.
4. Given D2.11 to D2.14, when docs/sverif/report.md is read, then each is yes with the test name, or SKIPPED with a reason.
KEY_TAIL: SVERIF-FIX-R4-4-LITERAL-TOLERANCE-ALLOWANCES
DISPOSITION: repaired
PROOF: `mw-test --full tests/tanh_sinh.rs tests/qag.rs tests/mutants_tanh_sinh.rs tests/mutants_6_tanh_sinh_src_mod.rs tests/mutants_other_rules.rs` exits 0. The audit entries now use route tolerance, sampled/rule operation bounds, geometric-sequence bounds, or error-estimate honesty. No original comparison was widened. For an exhausted Simpson budget the value comparison now uses R6 (reported error plus roundoff), rather than an unexplained decimal.
TITLE: Replace literal test allowances with route formula bounds
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the D7.3 part of F3. No ignored test is turned on. Replace the 16 literal or wider allowances of the D7.3 audit table with the bound of their route formula (R1 to R7 of docs/sverif/report.md). Files it may change: tests/tanh_sinh.rs, tests/qag.rs, tests/mutants_tanh_sinh.rs, tests/mutants_6_tanh_sinh_src_mod.rs, tests/mutants_other_rules.rs, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each allowance marked follow-up in the D7.3 audit table, when the test file is read, then the allowance is computed from its route formula and is not wider.
2. Given the changed tests, when `cargo test --offline` runs for each changed test target, then all pass.
3. Given D7.3, when docs/sverif/report.md is read, then it is yes with the audit table, or SKIPPED with a reason.
KEY_TAIL: SVERIF-FIX-R4-5-PINNED-SOURCE-RUN
DISPOSITION: repaired (blocker documented; source verification remains open)
BLOCKER: D1.10 cannot be closed in this offline checkout: the NOTICE-pinned QUADPACK source files have not been supplied. D1.11 also requires the pinned SciPy export inventory/source comparison, beyond numerical calls to installed SciPy. No page is fetched. Supply the NOTICE-pinned sources to `fresh_points.py --upstream-src <dir> --require-oracles`, replay source_rule_tables_f64/f32 and source_declarations_map_or_skipped, and inspect the pinned SciPy exports before closing these statements. A pass with no source rows is not source-comparison proof.
TITLE: Run the pinned QUADPACK source comparison with supplied sources
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the D1.10 and D1.11 part of F3. No ignored test is turned on. The owner supplies the pinned QUADPACK files named in NOTICE; no download in the row. Run `fresh_points.py --upstream-src <dir> --require-oracles`, commit the source rows, and for D1.11 enumerate the public names of the installed SciPy integrate module against the D1.11 mapping. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the pinned sources, when `fresh_points.py --upstream-src <dir> --require-oracles` runs, then it exits 0 and the TSV has source_decl and source_gk rows.
2. Given the source rows, when `cargo test --offline --test sverif` runs, then source_rule_tables_f64/f32 and source_declarations_map_or_skipped pass with rows compared.
3. Given the installed SciPy, when the export check runs, then each D1.11 name is mapped or listed as excluded.
4. Given D1.10 and D1.11, when docs/sverif/report.md is read, then each is yes with the test name, or SKIPPED with a reason.

Current disposition of the independent findings

F1: repaired on the base; `tests/sverif.rs::large_finite_midpoint` passes with no ignore.
F2: repaired on the base; `tests/sverif.rs::documented_current_inventory` and the existing public-item documentation examples prove the documented inventory and precision convention.
F3: repaired for R4-1 through R4-4; R4-5 remains open for the supplied-source reasons above. Historical SKIPPED statements in dod.md describe the original independent review inputs, not new passes. MSRV and unavailable platform/tool comparisons are not established by these focused checks; full-gate validation belongs to the factory. No external source or mutation run is claimed.
F4: repaired on the base; the report names cgo TestForcedStatuses/TestTypedCallbackPayloads, tools/wasm-replay/forced.mjs, python/tests/test_library_missing.py and python/pyo3/tests/test_forced.py. Binding implementations were not changed by this repair.

Regression proof: `tests/sverif.rs::open_findings_have_dispositions` rejects a follow-up without a repaired disposition and proof or a blocker. Repository-document checks read at runtime and print one SKIPPED line if their containing folder is absent from a packaged crate. The fresh TSV is read at runtime as well.

Author post-check: repaired optional-import typing in `tools/sverif/fresh_points.py`.
Proof: `pyright tools/sverif/fresh_points.py` reports zero errors and warnings;
`ruff check --no-cache --config tools/lint/ruff.toml tools/sverif/fresh_points.py`
passes, and `mw-test --full tests/sverif.rs` passes all 55 tests with none ignored.
The helpers check unavailable NumPy/SciPy and mpmath dependencies locally, and
callbacks retain checked module bindings. No oracle formula or tolerance changes.
The full gate remains for the factory, as required by this attempt's session rules.
