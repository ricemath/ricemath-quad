I will inspect the plan, provenance and pinned generation workflow before changing the table emitter.
I will preserve generated constant bits and fixture bytes, and remove only lint expectations made unnecessary by the emitter change.
I will verify focused checks, baseline checks and the declared gate, recording any environment limitations.
Located the emitter and two module-level lint expectations; system Python lacks mpmath, so I am locating the pinned offline oracle environment before regeneration.
Both new Rust presentation regressions fail on the original tables. Updated only emitter formatting, removed the two matching expectations and reduced their baseline count.
The initial gate reached formatting checks and found only the new test's rustfmt layout; corrected it. Existing auxiliary oracle environment has newer packages and cannot be used for pinned regeneration.
- 2026-12-06T05:48:10Z launcher: no commit for 60 s; 214 s elapsed. Files changed so far: docs/worker-notes/demand-e4f6a8519efd49159bb0f84358f0aaff.md, src/lib.rs, tests/generated_table_formatting.rs, tools/lint/baseline.txt, tools/oracle/rules.py.
Pinned regeneration remains blocked: system Python lacks mpmath; the available Python 3.14.4 environment has mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 rather than the required versions. Searching offline inputs only; no network used.
- 2026-12-06T05:49:44Z launcher: no commit for 61 s; 308 s elapsed. Files changed so far: docs/worker-notes/demand-e4f6a8519efd49159bb0f84358f0aaff.md, src/lib.rs, tests/generated_table_formatting.rs, tools/lint/baseline.txt, tools/oracle/rules.py.
Focused Gauss-Legendre, Kronrod and replay-guard suites passed: 78 tests including f32/f64 replay and rejection checks. Clippy confirms the original tables still trigger the targeted findings until regeneration.
Corrected Python line wrapping to keep the existing Ruff baseline unchanged. Regeneration is unfinished because only newer oracle packages are available and this task forbids network access; fixture and table bytes remain untouched.
An isolated standard-library check of rust_float preserved binary64 bits for all 933 existing constants plus signed-zero, negative, small-exponent and large-exponent cases. The lint baseline checker passes; table regeneration and manifest updates remain outstanding.
