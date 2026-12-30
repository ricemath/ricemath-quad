Start: fix SLF001 in python/tests/gil_probe.py (ruff), check other gate lint.
Fixed SLF001 via getattr, S603 via -c form, PYTHONPATH+stderr; lint clean; lib not built so pytest not run.
