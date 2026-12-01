I will write the first common-task guide pages using the README links and repository specs.
I will copy each Rust example into the documentation example tests and check it through the public API.
I will keep changes within the guide pages, example tests, and this required work record.
I will run focused tests and the declared gate before handing in the work.
Read the plan, README, specs, validation report, and gate; selected the first four README topics and will test page presence and example parity before writing them.
- 2026-12-01T19:01:46Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-65e7b9586a974af5b71f3ce51ff57aeb.md, tests/doc_examples.rs.
Confirmed the new guide contract test fails when pages are absent; wrote four pages with repository-sourced validation counts and copied their Rust blocks into tests. Checking formatting and example parity next.
All four numerical examples pass; parity checks exposed rustfmt differences, then the infinite guide exceeded the page-length check after synchronization. Shortening prose spacing while the gate runs.
The focused suite passes all 10 tests, including edge cases; all guide links resolve and pages stay under 70 lines. The gate passed Rust workspace tests and report comparison; remaining platform checks are running.
The gate passed Rust, no_std, C, and WebAssembly checks but Go could not write its external cache; rerunning with writable target/ cache paths. The existing sampled.rs lint-baseline mismatch was reported without stopping the gate.
The rerun passes all documentation tests in std and no_std modes; dedicated clippy also passes. Waiting for the gate's language-binding and Go checks with writable caches.
Go build and formatting passed, but staticcheck also uses an external cache. Redirecting XDG_CACHE_HOME into target/ for the final gate rerun; no repository configuration changed.
The final rerun again passed Rust, C, WebAssembly, and Go build/format checks; Go static analysis is running with all known cache paths writable.
- 2026-12-01T19:07:18Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/guide/gauss-legendre-gauss-kronrod-quadrature.md, docs/guide/integrate-function-finite-interval.md, docs/guide/integrate-function-infinite-interval.md, docs/guide/integrate-sampled-data.md, docs/worker-notes/demand-65e7b9586a974af5b71f3ce51ff57aeb.md, tests/doc_examples.rs.
Go static analysis reports zero issues; race tests and benchmarks passed. The gate is running cross builds before its final Python checks.
Finished: four guides and all runnable examples are written; 10 documentation tests, link checks, and clippy pass. The full gate completed with GATE GREEN using writable caches; the pre-existing sampled.rs lint-baseline finding remains reported.
