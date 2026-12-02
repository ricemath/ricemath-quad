Reproduce sampled_rules_exact with 200000 cases and capture the exact failing input.
Add a normal-suite regression, then fix the smallest demonstrated cause.
Restore the original case count and seeds; preserve fixture and generated files.
Run focused Rust tests and the declared tools/gate.sh gate.
Raised CASES temporarily and added bit-level failure diagnostics; focused reproduction is running. CodeGraph has no indexed Rust symbols, so inspected the named files directly.
