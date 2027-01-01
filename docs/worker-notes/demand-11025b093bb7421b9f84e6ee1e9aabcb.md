Check retained uncertainty implementation and reproduce review failures.
Fix discovery and generated validation pages without changing plain results.
Run focused Rust tests and relevant generator checks; full gate reserved for factory.
Reproduced missing validation-page coverage; discovery already expects 18 sampled functions.
Validation pages will reuse existing plain-rule fixture measurements; analytic propagation remains independently tested.
Added both validation pages using existing plain-rule measurements and explicit analytic-test routes; restored bibliography frame and moved entries to task part.
Expanded propagation tests to f32, combined inputs, singleton/zero-spacing edges, all existing sampled fixture values, and all five inventory decisions.
Focused discovery, propagation, and validation-page tests pass. Generator check found missing C exclusions for the two Rust-only forms; fixing documentation next.
All focused core tests pass; C generator now records explicit Rust-only exclusions, and page/Ada checks pass. Running C coverage and user-page regressions.
The test wrapper requires an explicit C package selector; the requested capi/tests/user_page.rs does not exist. Retrying existing C number-form tests with -p ricemath-quad-capi.
C number-form regressions pass (3 tests); README, documentation examples, sverif, and Ada coverage regressions pass. Core clippy with warnings denied and formatting pass.
Implementation complete: repaired validation-page coverage and generated C exclusion report; all task-focused tests/checks pass. Full gate intentionally left for factory per session instructions.
Final combined test invocation included a nonexistent bibliography Rust target; removed it and reran the four existing targets. Bibliography is verified by tools/bibliography.py --check.
Final combined mw-test run passes: sampled_u_forms, number_forms_discovery, validation_pages, and parts. Generator, bibliography, language, page, exact-number, format, and clippy checks are green.
Completed: all 18 sampled doctests and all 26 no-default-features uncertainty tests pass. No unresolved focused failures; factory must run the full gate.
