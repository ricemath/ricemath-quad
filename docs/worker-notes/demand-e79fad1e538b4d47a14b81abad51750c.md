I will inspect the uncertainty APIs and their existing tests for the audit point.
I will add a deterministic Monte Carlo comparison that can detect an incorrect derivative.
I will preserve generated fixtures and use only existing repository sources.
I will run the focused Rust tests, page checks, formatting and clippy; the factory runs the full gate.
The CodeGraph index is empty. Existing uncertainty tests use hand cases, with no Monte Carlo comparison; I am checking the independent, covariance, common and coordinate APIs.
- 2026-12-31T08:29:47Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-e79fad1e538b4d47a14b81abad51750c.md.
Added four fixed-seed Monte Carlo tests and a changelog part; focused compilation is running. The simulation does not use production uncertainty or weight routines.
The first compile found an ambiguous float type in the exact-input test; an explicit f64 input fixed it. All 19 focused tests now pass, including four Monte Carlo tests in 0.49 seconds. Page and joined-part checks pass; clippy is running.
Both default and no-default-features focused suites pass (19 and 16 tests); Monte Carlo runtime is 0.49 seconds and 0.61 seconds respectively. Workspace clippy with warnings denied, formatting, page checks and their self-test, joined parts, fixture integrity, function-doc lint and user-text checks pass.
Finished: the audit point is corrected with deterministic independent simulations and edge cases. No production algorithm, dependency or generated fixture changed. Full gate is deferred to the factory as required.
