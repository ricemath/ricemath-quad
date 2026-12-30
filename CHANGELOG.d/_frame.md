# Changelog

## Unreleased

- Review gate: with `SKYBUILD_REVIEW_BASE` set, `tools/gate.sh` runs only the steps of the languages that the change touches (`tools/gate_scope.py`); a failing short step runs the whole gate.
<!-- parts -->
- GitHub gate: run with the shared image that has corrected tool versions.
- C library: the shared library names itself by its file name (`libricemath_quad_capi.so` on Linux, `@rpath/libricemath_quad_capi.dylib` on macOS), so a program that is linked with it on one Mac or Linux machine also starts on another, and no longer looks for the build folder of the build machine.
- Python: `Status` and `Pair` are one integer enum (`enum.IntEnum`) in both the compiled and the ctypes layer, as the page and the type stub say; results hold its members, `isinstance(member, int)` is true, and a plain integer gives the same results as the member.
- Wheels carry the licence files: `tools/python/stage_licences.sh` copies `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` into `python/` before each `maturin build` in `wheels.yml` and in the gate; `tools/python/check_wheel_licences.py FOLDER` checks each wheel's `*.dist-info/licenses/` before the upload and in the gate. `tools/test_wheel_licences.py` checks the workflow steps and the check script.
- Source package: `tools/python/build_sdist.sh` builds the Python source package in `python/`, moving `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` out of `python/` for the build and putting them back on exit (also after a failure). The gate and the `sdist` job of `wheels.yml` both use it; `tools/test_build_sdist.py` checks it and fails when a workflow runs `maturin sdist` directly. The `sdist` job no longer copies the licence files.
- Package test: the gate and `release-ci.yml` run `cargo test` in the unpacked crate package; tests that read the repository (documents, lint, generators) are left out of `include` and still run in `tools/gate.sh`: `tests/php_gate_step.rs`, `tests/readme_for_users.rs`, `tests/validation_report_coverage.rs`, with the earlier `benchmarks_doc`, `doc_examples`, `generated_table_formatting`, `sverif` and `validation_pages`.
- CI: the GitHub gate (`ci.yml`) runs for pushes to `main`, `dev-*` and `release/**` and for tags, not for each `task/...` branch; each branch has its gate on the local computer before the merge.
- Visual Basic: examples and a test program in `vb/` over the C# assembly `RiceMath.Quad` (no second wrapper), run by the gate, and a user page `vb/README.md`; Visual Basic has its page and no longer says "under construction".
- Docs: a register of sources and methods (`docs/bibliography/`, `docs/methods/`, `tools/bibliography.py`, part 2 of 2): 46 of 68 public functions are complete, the others are in `docs/missing-citations.txt`. Doc comments gain a `# References` part; no result changes.
- MATLAB/Octave, Excel XLL and COBOL: the 13 `sampled` functions for measured data with uncertainty. MATLAB and Octave get all 13 from the generator; the XLL gets `QUAD.SIMPSON_X` and 12 more `QUAD.` functions (lists as columns, uncertain forms as value, std_dev and note); COBOL gets the 10 callable ones with the groups `RMQ-UNCERTAIN` and `RMQ-UNCERTAIN-F32` and says on its page why `weights_between`, `cumulative_trapezoid` and `integral_u_with_common` cannot be called. Each folder has a test that reads the C header.
- Swift: a package `RiceMathQuad` in `swift/` over the C library (throwing functions, `Double` and `Float` forms, `Sendable` results, an error enum), with tests and a user page `swift/README.md` in the gate; Swift has its page and no longer says "under construction".
- Perl and Fortran: 21 functions that were missing are added (`cubature`, `ooura_sin`, `ooura_cos`, `filon_sin`, `filon_cos`, the four triangle and tetrahedron rules, and the sampled weights, running integrals and forms with an uncertainty), with a coverage test that reads the C header. `simpson_x` is added to Perl and Fortran. `epsilon_limit` is added to Perl.
- Gate: when the Ada gnatcheck step fails, the gate prints each finding (file, line, column and rule text) from `gnatcheck.out`, and it deletes an old `gnatcheck.out` before the run.
- Ada: new package `Generic_Cubature` with `Cubature` (adaptive integral over a box of 2 to 8 dimensions). The Ada coverage test has no exception for it now.
- Ada: new package `Generic_Simplex` with `Triangle_Sym2`, `Tetrahedron_Sym2`, `Triangle_Gauss` and `Tetrahedron_Gauss`. Ada: new function `Qagp` (integral with known rough points).
- R: 21 new functions: `ooura_sin`, `ooura_cos`, `filon_sin`, `filon_cos`, `cubature`, the four triangle and tetrahedron rules, and the 13 functions for measured data with uncertainty (including `simpson_x`, `trapezoid_x_u`, `simpson_x_u` and `trapezoid_xy_u`); a test reads the C header.
- WebAssembly and JavaScript: new functions `triangleSym2`, `tetrahedronSym2`, `triangleGauss` and `tetrahedronGauss` in `quad.f64` and `quad.f32`; a coverage test reads the C header.
- PHP: a package `RiceMath\Quad` in `php/` over the C library with FFI (static methods, read-only results, one exception class), with tests and a user page `php/README.md` in the gate; PHP has its page and no longer says "under construction".
- Kotlin: a package `com.ricemath.quad.kotlin` in `kotlin/` over the Java package (named and default arguments, results with field names, lambdas), with tests and a user page `kotlin/README.md` in the gate; Kotlin has its page and no longer says "under construction".
- Go, Ada, WebAssembly with JavaScript, and Excel: the 13 `sampled` functions for measured data with uncertainty (weights, running integrals, `simpson_x`, integrals with uncertainty, peak area). The Excel add-in has them as `QUAD.WEIGHTS_TRAPEZOID_X` to `QUAD.PEAK_AREA_WITH_BASELINE`.
- C library, Java, C# and Python (ctypes and pyo3): the 13 `sampled` functions for measured data with uncertainty (weights, running integrals, `simpson_x`, integrals with uncertainty, peak area), each for `double` and `float`. Perl, R and Fortran do not have them yet.
- Go, Ada, WebAssembly and JavaScript: new functions `CauchyPV` and `CauchyPVInfinite` (Go), `Cauchy_Pv` and `Cauchy_Pv_Infinite` (Ada), `cauchyPv` and `cauchyPvInfinite` (JavaScript) for the Cauchy principal value. Excel cannot offer them (no callback).
- Rust: new module `principal_value` with `cauchy_pv` and `cauchy_pv_infinite` (Cauchy principal value of an integral of f(x)/(x - c)). The C library, C#, Java, Python, Perl, MATLAB and Octave, R and Fortran have them too. COBOL and Excel cannot (they need a callback).
- Python: the workflow `wheels.yml` builds a source package and wheels for free-threaded Python 3.14t, as artifacts named `extra-*` (not published). The pyo3 module has the features `abi3` (default) and `free-threaded`.
- Go: new functions `OouraSin`, `OouraCos`, `FilonSin` and `FilonCos` for integrals of oscillating functions.
- WebAssembly and JavaScript: new functions `oouraSin`, `oouraCos`, `filonSin`, `filonCos` and `cubature` in `quad.f64` and `quad.f32`.
- Rust: new functions in `sampled` for measured data: `weights_trapezoid_x`, `cumulative_trapezoid`, `cumulative_trapezoid_x`, `weights_simpson_x`, `simpson_x`, `cumulative_simpson_x`, `weights_between`, `trapezoid_x_u`, `simpson_x_u`, `trapezoid_xy_u`, `integral_u_cov`, `integral_u_with_common` and `peak_area_with_baseline` (weights, running integrals, Simpson for uneven spacing, exact uncertainty of the area). No other language has them yet.
- Go: new function `QAGP` (integral with known rough points). Ada: new functions `Qags` and `Qagi` in `Ricemath_Quad.Generic_Qags` (adaptive integrals with extrapolation, finite and infinite ranges).
- Fortran: a user page `fortran/README.md` with an example, the error codes and each function. The gate now builds and runs all tests of `fortran/` and the example, and fails when `gfortran` or `fpm` is missing. Six wrong expectations of `fortran/test/test_calls.f90` are corrected (one sample gives area 0). COBOL has no new function: `qagp` needs a callback, which COBOL cannot pass.
- C library: the release has archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 (Linux and Windows). The normal archives stay baseline.
- C library: new exports `rm_quad_ooura_sin`, `rm_quad_ooura_cos`, `rm_quad_filon_sin`, `rm_quad_filon_cos`, `rm_quad_cubature`, `rm_quad_triangle_sym2`, `rm_quad_tetrahedron_sym2`, `rm_quad_triangle_gauss` and `rm_quad_tetrahedron_gauss`, each for `double` and `float`. The other languages do not have them yet.
- Rust: new module `cubature` with `cubature` (adaptive integral over a box of 2 to 8 dimensions), `nested2`, `nested3`, `triangle_sym2`, `tetrahedron_sym2`, `triangle_gauss`, `tetrahedron_gauss`, `genz_malik_rule` and `genz_malik_box`. No other language has them yet.
- Rust: new functions `ooura_sin`, `ooura_cos` (integrals of f(x) sin(wx) and f(x) cos(wx) from 0 to infinity) and `filon_sin`, `filon_cos` (the same on a finite range). No other language has them yet.
- The SIMD kernels now need the `simd` feature. A default build uses plain scalar code and has no unsafe code.
- A C library (static and shared) with a header and 36 functions. It gives the same results as the Rust library, bit for bit. Build it from a checkout of this repository.
- C# and .NET: the NuGet package `RiceMath.Quad` holds the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The workflow `nuget.yml` builds and tests it and keeps the artifact `nuget-package`; it publishes nothing.

## Rust: `ricemath-quad` and Python: `pyrmathquad` 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

## JavaScript and TypeScript: `@ricemath/quad` 0.1.1 (2026-12-11)

- First release on npm. It is a WebAssembly module with a JavaScript wrapper. It gives the same results as the Rust library, bit for bit.

## Python: `pyrmathquad` 0.1.1 (2026-12-10)

- First release on PyPI. It gives Python code the integration functions of the Rust library.

## Rust: `ricemath-quad` 0.1.1 (2026-12-08)

- The version number is now 0.1.1. The functions are the same as in 0.1.0.

## Rust: `ricemath-quad` 0.1.0 (2026-12-08)

- First release of the Rust crate `ricemath-quad`.
- Shared types: `Float` (`f32` and `f64`), `Options`, `Integral`, `Status`, `Error` and a workspace that you own. The crate needs no allocation and has no unsafe code.
- Fixed rules: `gauss_legendre` (27 orders) and `gauss_kronrod` (six QUADPACK pairs).
- Adaptive integration: `qag`, `qags` and `qagi`, with `EpsilonTable::push` for extrapolation.
- Double exponential integration: `tanh_sinh`, `exp_sinh` and `sinh_sinh`.
- Classic integration: `romberg` and `adaptive_simpson`.
- Measured data: `trapezoid`, `trapezoid_x` and `simpson`.
- Results are checked against independent high-precision references. The [validation report](docs/validation-report.json) shows the counts.
