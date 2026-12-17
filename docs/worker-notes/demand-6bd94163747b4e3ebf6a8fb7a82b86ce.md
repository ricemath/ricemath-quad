Plan: continue R package in r/; the gate exits 1 (review findings: MATLAB mex build fails with _FORTIFY_SOURCE, node tests fail 20).
Why: rlang/bin on PATH probably shadows the system gcc with a conda compiler. Reproduce via tools/gate.sh and fix.
Moved rlang/bin to PATH end (conda gcc broke mex build); node prerequisite tests 80/80. Running full gate.
