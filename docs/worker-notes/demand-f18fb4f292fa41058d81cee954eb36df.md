Repair attempt: fix the reported Python typing and unused-attribute findings.
Preserve the existing fixture replay behavior and task scope.
Run focused lint and replay tests, then the declared project gate.
CodeGraph index has no Python entries; inspected the named files directly. Typing failures come from dynamic record lookup and scalar/structure unions; replacing these with explicit dataclasses and narrowing.
Explicit immutable dataclasses now replace runtime type lookup; ctypes structures are narrowed and catalog length uses CFUNCTYPE. Checking all Python tests against generated catalog next.
Focused Python step passed: 32 tests, 986 catalog calls, 1.83 seconds including clippy/build/generation. Pyright reports zero errors; final formatting and full gate follow.
