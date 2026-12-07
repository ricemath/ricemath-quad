KEY_TAIL: SVERIF-FIX-R3-1-MPMATH-NODE-SUMS
TITLE: Add fresh mpmath weighted sums at the float nodes of each rule
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the D2.1 and D2.2 part of F3. No ignored test is turned on; the row adds checks. Use mpmath 90-digit Gauss-Legendre and Kronrod nodes rounded to the typed float, and 60-digit weighted sums, for smooth polynomial and nonpolynomial inputs. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given mpmath in the permitted interpreter, when `fresh_points.py --require-oracles` runs, then it exits 0 and writes weighted-sum rows for all 27 Gauss-Legendre orders and all six Kronrod pairs.
2. Given the new rows, when `cargo test --offline --test sverif` runs, then each rule result in f32 and f64 is within the rule tolerance of the weighted sum at the actual float nodes.
3. Given the Kronrod rows, when the test runs, then result, abserr, resabs and resasc each agree with the independent sums.
4. Given D2.1 and D2.2, when docs/sverif/report.md is read, then each is yes with the test name, or SKIPPED with a reason.
KEY_TAIL: SVERIF-FIX-R3-2-ADAPTIVE-TRANSITION-MATRIX
TITLE: Add acceptance and status transition matrices for adaptive routines
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the D2.9, D2.10, D3.4, D3.10, D3.11, D3.12 and D3.13 part of F3. No ignored test is turned on; the row adds checks. Use fresh functions that fall just inside and just outside each acceptance test of romberg, adaptive_simpson, qag, qags and qagi, with mpmath quad references. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given fresh inputs on each side of every acceptance threshold, when `cargo test --offline --test sverif` runs, then each routine accepts or refines as the spec method states, in f32 and f64.
2. Given forced endpoint, tail and storage-exhaustion cases, when the test runs, then each returns its stated status with a finite value and abserr.
3. Given mpmath quad references, when the test runs, then each converged value is within the unchanged route tolerance.
4. Given the listed statement ids, when docs/sverif/report.md is read, then each is yes with the test name, or SKIPPED with a reason.
KEY_TAIL: SVERIF-FIX-R3-3-EPSILON-TABLE-BOUNDARIES
TITLE: Add epsilon table denominator and precision-loss boundary checks
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the D3.15 and D3.16 part of F3. No ignored test is turned on; the row adds checks. Use fresh sequences that make the epsilon table denominators zero or near the precision-loss limit, with mpmath.shanks references on the same float terms. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given a sequence with a zero denominator, when the epsilon table runs, then the result and error follow the spec method, in f32 and f64.
2. Given sequences at the precision-loss limit, when `cargo test --offline --test sverif` runs, then the result is within the sequence O and X tolerances of mpmath.shanks.
3. Given D3.15 and D3.16, when docs/sverif/report.md is read, then each is yes with the test name, or SKIPPED with a reason.
KEY_TAIL: SVERIF-FIX-R3-4-PROPERTY-PAYLOAD-MATRIX
TITLE: Add fresh property matrix and deep-call nonfinite payload checks
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the D4.13, D4.14 and D3.5 part of F3. No ignored test is turned on; the row adds checks. Add a fresh symmetry, translation, scaling, positivity and normalization matrix for every callback routine, and nonfinite callbacks at deep refinement, extrapolation and tail calls. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each callback routine and both precisions, when `cargo test --offline --test sverif` runs, then the symmetry, translation, scaling, positivity and normalization checks hold within the route tolerance.
2. Given a NaN or signed infinity at a deep refinement, extrapolation or tail call, when the routine runs, then the error keeps the exact callback coordinate and value.
3. Given D4.13, D4.14 and D3.5, when docs/sverif/report.md is read, then each is yes with the test name, or SKIPPED with a reason.
KEY_TAIL: SVERIF-FIX-R3-5-EXAMPLES-TOLERANCE-AUDIT
TITLE: Audit examples per item and every test tolerance allowance
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the D6.2, D7.3 and D7.5 part of F3. No ignored test is turned on; the row adds checks. Add one executable example per public item and precision, audit each assertion allowance against its route formula, and add an mpmath O column to the fresh points. Files it may change: tests/doc_examples.rs, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each public item, when `cargo test --offline --test doc_examples` runs, then one example per item and precision runs and passes.
2. Given each assertion allowance in tests/, when the audit table in docs/sverif/report.md is read, then each names its route formula and no allowance is wider.
3. Given mpmath in the permitted interpreter, when `fresh_points.py --require-oracles` runs, then each fresh row has an mpmath O value and the sverif tests pass at unchanged tolerances.
4. Given D6.2, D7.3 and D7.5, when docs/sverif/report.md is read, then each is yes with the test name, or SKIPPED with a reason.
KEY_TAIL: SVERIF-FIX-R3-6-PINNED-UPSTREAM-SOURCE
TITLE: Compare rule and source order with pinned QUADPACK sources
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the D1.10 and D1.11 part of F3. No ignored test is turned on; the row adds checks. The owner supplies the pinned public-domain QUADPACK sources through `fresh_points.py --upstream-src`; no download in the row. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the pinned sources, when `fresh_points.py --upstream-src <dir> --require-oracles` runs, then it exits 0 and writes the source node and weight rows.
2. Given the new rows, when `cargo test --offline --test sverif` runs, then each crate rule table and source order agrees with the pinned source.
3. Given no pinned sources, when docs/sverif/report.md is read, then D1.10 and D1.11 are SKIPPED with that reason.
