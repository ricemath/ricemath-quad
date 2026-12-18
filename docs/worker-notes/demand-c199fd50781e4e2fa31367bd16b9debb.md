Plan: remove 12 lint exceptions in listed files, fix code, lower tools/lint/baseline.txt counts, run gate.
Removed Go nolint in qagi.go, quad.go (range guards). Kept Rust/C exceptions: bit contract or forbidden tests/common (AGENTS.md 2.2). Running gate.
