Verification of release 0.1, 2026-12-06, base fb81cfcca1b3f4576211693a51ddf517047dd5b1. Crate grade C (lowest finding).

Grouped IDs share the stated conclusion and evidence; SKIPPED means the entire requirement was not established, even where partial evidence passes. Frozen binding scope is the declarations present on this base; no missing future binding function is alleged.

| Statement IDs | Result | Evidence |
|---|---|---|
| D1.1, D1.2 | yes | fresh_f32/f64 compile all 27 GL orders and all six pairs; src/gauss.rs and kronrod.rs. |
| D1.3, D1.4, D1.5, D1.6, D1.7 | yes | tests/sverif.rs fresh_f32/f64 compile and call each signature; workspace capacities additionally in tests/edge_inputs.rs. |
| D1.8, D1.9 | yes | src/lib.rs:72-89; Float seal in src/float.rs; Options non_exhaustive and Error payload declarations. |
| D1.10, D1.11 | SKIPPED | F3: documented source mapping agrees with PROVENANCE/specs; pinned upstream source comparison unavailable. |
| D1.12 | yes | PLAN.md Scope explicitly lists later families; classification discrepancy recorded as F2. |
| D1.13 | yes | qags::qagp compiles in fresh tests; C smoke/link and replay include qagp. F2 records stale PLAN classification. |
| D1.14 | yes | rg todo!|unimplemented!|panic! src finds only gauss.rs:117 and kronrod.rs:361 test callbacks; all 15 specs implemented. |
| D1.15 | yes | Cargo.toml only libm, default std, publish=false; core arrays and Float/libm; default unsafe prohibition src/lib.rs:37. Gate checks no_std. |
| D2.1, D2.2 | SKIPPED | F3: existing tests/gauss_legendre.rs and kronrod.rs replay independent weighted sums; fresh actual-node sums/source error-order check unavailable. |
| D2.3, D2.4, D2.5, D2.6, D2.7, D2.8 | SKIPPED | F3: fresh linear, translated half-line and shifted whole-line closed forms pass; fresh mpmath/SciPy singular/peak comparisons unavailable. |
| D2.9, D2.10 | SKIPPED | F3: finite linear cases pass; full acceptance-transition oracle checks unavailable. Fixed table/stack sizes visible in src/romberg.rs and adaptive_simpson.rs. |
| D2.11, D2.12 | SKIPPED | F3: fresh linear n=2,3,4 pass; sampled_validation replays O/X/P; fresh nonuniform/quadratic/cubic SciPy comparisons unavailable. |
| D2.13, D2.14 | SKIPPED | F3: fresh geometric limits and qagp smooth pieces pass; fresh alternating/discontinuous upstream comparisons unavailable. |
| D2.15 | yes | 60-digit Decimal closed forms on exact dyadic inputs; TSV tol uses route formula, stricter fixed-rule bound and sampled k*eps*l1; no difficult-case widening. |
| D3.1, D3.2 | yes | tests/edge_inputs.rs edges cases 0/1; tests/qagp.rs input_and_budget_contracts; fresh half-lines and whole line compile/run. |
| D3.3 | no | F1: large_finite_midpoint demonstrates internal infinity outside valid finite integration interval. |
| D3.4 | SKIPPED | F3: options validation and invalid cases exist; exhaustive adjacent representable threshold coverage not established. |
| D3.5 | SKIPPED | F3: edges case 2 covers all first nonfinite returns; new later_nonfinite_callback_payload covers GK21 only, not every later-call path. |
| D3.6 | yes | tests/edge_inputs.rs InvalidInput/NonFiniteValue checks; later_nonfinite_callback_payload inspects sampled x and infinity value. |
| D3.7, D3.8 | yes | tests/edge_inputs.rs capacity/budget cases; tests/qagp.rs input_and_budget_contracts; routine replay counts actual callbacks. |
| D3.9 | yes | src/gauss.rs errors test; capi/tests/smoke.c invalid pair/order; wasm smoke invalid input checks. |
| D3.10, D3.11 | SKIPPED | F3: existing rule and adaptive status tests are evidence, but fresh source-guard/transition-complete coverage was not established. |
| D3.12, D3.13 | SKIPPED | F3: existing tail and exhaustion tests exist; fresh endpoint/tail and forced storage-exhaustion matrix not completed. |
| D3.14 | yes | sampled_validation::input_rules_f32/f64 plus O/X/P sample replay exercise sizes, spacing and invalid shapes. |
| D3.15, D3.16 | SKIPPED | F3: tests/extrapolation.rs covers long/repeated sequences; full fresh denominator/precision-loss boundary matrix remains unchecked. |
| D3.17 | yes | tests/qagp.rs oracle_routes and input_and_budget_contracts; fresh qagp pieces for both types. |
| D4.1, D4.2, D4.3 | yes | tests/common/replay.rs fixed-rule bit reversal, routine reversed bounds and smooth split assertions; tests/properties.rs reversal/additivity. |
| D4.4, D4.5, D4.6, D4.7 | yes | Common replay check_run and replay_routine assert counts/budget/honesty; qag/qags/qagi tests and qagp replay assert evaluation contracts. |
| D4.8, D4.9 | yes | tests/gauss_legendre.rs exact_for_polynomials_up_to_degree_2n_minus_1 / not_exact_for_degree_2n; tests/kronrod.rs polynomial exactness; common est_ok checks. |
| D4.10, D4.11, D4.12 | yes | sampled O/X/P replay and input rules; tests/extrapolation.rs first_two_results_have_unknown_error and long_sequence_stays_bounded. |
| D4.13, D4.14 | SKIPPED | F3: properties.rs tests linearity/additivity; fresh full symmetry, translation, scaling, positivity and normalization matrix not established. |
| D5.1, D5.2 | yes | capi/tests/link.c and smoke.c enumerate computing functions including qagp, f32, helpers, layout and constants; replay.rs compares core bits. |
| D5.3 | yes | C smoke checks kinds/null/detail clearing and preservation; C replay error decoding and threads.rs isolation. |
| D5.4 | no | F4: status names/parity are checked; no explicit deterministic test was identified forcing every nonconverged status through C computing calls. |
| D5.5 | yes | tools/wasm-replay/check-types.mjs compares JS/d.ts; smoke.mjs calls every declared routine and precision; replay.mjs compares fixture bits. |
| D5.6 | no | F4: wasm smoke exercises invalid input/nonfinite callbacks and callback recovery; no explicit test was identified forcing each nonconverged status. |
| D5.7, D5.8, D5.9 | yes | Go tests cover functions, metadata/options/workspace/epsilon accessors, errors.As/Is, and statuses; base surface excludes qagp. |
| D5.10 | yes | go/cgo/quadcgo.go scalar/F32 declarations and quadcgo_test.go TestAgreement dispatch all declared routines. |
| D5.11 | no | F4: TestCallbackErrors proves f64 errors/panic; equivalent f32 payload and deterministic all-status tests were not identified. |
| D5.12 | yes | python/ricemath_quad/__init__.py __all__; tests/test_rules.py and test_sampled.py cover declared numerical functions in both precisions. |
| D5.13 | SKIPPED | F3: core exception payload tests present; LibraryNotFoundError failure-path coverage not established. |
| D5.14, D5.15 | yes | pyo3 registration in src/lib.rs agrees with stubs; test_rules/sample/batch/replay exercise scalar and batch declarations. |
| D5.16 | no | F4: pyo3 test_errors and test_faults check exceptions; status metadata parity does not force every status through computing calls. |
| D5.17 | no | F4: all base function families are dispatched by replay; cgo rule/sample/sequence paths compare against Go, without asserting independent O/X values there. |
| D6.1, D6.3 | no | F2: check_fn_docs.py passes structural sections, but qagp Usage lacks units and gauss_legendre docs only say f32/f64 accepted, not caller-type arithmetic. |
| D6.2 | SKIPPED | F3: gate runs examples/doctests; one executable example per public item and precision not established. |
| D6.4 | yes | Routine Usage/Errors docs state finite/infinite domains, reversal, options, workspace and status obligations; qagp missing units tracked F2. |
| D6.5 | no | F2: PLAN.md Scope still puts implemented qagp and the present Python package in Later, not in 0.1. |
| D7.1 | yes | tools/check_fixtures.py passes; generator sources imported conditionally, never modified; new TSV comes only from fresh_points.py. |
| D7.2 | yes | Spec-named tests call shared replay O/X/P assertions; qagp uses its independent tests/data route checks; generator-level table comparison is not an extra runtime X call. |
| D7.3 | SKIPPED | F3: common route bounds and new bounds inspected; complete audit of every assertion allowance not established. |
| D7.4 | yes | Ignored witness names F1; every incomplete check is explicitly SKIPPED/F3. Installed platform checks are exercised by gate, MSRV not claimed. |
| D7.5 | SKIPPED | F3: fresh typed finite bounds differ from fixtures, generated closed forms independent of crate; mpmath and upstream values unavailable. |
| D7.6 | yes | TMPDIR and XDG_CACHE_HOME set to target/sverif-tmp and target/sverif-cache; nice -n 10 bash tools/gate.sh exited 0; final line GATE GREEN. |

F1 — C — D3.3: gauss_legendre uses 0.5*(a+b). With a=0.75*MAX, b=0.875*MAX, n=1, f(x)=x/MAX, the exact integral is (b-a)*0.8125 (elementary antiderivative x²/(2*MAX), read: none). Both bounds and the integral are finite; the sampled argument is infinity. tests/sverif.rs::large_finite_midpoint is ignored with this finding. No implementation fix made.
Evidence command: `cargo test --offline --test sverif -- --ignored` (also --locked -j 2): `running 1 test; test large_finite_midpoint ... FAILED; Error: NonFiniteValue { x: inf, value: inf }; test result: FAILED. 0 passed; 1 failed; 0 ignored; 27 filtered out; finished in 0.00s`; exit 101.
F2 — B — D6.1/D6.3/D6.5: documentation gaps, proved by src/qags.rs qagp Usage (no coordinate/integral units), src/gauss.rs Usage (acceptance of f32, no arithmetic convention) and PLAN.md Later paragraph (qagp/Python). Structural doc lint exit 0 does not prove these stronger statements.
F3 — B — all SKIPPED rows above, grouped here: mpmath/scipy absent in active Python and searched local package locations; target/sverif-venv created with system packages, no local wheels found. Network forbidden, so no download attempted. SKIPPED: mpmath quadrature, pinned netlib source/order audit, fresh SciPy X, singular/range/regime matrices, MSRV 1.85, exhaustive per-item example/tolerance audit. Decimal closed forms cover only the explicitly described subset; importing oracle modules is attempted and unavailable imports are recorded, not replaced by crate calls.
F4 — B — D5.4/D5.6/D5.11/D5.16/D5.17: binding test gaps. All declared numerical functions have replay dispatch; remaining gaps are forced Roundoff/BadIntegrand/NoConvergence/Divergent outcomes (C/wasm/cgo/pyo3), f32 cgo callback error payloads, and independent O/X assertions for cgo rules/samples/sequences. No explicit deterministic forcing matrix was identified; enum/name parity alone does not establish such execution.
Tools: cargo public-api unavailable (used src/lib.rs pub use declarations against 15 specs and binding declarations). cargo llvm-cov available: `--summary-only --test sverif` exit 0, 80.94% line coverage (focused target only); coverage is not correctness evidence. No disallowed source read. SIMD unsafe is allowed by AGENTS.md 3.4 and src/lib.rs:37-50, gated behind simd; it is not a finding.
Validation: focused test result 27 passed, 1 ignored, 0 failed, 0.43s (coverage run 0.65s). Generator Ruff and Clippy pass; lint standard v1 retains 263 baseline exceptions. C smoke: 204 checks; wasm types/smoke/replay passed, including 636 catalog, 108 JavaScript and 350 array calls with equal bits. Full tools/gate.sh exited 0; final line GATE GREEN. Python ctypes 36 tests, pyo3 56 tests, Perl 300 tests and Excel 21 tests passed. Implementation/protected paths remain unchanged.
SVERIF: C 2026-12-06 fb81cfcca1b3f4576211693a51ddf517047dd5b1
