Implement the Go workspace, QAG, Romberg, and adaptive fixture replay in the five assigned Go files.
Read the plan and Rust references, then write failing tests before implementation.
Preserve Rust numerical operation order and validate with focused Go tests and the project gate.
The launcher manages commits; no git writes will be performed.
Read Rust algorithms and replay contracts; wrote the adaptive and workspace tests first. The default Go cache is read-only, so focused tests use a writable cache under /tmp.
The tests failed on the base with undefined workspace/adaptive symbols, then passed with the implementations. Both fixture types satisfy the strict tolerance check; now reducing code size and checking lint before the gate.
Split QAG refinement and Romberg extrapolation to satisfy function complexity limits; redirected the linter cache to /tmp after its default cache proved read-only. Preserving all requested input and budget cases while tightening the five-file line count.
