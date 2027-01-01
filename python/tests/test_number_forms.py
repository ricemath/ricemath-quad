"""Given numeric types, when dispatched, then native precision and safety agree."""

import csv
import inspect
import runpy
import subprocess
import sys
from fractions import Fraction
from pathlib import Path
from unittest import TestCase

import numpy as np
import pyrmathquad as quad
import pytest

expect = TestCase().assertTrue
ROOT = Path(__file__).resolve().parents[2]


def test_generation_and_coverage() -> None:
    """Given the shared list, when checked, then every form has a binding or page reason."""
    subprocess.run(
        [sys.executable, "-I", "tools/gen_python_number_forms.py", "--check"], cwd=ROOT, check=True
    )


def test_numpy_dispatch() -> None:
    """Given only float32 inputs, when called, then all native result fields match f32."""
    result = quad.qag(lambda x: x * x, np.float32(0), np.float32(1))
    expect(result == quad.qag_f32(lambda x: x * x, 0.0, 1.0))
    expect(
        quad.simpson(np.array([0, 1, 4], dtype=np.float32), np.float32(1))
        == quad.simpson_f32([0.0, 1.0, 4.0], 1.0)
    )


def test_no_numpy_import() -> None:
    """Given no NumPy import, when the package loads, then it does not import NumPy."""
    subprocess.run(
        [sys.executable, "-c", "import sys; import pyrmathquad; assert 'numpy' not in sys.modules"],
        check=True,
    )


def test_no_exact_form() -> None:
    """Given no ratio binding, when fractions arrive, then existing float behavior remains."""
    expect(quad.trapezoid([Fraction(0), Fraction(2)], Fraction(1, 2)) == 0.5)
    arguments = (lambda _: 1.0, 2**53 + 1, 2**53 + 3, 3)
    expect(quad.gauss_legendre(*arguments) == inspect.unwrap(quad.gauss_legendre)(*arguments))
    rows = csv.DictReader((ROOT / "docs/number-forms.tsv").open(), delimiter="\t")
    rounded = {row["function"] for row in rows if row["ratio"] == "rounded"}
    expect(rounded == {"trapezoid_batch", "simpson_batch"})
    for name in rounded:
        expect(not hasattr(quad, name + "_ratio"))
    with pytest.raises(ZeroDivisionError):
        Fraction(1, 0)


@pytest.mark.parametrize("value", [True, [True, 1.0]])
def test_boolean_refused(value: float | list[float]) -> None:
    """Given a boolean real input, when converted, then it is refused."""
    with pytest.raises(TypeError, match="bool"):
        quad.trapezoid(value, 1.0) if isinstance(value, list) else quad.trapezoid([0.0, 1.0], value)


def test_f32_overflow() -> None:
    """Given a finite value beyond f32 range, when f32 is requested, then conversion fails."""
    with pytest.raises(OverflowError, match="f32"):
        quad.trapezoid_f32([0.0, 1.0], 1e40)


def _as_single(value: object) -> object:
    """Keep callbacks and counts, converting numeric entries to float32."""
    if isinstance(value, list):
        return [_as_single(v) for v in value]
    return np.float32(value) if isinstance(value, float) else value


def _check_example(name: str, arguments: dict) -> None:
    """Compare public dispatch and explicit f32 with the original backend functions."""
    plain, single = getattr(quad, name), getattr(quad, name + "_f32")
    reference = inspect.unwrap(plain)
    bound = inspect.signature(reference).bind(**arguments)
    bound.apply_defaults()
    expect(plain(**arguments) == reference(*bound.arguments.values()))
    bound_single = inspect.signature(inspect.unwrap(single)).bind(**arguments)
    bound_single.apply_defaults()
    expected = inspect.unwrap(single)(*bound_single.arguments.values())
    expect(single(**arguments) == expected)
    converted = {k: _as_single(v) for k, v in arguments.items()}
    # Counts and callbacks are ignored by dispatch; all example real literals are floats.
    expect(plain(**converted) == expected)


@pytest.mark.parametrize(
    "broken", ["f32", "page", "uncertainty", "uncertainty_page", "uniform_page"]
)
def test_coverage_rejects_missing_forms(
    broken: str, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Given a missing form or page reason, when generated, then coverage refuses it."""
    generate = runpy.run_path(str(ROOT / "tools/gen_python_number_forms.py"))["generate"]
    for name in ("docs/number-forms.tsv", "python/pyrmathquad/__init__.pyi", "python/README.md"):
        target = tmp_path / name
        target.parent.mkdir(parents=True, exist_ok=True)
        text = (ROOT / name).read_text()
        if broken == "f32" and name.endswith(".pyi"):
            text = text.replace("def trapezoid_f32(", "def missing_trapezoid_f32(")
        if broken == "uncertainty" and name.endswith(".pyi"):
            text = text.replace("def trapezoid_x_u(", "def missing_trapezoid_x_u(")
        if broken == "uncertainty_page" and name.endswith("README.md"):
            text = text.replace("`trapezoid_u`:", "`missing_trapezoid_u`:")
        if broken == "uniform_page" and name.endswith("README.md"):
            text = text.replace("`simpson_u`:", "`missing_simpson_u`:")
        if broken == "page" and name.endswith("README.md"):
            text = text.replace("`qagp`:", "`missing_qagp`:")
        target.write_text(text)
    monkeypatch.setitem(generate.__globals__, "ROOT", tmp_path)
    with pytest.raises(SystemExit, match="missing"):
        generate()


def test_mixed_types_use_f64() -> None:
    """Given mixed float32, integer and float inputs, then the original f64 call is used."""
    arguments = [np.float32(1), 3.0, 4]
    expect(
        quad.simpson(arguments, np.float32(0.1))
        == inspect.unwrap(quad.simpson)(arguments, np.float32(0.1))
    )
    with pytest.raises(TypeError, match="bool"):
        quad.trapezoid(np.array([False, True]), 1.0)
