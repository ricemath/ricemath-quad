"""Given numeric types, when dispatched, then native precision and safety agree."""

import inspect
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
    expect(quad.gauss_legendre(lambda _: 1.0, 2**53 + 1, 2**53 + 1, 3) == 0.0)
    with pytest.raises(ZeroDivisionError):
        Fraction(1, 0)


@pytest.mark.parametrize("value", [True, [True, 1.0]])
def test_boolean_refused(value: object) -> None:
    """Given a boolean real input, when converted, then it is refused."""
    with pytest.raises(TypeError, match="bool"):
        quad.trapezoid([0.0, 1.0], value) if value is True else quad.trapezoid(value, 1.0)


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
    reference = plain.__wrapped__
    bound = inspect.signature(reference).bind(**arguments)
    bound.apply_defaults()
    expect(plain(**arguments) == reference(*bound.arguments.values()))
    bound_single = inspect.signature(single.__wrapped__).bind(**arguments)
    bound_single.apply_defaults()
    expected = single.__wrapped__(*bound_single.arguments.values())
    expect(single(**arguments) == expected)
    converted = {k: _as_single(v) for k, v in arguments.items()}
    # Counts and callbacks are ignored by dispatch; all example real literals are floats.
    expect(plain(**converted) == expected)
