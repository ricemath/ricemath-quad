# Worker notes: demand-e94e8e7c151c45ecb848c49ac7ce50c3

- Goal: resolve the single merge conflict in capi/tests/smoke.c (merge of origin/dev-002) so the gate passes.
- Conflict is in the PRECISION macro: HEAD declares `const T y[]`/`const T x[]`, dev-002 declares `T y[]`/`T x[]`.
- Plan: check the C header signatures for trapezoid/simpson, keep the side that compiles cleanly, remove all markers, run the C smoke test.
- Header (capi/include/ricemath_quad.h) takes `const double *` for trapezoid/simpson, so the HEAD `const T y[]`/`const T x[]` is kept. Conflict markers removed; grep finds none left in the worktree.
- Syntax check of capi/tests/smoke.c with the gate's strict C99 flags was refused by the permission check (not retried). The smoke test has not been compiled or run here.
- Not committed: the launcher commits the resolved tree.
- Last line: resolution written; the compile and run of capi/tests/smoke.c remain unverified on this machine.
