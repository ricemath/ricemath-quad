#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the overhead benchmark, when run with --quick, then it prints a valid table."""

import subprocess
import sys
import time
from pathlib import Path
from unittest import TestCase

expect = TestCase().assertTrue
SCRIPT = Path(__file__).resolve().parents[1] / "bench/overhead.py"
QUICK_LIMIT_SECONDS, ROWS = 10, 4


def test_quick_run() -> None:
    """Given --quick, then the run ends in time with header, 4 positive rows and Machine line."""
    start = time.monotonic()
    done = subprocess.run(
        [sys.executable, "overhead.py", "--quick"],
        capture_output=True,
        text=True,
        check=True,
        timeout=60,
        cwd=SCRIPT.parent,
    )
    expect(time.monotonic() - start < QUICK_LIMIT_SECONDS)
    lines = done.stdout.splitlines()
    expect("| function | ctypes ns/call | pyo3 ns/call | ratio |" in lines)
    rows = [
        ln
        for ln in lines
        if ln.startswith("|") and ln[2].isalpha() and "function" not in ln
    ]
    expect(len(rows) == ROWS, done.stdout)
    for row in rows:
        cells = [c.strip() for c in row.strip("|").split("|")]
        expect(all(float(c) > 0 for c in cells[1:]), row)
    expect(any(ln.startswith("Machine:") for ln in lines))
