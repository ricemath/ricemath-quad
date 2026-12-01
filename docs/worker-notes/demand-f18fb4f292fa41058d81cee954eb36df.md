Repair attempt: fix the reported Python typing and unused-attribute findings.
Preserve the existing fixture replay behavior and task scope.
Run focused lint and replay tests, then the declared project gate.
CodeGraph index has no Python entries; inspected the named files directly. Typing failures come from dynamic record lookup and scalar/structure unions; replacing these with explicit dataclasses and narrowing.
Explicit immutable dataclasses now replace runtime type lookup; ctypes structures are narrowed and catalog length uses CFUNCTYPE. Checking all Python tests against generated catalog next.
