Verification of release 0.1, 2026-12-06, base fb81cfcca1b3f4576211693a51ddf517047dd5b1. Crate grade C (lowest finding). Grouped IDs share the stated conclusion and evidence; SKIPPED means the entire requirement was not established, even where partial evidence passes. Frozen binding scope is the declarations present on this base; no missing future binding function is alleged.

| Statement IDs | Result | Evidence |
|---|---|---|
| D1.1, D1.2 | yes | fresh_f32/f64 compile all 27 GL orders and all six pairs; src/gauss.rs and kronrod.rs. |
| D1.3, D1.4, D1.5, D1.6, D1.7 | yes | tests/sverif.rs fresh_f32/f64 compile and call each signature; workspace capacities additionally in tests/edge_inputs.rs. |
| D1.8, D1.9 | yes | src/lib.rs:72-89; Float seal in src/float.rs; Options non_exhaustive and Error payload declarations. |
| D1.10, D1.11 | SKIPPED | F3: documented source mapping agrees with PROVENANCE/specs; pinned upstream source comparison unavailable. |
| D1.12, D1.13 | yes | PLAN.md Scope explicitly lists later families; classification discrepancy recorded as F2.; qags::qagp compiles in fresh tests; C smoke/link and replay include qagp. F2 records stale PLAN classification. |
| D1.14 | yes | rg todo!|unimplemented!|panic! src finds only gauss.rs:117 and kronrod.rs:361 test callbacks; all 15 specs implemented. |
| D1.15 | yes | Cargo.toml only libm, default std, publish=false; core arrays and Float/libm; default unsafe prohibition src/lib.rs:37. Gate checks no_std. |
| D2.1, D2.2 | SKIPPED | F3: existing tests/gauss_legendre.rs and kronrod.rs replay independent weighted sums; fresh actual-node sums/source error-order check unavailable. |
| D2.3, D2.4, D2.5, D2.6, D2.7, D2.8 | SKIPPED | F3: fresh linear, translated half-line and shifted whole-line closed forms pass; fresh mpmath/SciPy singular/peak comparisons unavailable. |
| D2.9, D2.10 | SKIPPED | F3: finite linear cases pass; full acceptance-transition oracle checks unavailable. Fixed table/stack sizes visible in src/romberg.rs and adaptive_simpson.rs. |
| D2.11, D2.12 | SKIPPED | F3: fresh linear n=2,3,4 pass; sampled_validation replays O/X/P; fresh nonuniform/quadratic/cubic SciPy comparisons unavailable. |
| D2.13, D2.14 | SKIPPED | F3: fresh geometric limits and qagp smooth pieces pass; fresh alternating/discontinuous upstream comparisons unavailable. |
| D2.15 | yes | 60-digit Decimal closed forms on exact dyadic inputs; TSV tol uses route formula, stricter fixed-rule bound and sampled k*eps*l1; no difficult-case widening. |
| D3.1, D3.2, D3.6 | yes | tests/edge_inputs.rs edges cases 0/1; tests/qagp.rs input_and_budget_contracts; fresh half-lines and whole line compile/run.; tests/edge_inputs.rs InvalidInput/NonFiniteValue checks; later_nonfinite_callback_payload inspects sampled x and infinity value. |
| D3.3 | yes | F1 closed in recheck 1: large_finite_midpoint is no longer ignored and passes. |
| D3.4 | SKIPPED | F3: options validation and invalid cases exist; exhaustive adjacent representable threshold coverage not established. |
| D3.5 | yes | tests/sverif.rs deep_payloads_f64/f32: for all 11 callback routines, +inf, -inf and NaN at the last, a late and the middle call of a deep run (sqrt end point; slow-decay tail), and at the first call within the deep end-point region (adaptive) or beyond x = 1000 (qagi, exp_sinh, sinh_sinh), keep the exact callback coordinate and value; first and third calls in edges case 2 and later_payloads_f64/f32. |
| D3.7, D3.8 | yes | tests/edge_inputs.rs capacity/budget cases; tests/qagp.rs input_and_budget_contracts; routine replay counts actual callbacks. |
| D3.9 | yes | src/gauss.rs errors test; capi/tests/smoke.c invalid pair/order; wasm smoke invalid input checks. |
| D3.10, D3.11 | SKIPPED | F3: existing rule and adaptive status tests are evidence, but fresh source-guard/transition-complete coverage was not established. |
| D3.12, D3.13 | SKIPPED | F3: existing tail and exhaustion tests exist; fresh endpoint/tail and forced storage-exhaustion matrix not completed. |
| D3.14 | yes | sampled_validation::input_rules_f32/f64 plus O/X/P sample replay exercise sizes, spacing and invalid shapes. |
| D3.15 | yes | tests/sverif.rs epsilon_zero_denominator_f64/f32: fresh `epsilon_table:zero_*` rows from tools/sverif/fresh_points.py (a constant sequence and two exact geometric sequences whose epsilon-table differences become zero); O = exact limit, X = mpmath.shanks on the same float terms; the constant row asserts the dqelg result p and the alternating abserr (5*eps*\|p\| on convergence, T::MAX when n < 3). |
| D3.16 | yes | tests/sverif.rs epsilon_precision_loss_f64/f32: fresh `epsilon_table:precision_*` rows with term differences of 1 to 4 ulp and sequences that cross the eps*\|e\| limit; result within the row O and X (mpmath.shanks) tolerances; abserr never negative or NaN, T::MAX for the first two terms. |
| D3.17 | yes | tests/qagp.rs oracle_routes and input_and_budget_contracts; fresh qagp pieces for both types. |
| D4.1, D4.2, D4.3 | yes | tests/common/replay.rs fixed-rule bit reversal, routine reversed bounds and smooth split assertions; tests/properties.rs reversal/additivity. |
| D4.4, D4.5, D4.6, D4.7 | yes | Common replay check_run and replay_routine assert counts/budget/honesty; qag/qags/qagi tests and qagp replay assert evaluation contracts. |
| D4.8, D4.9 | yes | tests/gauss_legendre.rs exact_for_polynomials_up_to_degree_2n_minus_1 / not_exact_for_degree_2n; tests/kronrod.rs polynomial exactness; common est_ok checks. |
| D4.10, D4.11, D4.12 | yes | sampled O/X/P replay and input rules; tests/extrapolation.rs first_two_results_have_unknown_error and long_sequence_stays_bounded. |
| D4.13, D4.14 | yes | tests/sverif.rs property_matrix_f64/f32: for all 11 callback routines, reflection symmetry, translation, value scaling, variable scaling, positivity and a unit-density normalization hold within 4 times the fresh route tolerance plus the reported error estimates; linearity/additivity in properties.rs. |
| D5.1, D5.2, D5.3 | yes | capi/tests/link.c and smoke.c enumerate computing functions including qagp, f32, helpers, layout and constants; replay.rs compares core bits.; C smoke checks kinds/null/detail clearing and preservation; C replay error decoding and threads.rs isolation. |
| D5.4 | yes | Revision 1: cgo TestForcedStatuses forces all six nonconverged statuses through C computing calls in both precisions and compares every returned Integral field with the C bridge. This covers the status set, not every function/status combination. |
| D5.5 | yes | tools/wasm-replay/check-types.mjs compares JS/d.ts; smoke.mjs calls every declared routine and precision; replay.mjs compares fixture bits. |
| D5.6 | yes | F4 closed in recheck 2: tools/wasm-replay/forced.mjs (run by tools/gate.sh) forces all six nonconverged statuses in f64 and f32 and checks every Integral field and the callback count. |
| D5.7, D5.8, D5.9, D5.10 | yes | Go tests cover functions, metadata/options/workspace/epsilon accessors, errors.As/Is, and statuses; base surface excludes qagp.; go/cgo/quadcgo.go scalar/F32 declarations and quadcgo_test.go TestAgreement dispatch all declared routines. |
| D5.11 | yes | Revision 1: TestTypedCallbackPayloads verifies f32/f64 invalid reasons, later callback coordinates and NaN/signed-infinity values, panic propagation and recovery; TestForcedStatuses verifies all six statuses and all Integral fields in both precisions. |
| D5.12, D5.14, D5.15 | yes | python/ricemath_quad/__init__.py __all__; tests/test_rules.py and test_sampled.py cover declared numerical functions in both precisions.; pyo3 registration in src/lib.rs agrees with stubs; test_rules/sample/batch/replay exercise scalar and batch declarations. |
| D5.13 | yes | Recheck 2: python/tests/test_library_missing.py::test_missing_library_raises (run by tools/gate.sh) raises LibraryNotFoundError for a missing library. |
| D5.16 | yes | F4 closed in recheck 2: python/pyo3/tests/test_forced.py (run by tools/gate.sh) forces all six nonconverged statuses through computing calls in both precisions. |
| D5.17 | yes | Revision 1: cgo TestAgreement asserts independent fixture O weighted sums for rules, O/X for samples and O/mpmath-shanks X for sequences, in addition to Go parity, with unchanged f64 route tolerances. Fixed-rule fixtures contain O only; no extra upstream X comparison is claimed. |
| D6.1, D6.3 | yes | F2 closed in recheck 1 (fix row QUAD-SVERIF-FIX-2-PRECISION-DOCS merged; documented_current_inventory passes). Earlier finding: check_fn_docs.py passes structural sections, but qagp Usage lacks units and gauss_legendre docs only say f32/f64 accepted, not caller-type arithmetic. |
| D6.2 | yes | tests/doc_examples.rs `one_example_per_public_item_and_precision` plus `item_examples_f64::example_*` and `item_examples_f32::example_*`: 33 public items, one example each in f64 and f32 (84 tests pass). |
| D6.4 | yes | Routine Usage/Errors docs state finite/infinite domains, reversal, options, workspace and status obligations; qagp missing units tracked F2. |
| D6.5 | yes | F2 closed in recheck 1 (documented_current_inventory passes). Earlier finding: PLAN.md Scope still puts implemented qagp and the present Python package in Later, not in 0.1. |
| D7.1 | yes | tools/check_fixtures.py passes; generator sources imported conditionally, never modified; new TSV comes only from fresh_points.py. |
| D7.2 | yes | Spec-named tests call shared replay O/X/P assertions; qagp uses its independent tests/data route checks; generator-level table comparison is not an extra runtime X call. |
| D7.3 | SKIPPED | Audit done (table "D7.3 allowance audit" below): every allowance is named with its route formula. Reason for SKIPPED: 16 literal allowances in tests/mutants_6_tanh_sinh_src_mod.rs, tests/mutants_other_rules.rs, tests/mutants_tanh_sinh.rs, tests/qag.rs and tests/tanh_sinh.rs are not derived from a route formula or are wider than it; those files are outside the file set of this row, so a follow-up row must tighten them. |
| D7.4 | yes | Ignored witness names F1; every incomplete check is explicitly SKIPPED/F3. Installed platform checks are exercised by gate, MSRV not claimed. |
| D7.5 | yes | `fresh_points.py --require-oracles` (mpmath 1.3.0, scipy 1.16.3) writes an mpmath column (route O: 60-digit mpmath.quad of the integrand, or the exact rule sum in mpmath) for all 370 fresh rows; it equals the Decimal closed form on every row. tests/sverif.rs `fresh_f64`, `fresh_f32` check the typed result against it at the unchanged row tol; `every_fresh_row_has_mpmath_oracle` checks each row has the value. |
| D7.6 | yes | TMPDIR and XDG_CACHE_HOME set to target/sverif-tmp and target/sverif-cache; nice -n 10 bash tools/gate.sh exited 0; final line GATE GREEN. |

### D7.3 allowance audit

Route formulas: R1 = replay rule allowance k eps resabs, k = pow2ceil(2(points+4)) (tests/common/replay.rs); R2 = integrator result |x - o| <= tol and abserr <= 2 options.tolerance(value) (replay.rs:525); R3 = route X |x - X| <= tol + |X - o|; R4 = caller tolerance options.tolerance(exact); R5 = sampled exact sum (2n+8) eps |I| or pow2ceil bound; R6 = estimate bound |x - o| <= abserr; R7 = rounding bound c eps |I| for c floating steps.

| Allowance (file:line) | Route formula | Wider? |
|---|---|---|
| tests/common/replay.rs:265-372, 524-527, 610, 681-683, 726, 764, 814, 1602-1627 | R1, R2, R3, R5, R6 (the definitions) | no |
| tests/common/catalog.rs:961, tests/catalog.rs:44, 54 | catalog row tol (R1/R2) | no |
| tests/gauss_legendre.rs:42-44, 70-86 | R1 (4n+2k+16 eps, pow2ceil) | no |
| tests/properties.rs:42-47, 244-254, 308-344, 370 | R1, R5, R7 (64 eps c/(1-r) geometric) | no |
| tests/kronrod.rs:53 | R1 lower bound (50 eps resabs roundoff floor) | no |
| tests/extrapolation.rs:81, 132 | R7 (1 eps, 32 eps) | no |
| tests/exp_sinh.rs:61, tests/sinh_sinh.rs:39, tests/qagi.rs:106, tests/mutants_tanh_sinh.rs:122 | R4 | no |
| tests/qagp.rs:59-61, 72 | R2, R3, R4 | no |
| tests/mutants_5_qags.rs:65, tests/mutants_qag_qagi.rs:118 | R6 | no |
| tests/mutants_qags.rs:66 | R6 plus R7 64 eps l1 | no |
| tests/mutants_other_rules.rs:101, 179 | R7 (40 eps exact, 8 eps large) | no |
| tests/sverif.rs:54, 62, 65 | R2, R3 | no |
| tests/sverif.rs:71, 74 | R7 2 eps (two O routes, 17-digit rounding); R3 form for mpmath | no |
| tests/sverif.rs:213 | R7 64 eps | no |
| tests/doc_examples.rs `near` and `example_*` | R4, R1 (16 eps), R7 | no |
| tests/tanh_sinh.rs:143 | 4 options.tolerance(exact); R2 gives 2 | yes, follow-up |
| tests/tanh_sinh.rs:82 | literal 1e-7 with default options (R4 = 1.49e-8) | yes, follow-up |
| tests/mutants_tanh_sinh.rs:121 | literal 1e-10 (equals epsrel; R4) | literal, follow-up |
| tests/qag.rs:173 | literal 1e-14 (R1 for x^2 is about 3.6e-15) | yes, follow-up |
| tests/mutants_6_tanh_sinh_src_mod.rs:93, 113, 147, 149, 158, 161, 191 | literals 1e-12, 1e-8, 1e-14 not tied to R4 | literal, follow-up |
| tests/mutants_other_rules.rs:33, 46, 55, 90, 93, 227 | literals 0.01, 1e-15, 1e-12, 1e-13, 1e-16 | literal, follow-up |

F1 — C — D3.3: gauss_legendre uses 0.5*(a+b). With a=0.75*MAX, b=0.875*MAX, n=1, f(x)=x/MAX, the exact integral is (b-a)*0.8125 (elementary antiderivative x²/(2*MAX), read: none). Both bounds and the integral are finite; the sampled argument is infinity. tests/sverif.rs::large_finite_midpoint is ignored with this finding. No implementation fix made.
Evidence command: `cargo test --offline --test sverif -- --ignored` (also --locked -j 2): `running 1 test; test large_finite_midpoint ... FAILED; Error: NonFiniteValue { x: inf, value: inf }; test result: FAILED. 0 passed; 1 failed; 0 ignored; 27 filtered out; finished in 0.00s`; exit 101.
F2 — B — D6.1/D6.3/D6.5: documentation gaps, proved by src/qags.rs qagp Usage (no coordinate/integral units), src/gauss.rs Usage (acceptance of f32, no arithmetic convention) and PLAN.md Later paragraph (qagp/Python). Structural doc lint exit 0 does not prove these stronger statements.
F3 — B — all SKIPPED rows above, grouped here: mpmath/scipy absent in active Python and searched local package locations; target/sverif-venv created with system packages, no local wheels found. Network forbidden, so no download attempted. SKIPPED: mpmath quadrature, pinned netlib source/order audit, fresh SciPy X, singular/range/regime matrices, MSRV 1.85, exhaustive per-item example/tolerance audit. Decimal closed forms cover only the explicitly described subset; importing oracle modules is attempted and unavailable imports are recorded, not replaced by crate calls.
F4 — B — D5.4/D5.6/D5.11/D5.16/D5.17: binding test gaps. All declared numerical functions have replay dispatch; remaining gaps are forced Roundoff/BadIntegrand/NoConvergence/Divergent outcomes (C/wasm/cgo/pyo3), f32 cgo callback error payloads, and independent O/X assertions for cgo rules/samples/sequences. No explicit deterministic forcing matrix was identified; enum/name parity alone does not establish such execution.
Tools: cargo public-api unavailable (used src/lib.rs pub use declarations against 15 specs and binding declarations). cargo llvm-cov available: `--summary-only --test sverif` exit 0, 80.94% line coverage (focused target only); coverage is not correctness evidence. No disallowed source read. SIMD unsafe is allowed by AGENTS.md 3.4 and src/lib.rs:37-50, gated behind simd; it is not a finding.
Validation: focused test result 27 passed, 1 ignored, 0 failed, 0.43s (coverage run 0.65s). Generator Ruff and Clippy pass; lint standard v1 retains 263 baseline exceptions. C smoke: 204 checks; wasm types/smoke/replay passed, including 636 catalog, 108 JavaScript and 350 array calls with equal bits. Full tools/gate.sh exited 0; final line GATE GREEN. Python ctypes 36 tests, pyo3 56 tests, Perl 300 tests and Excel 21 tests passed. Implementation/protected paths remain unchanged.
SVERIF: C 2026-12-06 fb81cfcca1b3f4576211693a51ddf517047dd5b1

Revision 1 — independent coverage follow-up (2026-12-06)

The original review above remains the baseline. The following evidence supersedes its cgo gaps;
F3 and the wasm/pyo3 portion of F4 remain open. No implementation, protected fixture, node table,
or route tolerance was changed. No ignored test was enabled. Coverage percentages do not prove
exhaustive verification.

Given fresh typed inputs, when `fresh_f32` and `fresh_f64` in `tests/sverif.rs` run, then the
existing all-routine rows and generated exponential, cusp, endpoint inverse-square-root, split
jump, cubic sampled-data and alternating-sequence rows meet their Decimal O bounds. Sampled
cases cover n=2..6, negative spacing and nonuniform coordinates. Cusp cases use a 1,000,000-call
budget at the same tolerance; the default tanh-sinh budget was observed to exhaust. Generation
first made both replay tests fail with `unknown routine`, before regime dispatch was added.

Given every callback routine in both precisions, when `later_payloads_f32/f64` runs, then a
third-call NaN or signed infinity preserves the exact callback coordinate and value. Given the
representable values below, at and above the typed relative tolerance floor, when
`adjacent_tolerance_floor` runs, then validation rejects only the value below the floor; a positive
subnormal absolute tolerance permits zero relative tolerance.

Given cgo fixture rule/sample/sequence rows, when `TestAgreement` runs, then independent O and
available X references are checked in addition to Go parity. Reference tolerances are parsed as
f64 directly, avoiding an intermediate f32 rounding. Given forced budget, roundoff, workspace,
small-interval, Romberg-level and divergent-integral cases, when `TestForcedStatuses` runs, then
both precisions return EvaluationLimit, Roundoff, SubdivisionLimit, BadIntegrand, NoConvergence
and Divergent respectively, with every Integral field preserved. The tests count callback calls
and compare all fields with a separate C bridge call; Go and Rust can have different rounding
and stopping histories. This field comparison proves marshalling, not independent numerics.

Remaining SKIPPED statement IDs have these concrete limits:

| Statement IDs | New evidence and remaining reason |
|---|---|
| D1.10, D1.11 | Permitted pinned QUADPACK sources are unavailable locally; no source-order comparison is claimed. Network acquisition is outside this session's network permission. |
| D2.1, D2.2 | cgo now asserts existing independent actual-node weighted sums. Fresh actual-node sums still require mpmath and pinned upstream tables; elementary integral values cannot substitute for these sums. |
| D2.3–D2.8 | Fresh endpoint, interior and smooth Decimal antiderivatives now run; fresh mpmath/SciPy peak and singular comparisons remain blocked by missing packages. |
| D2.9, D2.10 | Fresh exponential/cusp cases run for Romberg and adaptive Simpson; complete acceptance-transition oracle matrices still need permitted independent upstream references. |
| D2.11, D2.12 | Fresh cubic, nonuniform, negative-spacing and odd/even Decimal sums now run; fresh SciPy comparisons remain blocked by missing scipy 1.16.3. |
| D2.13, D2.14 | Fresh alternating sequence and split discontinuous qagp cases run; fresh upstream epsilon and discontinuity comparisons remain blocked by missing permitted sources/packages. |
| D3.4 | Adjacent relative tolerance-floor values now run for both types; every numerical acceptance threshold is not covered by this one boundary check. A complete transition matrix still needs independent references. |
| D3.5 | Closed by FIX-R3-4: deep_payloads_f64/f32 add deep refinement, extrapolation and tail call locations. |
| D3.10, D3.11 | cgo now forces every nonconverged status in both types; exhaustive source-guard transitions still need pinned upstream source comparison. |
| D3.12, D3.13 | cgo forces budget and workspace exhaustion. Fresh full endpoint/tail/storage matrices remain incomplete without independent difficult-case references. |
| D4.13, D4.14 | Closed by FIX-R3-4: property_matrix_f64/f32 add the fresh symmetry, translation, scaling, positivity and normalization matrix. |
| D5.13 | python/tests/test_library_missing.py loads a missing library in process and expects LibraryNotFoundError. |
| D6.2 | Gate examples/doctests remain baseline evidence; item-by-item examples in both precisions are incomplete and implementation/docs example paths are outside this packet. |
| D7.3 | Added assertions retain route bounds, but no complete audit of all original assertion allowances was performed. |
| D7.5 | Decimal references are generated from fresh exact typed inputs; mpmath 1.3.0 and scipy 1.16.3 are absent from active Python and local pip/uv package caches. `fresh_points.py --require-oracles` exits 2 with those missing packages before writing output. |

F4 remaining scope: tools/wasm-replay, capi/tests, python/tests and python/pyo3/tests are not
allowed edit paths in this work packet. C status checks run through cgo, but native C test files,
wasm forced statuses and pyo3 forced statuses have not been extended. Those gaps need a
continuation with those paths authorized. The generator has no new mpmath/SciPy or upstream
weighted-sum route; obtaining sources and implementing those routes remains continuation work.

Continuation check: mpmath and scipy are still absent (import fails) and the network is forbidden, so the fresh mpmath/SciPy routes stay SKIPPED. The cgo test passes after building the C library (`go test ./cgo/` ok). The gate was not run in this check. F4 paths outside the allowed scope stay open.

Revision validation: focused Rust suite 30 passed, 1 existing ignored witness, 0 failed (1.98s before the helper extraction); Go race suite passed all packages, and the final cgo race rerun passed in 17.940s. Go lint reports 0 issues; fixture integrity, specs, lint-standard checks, Ruff and reproducible 370-row generation pass. Final workspace Clippy with warnings denied passes; the full Rust workspace suite (including C/wasm crates and doctests) exits 0. The final focused replay after helper extraction also passes. The required gate was attempted with
`nice -n 10 bash tools/gate.sh` and exited 1 at prerequisites because Rust target
`aarch64-unknown-linux-gnu` is not installed. The gate was not weakened; this run does not claim
`GATE GREEN`. Baseline validation and coverage counts above describe the earlier review only.

Recheck 1 (2026-12-06)

Fix rows FIX-1, FIX-2 and FIX-3 have merged. Findings:
- F1 closed (yes): `cargo test --offline --test sverif` gives `32 passed; 0 failed; 0 ignored`, including large_finite_midpoint. No `#[ignore]` remains in tests/sverif.rs.
- F2 closed (yes): documented_current_inventory passes; D6.1, D6.3 and D6.5 are now yes.
- F3 open, grade B: `fresh_points.py --require-oracles` now exits 0 (mpmath 1.3.0, scipy 1.16.3 in the permitted interpreter) and writes the TSV. The upstream column holds SciPy quad, trapezoid and simpson values (route X) for qag, qags, qagp, tanh_sinh, romberg, adaptive_simpson, trapezoid, trapezoid_x and simpson, checked by `cargo test --offline --test sverif` (33 passed) at unchanged route tolerances. Statement IDs stay SKIPPED, each with its reason above (no pinned upstream source comparison, no exhaustive boundary matrices): D1.10, D1.11, D2.1, D2.2, D2.9, D2.10, D3.4, D3.5, D3.10 to D3.13, D3.15, D3.16, D4.13, D4.14, D5.13, D6.2, D7.3, D7.5. D2.3 to D2.8, D2.11 to D2.14 now have SciPy evidence on fresh exp, cusp, jump, sqrt, cubic points; the earlier SKIPPED text for their SciPy part is superseded. The gate could not run here (aarch64 target missing); no GATE GREEN claim is made.
- F4 wasm and pyo3 part: tools/wasm-replay/forced.mjs (in the gate) and python/pyo3/tests/test_forced.py force budget, roundoff, workspace, small-interval, level and divergent statuses in both precisions (D5.6, D5.16). Both pass locally; the full gate was not run in this session, so no GATE GREEN claim is made here. C test forcing (capi/tests) is not part of this row.
No code was changed in this row. The gate was not run in this session; no GATE GREEN claim is made here.

SVERIF: B 2026-12-06 ab037d9b898db72c16378dfadb7d48f30fa8b0c2

Recheck 2 (2026-12-07)

Fix rows FIX-R2-1-SCIPY-ORACLE-ROUTES and FIX-R2-2-BINDING-FORCED-STATUS have merged. tests/sverif.rs has no `#[ignore]`, so no test was turned on in this row. Evidence commands and results:
- `cargo test --offline --test sverif`: `33 passed; 0 failed; 0 ignored`, finished in 1.07s.
- `python3 -I tools/sverif/fresh_points.py --require-oracles` (mpmath 1.3.0, scipy 1.16.3, numpy 2.3.5 in the active interpreter): exit 0; the regenerated tests/sverif/generated/fresh_points.tsv has no diff to the base.
- `bash tools/gate.sh`: exit 0, last line `GATE GREEN`. Its log shows `wasm forced status: 12 cases, six nonconverged statuses in f64 and f32`, the ctypes pytest step `37 passed` (with test_library_missing.py) and the pyo3 pytest step `58 passed` (with test_forced.py).

Findings:
- F1 closed (recheck 1), F2 closed (recheck 1).
- F4 closed (yes): wasm and pyo3 forced statuses and the missing-library test exist and run in the gate (lines `node tools/wasm-replay/forced.mjs` and the two pytest steps of tools/gate.sh). D5.6, D5.13 and D5.16 are now yes. C forcing runs through cgo TestForcedStatuses (D5.4, revision 1).
- F3 open, grade B. mpmath is now importable, but tools/sverif/fresh_points.py has no mpmath route yet: its upstream column holds SciPy values only. So the statements that need mpmath node sums, transition matrices or pinned sources stay SKIPPED with the reasons of the revision 1 table: D1.10, D1.11 (no pinned QUADPACK sources; no download), D2.1, D2.2 (no mpmath weighted-sum route at float nodes), D2.9, D2.10, D3.4, D3.10 to D3.13 (no acceptance and status transition matrix), D3.5 (deep-call payloads not covered), D3.15, D3.16 (no epsilon-table boundary matrix), D4.13, D4.14 (no fresh property matrix), D6.2 (no example per item and precision), D7.3 (no full allowance audit), D7.5 (no mpmath O column). docs/sverif/followups.md lists one row for each group.
No code was changed in this row.

Fix row FIX-R3-4-PROPERTY-PAYLOAD-MATRIX (tests only, no ignored test turned on): tests/sverif.rs adds property_matrix_f64, property_matrix_f32, deep_payloads_f64 and deep_payloads_f32. `cargo test --offline --test sverif`: `37 passed; 0 failed; 0 ignored`. D3.5, D4.13 and D4.14 are now yes; F3 stays open for the other SKIPPED rows.

QUAD-SVERIF-FIX-R3-3 (epsilon table boundaries, part of F3):
- tools/sverif/fresh_points.py now writes `epsilon_table:zero_*` and `epsilon_table:precision_*` rows (terms p + a*b^i, rounded in the row type) with an mpmath.shanks X value on the same float terms. tests/sverif.rs epsilon_zero_denominator_f64/f32 and epsilon_precision_loss_f64/f32 check them; D3.15 and D3.16 are now yes. No ignored test was turned on. The other F3 statement IDs keep their SKIPPED reasons above.

SVERIF: B 2026-12-07 1cb4a904ed249bfae3e8afb518e84724b51a3cf0
