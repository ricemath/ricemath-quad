Implement the authorized XLL ABI, registration, trapezoid wrapper and Windows harness.
Read the repository plan and provenance before writing declarations; use no SDK sources.
Write the harness first, then add all gate steps and validate with available tools.
Missing required XLL tools will fail with a named diagnostic, per the packet's later owner rule.

Harness failed as expected before ABI existed; implementation and provenance now written. Next: cross-build, lint and Wine.
Cross-build underway; strict clang-tidy found direct-include requirements and complexity issues, now addressed without broad suppressions.
Cross-build passes -Werror; full gate started. Added explicit bit comparison and row-major/coercion ownership checks; strict lint verification continues.
Full gate reached lint baseline and rejected one macro exception; removed it by using a return-pointer typedef. C ABI matches the named base commit.
Cppcheck now passes with no suppressions; addressing the last MinGW include-cleaner diagnostic while the full gate reruns.
Wine revealed the documented read-only /run/user issue despite XDG_RUNTIME_DIR; fixing runtime placement before accepting the harness result.
Strict clang-tidy and cppcheck pass. Wine 10 ignores XDG_RUNTIME_DIR for its hardcoded /run/user server location; investigating a contained runtime workaround.
Wine runtime remains blocked by the sandbox: Wine 10 hardcodes /run/user and unprivileged namespaces are disabled. All XLL source checks pass; full gate is running Rust tests.
XLL static build, -Werror, clang-tidy and cppcheck all pass; DLL imports no libgcc. Fixed fixture producer invocation to enable its required catalog feature. Wine run remains sandbox-blocked.
Final scope audit: 305 added task lines plus required worker notes; no SDK file, no unrelated source edits, and no C signature change from b35c175c8657. Waiting for the full gate and fixture-producer build.
- 2026-12-14T21:37:18Z launcher: no commit for 60 s; 642 s elapsed. Files changed so far: AGENTS.md, PROVENANCE.md, docs/worker-notes/demand-7d4eae7671de4544bf72db4bfd8257ae.md, excel-xll/.clang-tidy, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c, tools/gate.sh.
Stopped with implementation written: Windows -Werror build, clang-tidy and cppcheck pass, and DLL has no libgcc dependency. Full gate has not reached GATE GREEN; its Rust test build remains in progress, and Wine harness execution is blocked by read-only /run/user (fresh/kept timing unavailable).
