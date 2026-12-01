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
    package = ROOT / "python/ricemath_quad"
    for module in ("_errors", "_native", "_sampled"):
        tree.body.extend(ast.parse((package / f"{module}.py").read_text()).body)
    declarations = {
        node.name: node for node in tree.body if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    for name in quad.__all__:
        node = declarations[name]
        if isinstance(node, ast.ClassDef):
            constructors = [
                item
                for item in node.body
                if isinstance(item, ast.FunctionDef) and item.name == "__init__"
            ]
            if not constructors:
                continue
            node = constructors[0]
        parameters = [arg.arg for arg in node.args.args if arg.arg != "self"]
        expect(list(inspect.signature(getattr(quad, name)).parameters) == parameters)
    expect((ROOT / "python/ricemath_quad/py.typed").is_file())
    for path in (ROOT / "python").rglob("*.py"):
        expect("#" + " noqa" not in path.read_text())


def test_metadata() -> None:
    """Given native helpers, when queried, then documented orders and version agree."""
    manifest = (ROOT / "Cargo.toml").read_text().splitlines()
    version = next(line.split(chr(34))[1] for line in manifest if line.startswith("version = "))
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
    for text in ("LibraryNotFoundError", str(missing), "target/release"):
        expect(text in result.stderr)
