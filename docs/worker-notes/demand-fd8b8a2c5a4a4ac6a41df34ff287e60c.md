I will inspect the repository rules and the scalar override subprocess test.
I will check cross-target tool availability and reproduce the reported failure where possible.
I will fix the cause without changing fixtures, tolerances, dependencies, or numerical behavior.
I will run the focused regression and the configured project gate, recording limitations here.
The cross compilers, Rust targets and non-static QEMU runners are available; the s390x reproduction is building. The failing test re-executes a foreign binary directly, so I am checking subprocess execution rather than quadrature arithmetic.
