Resolved CHANGELOG.md merge conflict: kept both bullets (C bindings line + principal_value line), one copy of Rust sampled line.
Scope findings (src/sampled.rs, spec/<sampled>.yaml) identical to dependency head 9b69667: not our change; no undo needed.
Fixed fmt/clippy/lint in capi/src/lib.rs and capi/tests/sampled_replay.rs; rerunning gate.
Fixed ANN401 in python/pyrmathquad/_uncertain.py; rerunning gate.
test_package fixed via __signature__; rerunning gate.
parity test now includes _uncertain.exports; rerun gate
pyo3 clippy fix; rerun gate
MATLAB generator skips the 13 sampled exports (NOT_OFFERED); rerun gate
tools/gate.sh: GATE GREEN. Done.
