Inspect the existing fixture replay implementation and the reported unused-code findings.
Keep changes within the authorized Python replay paths and preserve the public API.
Run focused lint and replay checks, then the declared project gate.
Reproduced the vulture findings; replaced reflective result unpacking with explicit record construction and reused the callable name in its docstring.
All 32 package tests passed in 0.76 seconds, including 986 fixture-call replay lines; ruff formatting corrected before the full gate.
