I will inspect the Ada scaffold and the Rust and Go fixture contracts.
I will write failing Ada tests before the shared reader and float helpers.
I will keep implementation changes under ada/ and run the declared gate.
The row is limited to 400 added lines, so shared parts take priority if needed.
Read the TSV contracts and Go counts; added AUnit tests first. The test build fails because Fixture_Support and Generic_Floats do not exist yet, as expected.
Implemented TSV streaming, named fields, tagged special numbers, O/X comparison support and generic native math helpers. Focused builds now check strict Ada style; fixing declarations and formatter setup next.
The expanded AUnit tests exercise O/X replay against real sequence fixtures and CRLF/trailing empty fields. Strict compilation exposed constant-condition warnings; comparisons now use a non-inlined assertion helper. Full gate is running.
Added Float and Long_Float library instances and IEEE edge tests. O/X sequence replay is covered; full rule-specific and routine-specific P replay adapters exceed the shared implementation scope and may require continuation within the 400-line cap.
Native math lint and SPARK checks pass. Added an infinity case for ln_1p before correcting its compensation formula; the full gate is still in the existing Rust test step.
The new ln_1p(infinity) test failed as intended; the native-log fast path fixes it and all four AUnit cases pass. No fixture, shared Rust code or gate file changed.
The full gate has not advanced beyond cargo test yet. Continuation needs rule replay (o_rule, resabs/resasc and error bounds), adaptive case/problem joins and status/count/reversal/additivity/honesty P checks; preserve existing row tolerances and test each adapter.
Workspace Rust tests and doctests passed; the gate moved to no-default-features tests. The Ada portion is ready for the gate checks.
No-default-features compilation continues without a reported failure. Kept the row at its shared-helper boundary rather than exceed the 400-line limit with incomplete P adapters.
No-default-features tests passed; documentation and target checks are next in the unchanged gate.
Documentation, thumbv7em no_std build and SIMD clippy passed. The gate is compiling SIMD tests.
SIMD test compilation continues. The focused Ada suite, formatting, lint and SPARK checks have passed.
SIMD tests passed; aarch64 clippy and no_std build passed. The gate is building the emulator tests.
Aarch64 emulator tests, C checks, wasm smoke and wasm fixture replay passed. The gate continues through binding checks.
The gate stopped at Go staticcheck because its default home cache is read-only. Rerunning the unchanged gate with writable XDG and golangci-lint caches under target/.
The cache-configured rerun passed workspace tests and continues through cached target and binding checks.
The rerun passed no_std and SIMD again and reached aarch64 emulator checks. No implementation change was needed.
Writable cache settings resolved Go lint; staticcheck and golangci-lint pass with zero issues. Go race tests are running.
Go race tests and benchmark checks passed. Cross builds are running before the gate reaches Ada.
All Ada gate stages passed: strict build, format, lint, SPARK and AUnit. Remaining gate stages cover Python and other bindings.
Python ctypes tests (78 passed) and wheel replay (7 passed) succeeded. Pyo3 package checks are running.
Pyo3 lint and release build passed. The gate is completing the extension wheel and test stages.
Pyo3 tests (62) and Perl tests (357) passed, including the standalone Perl package. Excel checks are next.
