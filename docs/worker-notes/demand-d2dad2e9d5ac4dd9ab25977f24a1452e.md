I will inspect the missing-tool tests and the package validation path to reproduce the retained failure.
I will preserve fail-fast gate checks while making repository-only tests safe in an unpacked package.
I will run focused Rust tests and the relevant package check; the full gate is reserved for the factory.
The failure comes from repository-only gate tests sourcing a script excluded from the crate; I will require it in repository mode and allow standalone package tests to return early.
Reproduced both failures with the test binary outside the repository. Added a repository-mode assertion and standalone-package early return; the exact cargo package check is blocked by the offline cache lacking ricemath-core 0.1.3.
Focused verification is running: standalone crate mode, required repository prerequisites, Rust lint/format checks, and the Node gate prerequisite regression suite.
