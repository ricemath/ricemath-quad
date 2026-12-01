Inspect the existing fixture replay implementation and the reported unused-code findings.
Keep changes within the authorized Python replay paths and preserve the public API.
Run focused lint and replay checks, then the declared project gate.
Reproduced the vulture findings; replaced reflective result unpacking with explicit record construction and reused the callable name in its docstring.
All 32 package tests passed in 0.76 seconds, including 986 fixture-call replay lines; ruff formatting corrected before the full gate.
The nine reported unused-code findings are absent from vulture output. Missing RICEMATH_QUAD_CATALOG fails as required; default library exports no catalog symbols, and the header and Cargo.lock are unchanged.
The first gate run stopped at Go because its external build cache is read-only. Retrying the unchanged gate with GOCACHE in /tmp.
The complete Python step passed: catalog clippy, feature build, catalog generation, and all 32 tests; 986 replay calls, 2.721 seconds total.
The gate retry stopped at existing clang-tidy errors in capi/examples/example.c and capi/tests/smoke.c (braces, macro parentheses, and declarations). These files are outside this task scope and were not changed.
Finished: all requested post-check repairs are written and focused checks pass. Full gate remains blocked by unrelated C lint failures; no git write or publish was attempted.
