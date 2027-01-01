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
