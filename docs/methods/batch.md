# Methods of batch.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## batch_kernel

Definition: returns the name of the lane kernel of this build: "scalar", "x86-64-v3 avx2" or "aarch64 neon". It takes no input and reads no data.
