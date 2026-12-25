#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the wheel built by the gate, when inspected, then tag, files and version agree."""

import tomllib
import zipfile
from pathlib import Path
from unittest import TestCase

import pytest

expect = TestCase().assertTrue
ROOT = Path(__file__).resolve().parents[3]


def wheel_names(folder: str) -> tuple[Path, list[str]]:
    """Return the one wheel in folder and its file names."""
    wheels = list((ROOT / folder).glob("*.whl"))
    expect(len(wheels) == 1, f"expected one wheel in {folder}, found {wheels}")
    expect("-cp311-abi3-" in wheels[0].name, wheels[0].name)
    with zipfile.ZipFile(wheels[0]) as archive:
        return wheels[0], archive.namelist()


def has_module(names: list[str]) -> bool:
    """Return True when names hold exactly one compiled pyrmathquad._native_pyo3."""
    module = [
        n
        for n in names
        if n.startswith("pyrmathquad/_native_pyo3") and n.endswith((".so", ".pyd"))
    ]
    return len(module) == 1


def test_wheel_content() -> None:
    """Given the one pyo3 wheel built by the gate, then it holds the module with the version."""
    wheel, names = wheel_names("target/pyo3/wheels")
    expect(has_module(names), f"extension module missing in {names}")
    manifest = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text())
    expect(wheel.name.split("-")[1] == manifest["package"]["version"], wheel.name)


def test_published_wheel_content() -> None:
    """Given the pyrmathquad wheel of the gate wheel step, then it holds module, stub and ctypes."""
    if not list((ROOT / "target/wheels").glob("pyrmathquad-*.whl")):
        pytest.skip("the gate wheel step did not build target/wheels")
    _, names = wheel_names("target/wheels")
    expect(has_module(names), f"extension module missing in {names}")
    expect("pyrmathquad/__init__.pyi" in names, str(names))
    expect("pyrmathquad/py.typed" in names, str(names))
    expect("pyrmathquad/_native.py" in names, "the ctypes layer is the fallback")
