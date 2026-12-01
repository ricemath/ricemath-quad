Repair attempt: fix the reported Python typing and unused-attribute findings.
Preserve the existing fixture replay behavior and task scope.
Run focused lint and replay tests, then the declared project gate.
CodeGraph index has no Python entries; inspected the named files directly. Typing failures come from dynamic record lookup and scalar/structure unions; replacing these with explicit dataclasses and narrowing.
Explicit immutable dataclasses now replace runtime type lookup; ctypes structures are narrowed and catalog length uses CFUNCTYPE. Checking all Python tests against generated catalog next.
Focused Python step passed: 32 tests, 986 catalog calls, 1.83 seconds including clippy/build/generation. Pyright reports zero errors; final formatting and full gate follow.
Full gate passed Rust/C/Wasm, then stopped because the default Go cache is read-only. Re-running with GOCACHE in target/. Missing catalog correctly fails; default C library exports no catalog symbols; lockfile/header unchanged.
Final Pyright, Vulture and Ruff checks pass. Gate retry has passed Rust/C/Wasm again and is building Go with the writable cache; no source changes needed for the cache issue.
Go build advanced with GOCACHE override, but staticcheck also needs a writable cache. Retrying gate with GOCACHE, XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/.
Gate retry passed Go lint with zero issues and reached race tests/benchmarks. Python fixes remain clean; waiting for the remaining gate checks.
Complete: full gate exited 0 and ended GATE GREEN with writable Go/linter caches. All 32 Python tests passed (gate: 0.72 s); 986 catalog calls replayed; focused Python build/test step: 1.83 s. Pyright/Vulture/Ruff pass; default symbols, Cargo.lock and header checked unchanged.
