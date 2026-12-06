# tools/oracle

Python tools that make the node tables and the fixtures. They need mpmath, numpy, scipy and the
QUADPACK files of netlib. Use Python 3.14.4, mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3
to reproduce the checked-in fixtures. The gate does not run the generator; it checks its output
with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `rules.py` | The Gauss-Legendre and Gauss-Kronrod nodes and weights at 90 digits (mpmath), the degree checks, the comparison with the QUADPACK data statements, and the writer of `src/generated/tables.rs`. |
| `problems.py` | The catalog of test problems: each integrand once for two backends (mpmath for route O, Python floats for the float noise), the exact values, and their check against `mpmath.quad`. `tests/common/catalog.rs` is its Rust mirror. |
| `gen_fixtures.py` | Writes `src/generated/tables.rs`, the `problems`, `rules`, `cases`, `samples` and `sequences` files (f64 and `_f32`) and `MANIFEST`. Route O: mpmath at 60 digits. Route X: scipy 1.16.3 in float64. The exact rules of each file are in its header. |

Run from the repository root (about 90 seconds after installing the pinned packages):

```
python3.14 -m venv target/oracle-env
target/oracle-env/bin/python -m pip install mpmath==1.3.0 numpy==2.3.5 scipy==1.16.3
mkdir quadpack-upstream    # then download the 15 files named in PROVENANCE.md from https://netlib.org/quadpack/
nice -n 10 target/oracle-env/bin/python -I tools/oracle/gen_fixtures.py --quadpack /path/to/quadpack-upstream --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of a file here changes its sha256 in `MANIFEST`, so the gate fails until the generator
is run again. Rows do not run it and do not edit this directory.

For presentation-only table changes, retain the recorded date (`2026-11-30`) and generate
into a staging directory with `--out` and `--tables`. Compare every staged TSV byte with its
checked-in counterpart before copying the table. Refresh only changed hashes in `MANIFEST`,
keeping its paths and row counts. Verify that removing literal separators leaves every table
literal unchanged, then run the Rust formatting regression tests and fixture replay.
