Investigate the merged SIMD branch and reproduce the project gate failure.
Keep changes limited to the failing AVX2 kernel or dispatch behavior and its tests.
Preserve generated fixtures, shared APIs, and the authorized branch.
Run focused checks, then the declared project gate, and report the result.
Gate started: fixture checks, specs, formatting, clippy, and lint self-tests pass; awaiting runtime checks. CodeGraph has no usable source entries, so source reads use the checkout directly.
