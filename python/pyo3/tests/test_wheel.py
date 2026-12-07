#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the wheel built by the gate, when inspected, then tag, files and version agree."""

import tomllib
import zipfile
from pathlib import Path
from unittest import TestCase

expect = TestCase().assertTrue
ROOT = Path(__file__).resolve().parents[3]


def test_wheel_content() -> None:
    """Given the one built wheel, then it holds the module, stub and marker with the version."""
    wheels = list((ROOT / "target/pyo3/wheels").glob("*.whl"))
    expect(len(wheels) == 1, f"expected one wheel, found {wheels}")
    wheel = wheels[0]
    expect("-cp311-abi3-" in wheel.name, wheel.name)
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
    module = [
        n
        for n in names
        if n.startswith("pyrmquad/_native_pyo3") and n.endswith((".so", ".pyd"))
    ]
    expect(len(module) == 1, f"extension module missing in {names}")
    expect("pyrmquad/__init__.pyi" in names, str(names))
    expect("pyrmquad/py.typed" in names, str(names))
    expect("pyrmquad/_native.py" in names, "the ctypes layer is the fallback")
    manifest = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text())
    expect(wheel.name.split("-")[1] == manifest["package"]["version"], wheel.name)
