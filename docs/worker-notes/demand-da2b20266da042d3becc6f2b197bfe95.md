Implement the authorized MATLAB/Octave gateway, header-driven wrappers, and gate steps.
Read the repository plan and rules before changing code; preserve existing gate steps.
Write Octave tests first, then implement and check generated-file integrity and C lint.
Run the project gate and record tool limitations and MATLAB step durations.
Tests written first; Octave fails on the absent wrappers as expected. Implementing the header parser and scalar gateway next.
Generator and scalar gateway implemented; checking Octave runner discovery, strict C diagnostics, and miss_hit before adding gate steps.
Added all four MATLAB gate steps with required-tool failures. Build succeeds; resolving strict lint diagnostics and expanding bit-level helper checks.
Focused Octave tests pass (3/3); resolved signed Octave size conversions and split gateway helpers to satisfy cognitive-complexity lint.
Strict gcc, clang-tidy, and cppcheck checks now pass; the full repository gate is running. A temporary Rust reference program supplies exact expected helper/default bits.
Added exact Rust-bit assertions for Gauss, Kronrod metadata and options; edited/stale generation checks reject tampering with diffs in isolated temporary output.
Full gate passed prerequisites, fixture/spec checks, Rust lint and C lint; still running the existing language suites. Generator also diagnoses empty stale files.
Focused MATLAB build found the existing catalog_results feature requirement; added --features catalog to the new MATLAB invocation. No existing gate step changed.
MATLAB gate timings: MATLAB: generated files match the C header: 0.10 s; MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/): 3.43 s; MATLAB: MEX gateway C lint: 2.27 s; MATLAB: mkoctfile --mex build and Octave tests: 25.30 s.
All four focused MATLAB gate steps pass (0.10 s generator, 3.43 s miss_hit, 2.27 s C lint, 25.30 s build/tests); full gate has passed Rust tests and is running no_std checks.
