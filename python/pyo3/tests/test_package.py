#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the compiled package, when inspected, then stubs and metadata agree."""

import ast
import inspect
import tomllib
from pathlib import Path
from unittest import TestCase

from pyrmathquad import _native_pyo3 as quad  # pyright: ignore[reportMissingModuleSource]

expect = TestCase().assertTrue
ROOT = Path(__file__).resolve().parents[1]


def test_public_stubs() -> None:
    """Given public names, when signatures are inspected, then stubs cover each name."""
    tree = ast.parse((ROOT.parent / "pyrmathquad" / "_native_pyo3.pyi").read_text())
    nodes = {n.name: n for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))}
    annotated = {n.target.id for n in tree.body if isinstance(n, ast.AnnAssign)}
    for name in (n for n in dir(quad) if not n.startswith("_")):
        expect(name in nodes or name in annotated)
        value = getattr(quad, name)
        if isinstance(nodes.get(name), ast.FunctionDef):
            expect(callable(value), name)
            args = [a.arg for a in nodes[name].args.args]
            expect(list(inspect.signature(value).parameters) == args)
    expect("__version__" in annotated)


def test_version() -> None:
    """Given Cargo metadata, when imported, then the Python version equals the crate version."""
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    expect(quad.__version__ == version)


def test_package_lock() -> None:
    """Given the package lock, when inspected, then only authorized registry crates occur."""
    root = ROOT.parents[1]
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]
    base = tomllib.loads((root / "Cargo.lock").read_text())["package"]
    allowed = {
        "heck",
        "libc",
        "once_cell",
        "portable-atomic",
        "proc-macro2",
        "pyo3",
        "pyo3-build-config",
        "pyo3-ffi",
        "pyo3-macros",
        "pyo3-macros-backend",
        "quote",
        "syn",
        "target-lexicon",
        "unicode-ident",
    }
    allowed.update(p["name"] for p in base if "source" in p)
    expect({p["name"] for p in lock if "source" in p} == allowed)
    manifest = tomllib.loads((root / "Cargo.toml").read_text())
    expect(manifest["workspace"]["exclude"] == ["python/pyo3"])
