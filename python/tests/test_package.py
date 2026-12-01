#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given package metadata, when inspected, then public contracts agree."""

import ast
import inspect
import os
import subprocess
import sys
from pathlib import Path
from unittest import TestCase

import ricemath_quad as quad

expect = TestCase().assertTrue
ROOT = Path(__file__).resolve().parents[2]


def test_public_stubs() -> None:
    """Given exports, when inspecting stubs, then names and parameter names match."""
    tree = ast.parse((ROOT / "python/ricemath_quad/__init__.pyi").read_text())
    declarations = {
        node.name: node for node in tree.body if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    imported = {
        alias.asname
        for node in tree.body
        if isinstance(node, ast.ImportFrom)
        for alias in node.names
    }
    for name in quad.__all__:
        if name in imported:
            continue
        node = declarations[name]
        if isinstance(node, ast.FunctionDef):
            expect(
                list(inspect.signature(getattr(quad, name)).parameters)
                == [argument.arg for argument in node.args.args],
            )
    expect((ROOT / "python/ricemath_quad/py.typed").is_file())
    expect(
        all("#" + " noqa" not in path.read_text() for path in (ROOT / "python").rglob("*.py")),
    )


def test_metadata() -> None:
    """Given native helpers, when queried, then documented orders and version agree."""
    version = next(
        line.split(chr(34))[1]
        for line in (ROOT / "Cargo.toml").read_text().splitlines()
        if line.startswith("version = ")
    )
    expect(quad.__version__ == version)
    expect(quad.gauss_legendre_orders() == (*range(1, 21), 24, 32, 40, 48, 64, 96, 128))
    expect([quad.pair_points(i) for i in range(7)] == [0, 15, 21, 31, 41, 51, 61])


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
    expect(result.returncode != 0)
    expect(
        all(
            text in result.stderr
            for text in ("LibraryNotFoundError", str(missing), "target/release")
        ),
    )
