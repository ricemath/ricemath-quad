Implement qagp from the existing qags loop and the permitted QUADPACK algorithm.
Start with failing tests, generate independent oracle data, and retain qags behavior.
Update the named specification and validation pages, then run focused tests and the gate.
The initial Rust test failed because qagp is absent. Added partition initialization and a shared adaptive loop with level-based extrapolation for qagp; qags retains its width-based path.
Oracle f64/f32 replays now pass after correcting the child-level error update. Finishing lint cleanup and the validation report/page integration before the complete gate.
Focused qagp, qags and validation-page tests all pass; targeted clippy and generator ruff pass. Generated the report and page; starting the full project gate.
The full gate has passed fixture integrity, specs, rustdoc shape, formatting, workspace clippy and lint-standard checks; remaining gate checks are running.
Workspace compilation completed and core tests are running. New qagp tests take 0.01 seconds; the independent generator was rerun successfully after ruff cleanup.
