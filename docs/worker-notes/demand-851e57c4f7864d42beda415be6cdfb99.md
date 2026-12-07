# demand-851e57c4 notes
- pyright reportInvalidTypeForm at fresh_points.py:115: mpmath's `mpf` is a module variable (mp.mpf), not a class.
- Plan: annotate with the real class `mpmath.ctx_mp_python._mpf` under TYPE_CHECKING; run pyright and the gate.
- 2026-12-07T08:42:06Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-851e57c4f7864d42beda415be6cdfb99.md, tests/doc_examples.rs, tests/sverif.rs, tools/sverif/fresh_points.py.
- 2026-12-07T08:43:06Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-851e57c4f7864d42beda415be6cdfb99.md, tests/doc_examples.rs, tests/sverif.rs, tools/sverif/fresh_points.py.
- 2026-12-07T08:44:06Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-851e57c4f7864d42beda415be6cdfb99.md, tests/doc_examples.rs, tests/sverif.rs, tools/sverif/fresh_points.py.
- Done: rule_sum now returns `_mpf` (TYPE_CHECKING import); tools/gate.sh ends GATE GREEN. Pyright needed approval here, so I did not run it locally.
