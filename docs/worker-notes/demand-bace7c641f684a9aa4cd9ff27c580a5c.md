Continue the existing tanh-sinh implementation and reproduce the retained replay failure.
Read the plan, provenance rules, implementation, and replay contract before changing code.
Keep changes within the task module/tests/spec plus this required worker record.
Run focused tests and the declared gate; preserve generated fixtures and shared helpers.
Reproduced replay_f64: chebw.full loses about 2.1e-8 at rounded endpoints; chebw.half exhausts its budget. Plan a local power-law continuation below a well-resolved endpoint distance, then verify replay and shifted singularity cases.
Focused tests pass (5/5, 0.03s), including both replay types and new shifted algebraic endpoint tests. Restricted continuation to stable powers at nonzero endpoints after the initial fit incorrectly approximated logarithmic tails; next check budget boundaries and full gate.
