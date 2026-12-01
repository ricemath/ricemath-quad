# Copyright (c) 2026 Kevin J. Rice
#!/usr/bin/env python3
"""Given package metadata, when inspected, then public contracts agree."""

import ast
import inspect
import os
import subprocess
import sys
import unittest
from pathlib import Path

import ricemath_quad as quad

EXPECT = unittest.TestCase()
ROOT = Path(__file__).resolve().parents[2]


def test_public_stubs() -> None:
    """Given exports, when inspecting stubs, then names and parameter names match."""
    tree = ast.parse((ROOT / "python/ricemath_quad/__init__.pyi").read_text())
    declarations = {
        node.name: node for node in tree.body if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    for name in quad.__all__:
        node = declarations[name]
        if isinstance(node, ast.FunctionDef):
            EXPECT.assertTrue(
                list(inspect.signature(getattr(quad, name)).parameters)
                == [argument.arg for argument in node.args.args]
            )
    EXPECT.assertTrue((ROOT / "python/ricemath_quad/py.typed").is_file())
    EXPECT.assertTrue(
        all("#" + " noqa" not in path.read_text() for path in (ROOT / "python").rglob("*.py"))
    )


def test_metadata() -> None:
    """Given native helpers, when queried, then documented orders and version agree."""
    version = next(
        line.split(chr(34))[1]
        for line in (ROOT / "Cargo.toml").read_text().splitlines()
        if line.startswith("version = ")
    )
    EXPECT.assertTrue(quad.__version__ == version)
    EXPECT.assertTrue(quad.gauss_legendre_orders() == (*range(1, 21), 24, 32, 40, 48, 64, 96, 128))
    EXPECT.assertTrue([quad.pair_points(i) for i in range(7)] == [0, 15, 21, 31, 41, 51, 61])


def test_missing_library(tmp_path: Path) -> None:
    """Given an absent override, when importing, then a useful loader error appears."""
    missing = tmp_path / "missing.so"
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_quad"],
        env={**os.environ, "RICEMATH_QUAD_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    EXPECT.assertTrue(result.returncode != 0)
    EXPECT.assertTrue("LibraryNotFoundError" in result.stderr)
    EXPECT.assertTrue(str(missing) in result.stderr)
    EXPECT.assertTrue("target/release" in result.stderr)
