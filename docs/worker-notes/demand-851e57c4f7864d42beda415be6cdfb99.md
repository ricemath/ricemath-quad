# demand-851e57c4 notes
- pyright reportInvalidTypeForm at fresh_points.py:115: mpmath's `mpf` is a module variable (mp.mpf), not a class.
- Plan: annotate with the real class `mpmath.ctx_mp_python._mpf` under TYPE_CHECKING; run pyright and the gate.
