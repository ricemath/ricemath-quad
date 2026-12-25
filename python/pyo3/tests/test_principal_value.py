# Copyright (c) 2026 Kevin J. Rice
"""Given the principal value reference rows, when replayed, then values agree with the Rust test."""

import math
from collections.abc import Callable, Iterator
from pathlib import Path

import pyrmathquad as quad
import pytest

ROWS = Path(__file__).resolve().parents[3] / "tests/fixtures/principal_value.tsv"
EXPECTED_INVALID = 5
MIN_VALID = 30


def family(kind: str, n: int) -> Callable[[float], float]:
    """Return the integrand of one fixture family."""
    return {
        "const": lambda _: 1.0,
        "pow": lambda x: x**n,
        "exp": math.exp,
    }.get(kind, lambda x: 1.0 / (1.0 + x * x))


def rows() -> Iterator[tuple[str, str, int, list[float], str]]:
    """Yield the data rows of the fixture, with numbers parsed."""
    for line in ROWS.read_text().splitlines():
        if line.startswith(("#", "routine")):
            continue
        p = line.split("\t")
        yield p[0], p[1], int(p[2]), [float(v) for v in p[3:9]], p[9]


def call(
    routine: str, f: Callable[[float], float], v: list[float], options: quad.Options
) -> quad.Integral:
    """Call the routine of a row."""
    a, b, c = v[0], v[1], v[2]
    if routine == "cpv":
        return quad.cauchy_pv(f, a, b, c, 200, options)
    return quad.cauchy_pv_infinite(f, c, 200, options)


def test_rows_agree_with_the_reference() -> None:
    """Given every row, when called, then the value is within 4 times the tolerance."""
    valid = invalid = 0
    for routine, kind, n, v, expect in rows():
        options = quad.Options(v[4], v[5], 200000)
        f = family(kind, n)
        if expect == "invalid":
            with pytest.raises(quad.QuadError):
                call(routine, f, v, options)
            invalid += 1
            continue
        r = call(routine, f, v, options)
        want = v[3]
        tolerance = 4 * max(v[4], v[5] * abs(want)) + 1e-12 * max(1.0, abs(want))
        assert abs(r.value - want) <= tolerance, (routine, kind, v, r.value)
        assert r.abserr >= abs(r.value - want)
        valid += 1
    assert valid >= MIN_VALID
    assert invalid == EXPECTED_INVALID


def test_plain_call_and_float() -> None:
    """Given f = 1 on 0 to 1 with the pole at 0.25, when called, then the value is ln 3."""
    assert quad.cauchy_pv(lambda _: 1.0, 0.0, 1.0, 0.25).value == pytest.approx(
        math.log(3), abs=1e-9
    )
    r = quad.cauchy_pv_f32(lambda _: 1.0, 0.0, 1.0, 0.25)
    assert r.value == pytest.approx(math.log(3), abs=1e-4)
    r = quad.cauchy_pv_infinite_f32(lambda x: 1.0 / (1.0 + x * x), 0.0)
    assert r.value == pytest.approx(0.0, abs=1e-4)


def test_callback_error_does_not_cross_the_c_call() -> None:
    """Given a callback that raises, when called, then the same exception comes out."""

    def boom(_: float) -> float:
        message = "boom"
        raise ValueError(message)

    with pytest.raises(ValueError, match="boom"):
        quad.cauchy_pv(boom, 0.0, 1.0, 0.5)
    with pytest.raises(ValueError, match="boom"):
        quad.cauchy_pv_infinite(boom, 0.5)
