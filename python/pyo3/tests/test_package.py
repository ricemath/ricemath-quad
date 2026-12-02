#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the compiled package, when inspected, then stubs and metadata agree."""

import ast
import inspect
import tomllib
from pathlib import Path

import ricemath_quad_pyo3 as quad

ROOT = Path(__file__).resolve().parents[1]


def test_public_stubs() -> None:
    """Given public names, when signatures are inspected, then stubs cover each name."""
    tree = ast.parse((ROOT / "ricemath_quad_pyo3.pyi").read_text())
    nodes = {n.name: n for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))}
    annotated = {n.target.id for n in tree.body if isinstance(n, ast.AnnAssign)}
    for name in (n for n in dir(quad) if not n.startswith("_")):
        assert name in nodes or name in annotated
        value = getattr(quad, name)
        if inspect.isbuiltin(value):
            args = [a.arg for a in nodes[name].args.args]
            assert list(inspect.signature(value).parameters) == args
    assert "__version__" in annotated


def test_version() -> None:
    """Given Cargo metadata, when imported, then the Python version equals the crate version."""
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    assert quad.__version__ == version


def test_package_lock() -> None:
    """Given the package lock, when inspected, then only authorized registry crates occur."""
    root = ROOT.parents[1]
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]
    base = tomllib.loads((root / "Cargo.lock").read_text())["package"]
    allowed = set(
        "heck libc once_cell portable-atomic proc-macro2 pyo3 pyo3-build-config "
        "pyo3-ffi pyo3-macros pyo3-macros-backend quote syn target-lexicon "
        "unicode-ident".split()
    )
    allowed.update(p["name"] for p in base if "source" in p)
    assert {p["name"] for p in lock if "source" in p} == allowed
    manifest = tomllib.loads((root / "Cargo.toml").read_text())
    assert manifest["workspace"]["exclude"] == ["python/pyo3"]
