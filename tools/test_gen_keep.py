#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given a header with one more C function, when gen_keep --check runs, then it fails."""

import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def run_check(root: Path) -> int:
    """Run tools/gen_keep.py --check with root as the working folder."""
    done = subprocess.run(
        [sys.executable, "-I", str(ROOT / "tools/gen_keep.py"), "--check"],
        cwd=root,
        capture_output=True,
        check=False,
    )
    return done.returncode


def main() -> None:
    """Check the current tree, then a copy whose header has a new function."""
    assert run_check(ROOT) == 0, "keep.rs is not current"
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        for name in ("capi/include", "capi/src", "python/pyo3/src"):
            (root / name).mkdir(parents=True)
        for name in ("capi/include/ricemath_quad.h", "capi/src/catalog.rs", "python/pyo3/src/keep.rs"):
            (root / name).write_text((ROOT / name).read_text())
        header = root / "capi/include/ricemath_quad.h"
        header.write_text(header.read_text() + "\nint32_t rm_quad_new_function(void);\n")
        assert run_check(root) == 1, "a new C function must make --check fail"
    print("gen_keep check: ok", os.path.basename(__file__))


main()
