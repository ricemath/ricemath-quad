# Copyright (c) 2026 Kevin J. Rice
"""Given the sampled reference file, when the calls run, then values match; bad input raises."""

from pathlib import Path

import pyrmathquad as quad
import pytest

ROOT = Path(__file__).resolve().parents[2]
TOL = 1e-13


def rows(kind: str) -> list[list[str]]:
    """Read the rows of one kind from tests/data/sampled_cases.tsv, in place."""
    text = (ROOT / "tests/data/sampled_cases.tsv").read_text().splitlines()
    return [
        line.split("\t")
        for line in text
        if not line.startswith("#") and line.split("\t")[0] == kind
    ]


def nums(text: str) -> list[float]:
    """Parse a comma list."""
    return [float(v) for v in text.split(",")]


def close(got: float, want: float, scale: float) -> None:
    """Assert a relative difference of at most 1e-13 of the scale."""
    assert abs(got - want) <= TOL * scale, (got, want)


def close_all(got: list[float], want: list[float], scale: float) -> None:
    """Assert the lists agree element by element."""
    assert len(got) == len(want)
    for g, w in zip(got, want, strict=True):
        close(g, w, scale)


def test_cases_replay() -> None:
    """Given 40 generator cases, when each function runs, then it matches the reference."""
    cases = rows("case")
    assert len(cases) == 40
    for r in cases:
        x, y, uy, ux = nums(r[2]), nums(r[3]), nums(r[4]), nums(r[5])
        wt, ws = nums(r[7]), nums(r[9])
        scale = float(r[12])
        close_all(quad.weights_trapezoid_x(x), wt, max(map(abs, wt)))
        close_all(quad.weights_simpson_x(x), ws, max(map(abs, ws)))
        close(quad.simpson_x(x, y), float(r[10]), scale)
        close_all(quad.cumulative_trapezoid_x(x, y), nums(r[8]), scale)
        close_all(quad.cumulative_simpson_x(x, y), nums(r[11]), scale)
        close(quad.trapezoid_x_u(x, y, uy)[1], float(r[13]), float(r[13]))
        value, unc = quad.simpson_x_u(x, y, uy)
        close(value, float(r[10]), scale)
        close(unc, float(r[14]), float(r[14]))
        close(quad.trapezoid_xy_u(x, ux, y, uy)[1], float(r[17]), float(r[17]))
        close(
            quad.integral_u_with_common(wt, y, uy, 0.05)[1], float(r[16]), float(r[16])
        )
        if r[6] != "-":
            ref = float(r[15])
            close(quad.integral_u_cov(wt, y, nums(r[6]))[1], ref, max(ref, 1e-3))


def test_peaks_and_equal_spacing() -> None:
    """Given peak rows and a flat line, when evaluated, then areas match the reference."""
    for r in rows("peak"):
        area, unc = quad.peak_area_with_baseline(
            nums(r[2]), nums(r[3]), nums(r[4]), int(r[5]), int(r[6]), int(r[7])
        )
        close(area, float(r[8]), float(r[9]))
        close(unc, float(r[10]), float(r[10]))
    assert quad.cumulative_trapezoid([1.0, 1.0, 1.0], 0.5) == [0.0, 0.5, 1.0]
    for r in rows("between"):
        x, want = nums(r[2]), nums(r[5])
        close_all(
            quad.weights_between(x, float(r[3]), float(r[4])), want, max(map(abs, want))
        )


def test_float_and_numpy() -> None:
    """Given float32 and NumPy input, when called, then (value, uncertainty) comes back."""
    value, unc = quad.trapezoid_x_u_f32([0.0, 1.0, 3.0], [1.0, 2.0, 4.0], [0.1] * 3)
    assert abs(value - 7.5) < 1e-6
    assert abs(unc - 0.18708287) < 1e-5
    numpy = pytest.importorskip("numpy")
    value, unc = quad.trapezoid_x_u(
        numpy.array([0.0, 1.0, 3.0]), numpy.array([1.0, 2.0, 4.0]), numpy.full(3, 0.1)
    )
    assert value == 7.5
    assert isinstance(
        quad.weights_trapezoid_x(numpy.array([0.0, 1.0, 3.0])), numpy.ndarray
    )


def test_invalid_input() -> None:
    """Given equal coordinates, when integrated, then InvalidInputError is raised."""
    with pytest.raises(quad.InvalidInputError):
        quad.simpson_x([0.0, 1.0, 1.0], [1.0, 1.0, 1.0])
    with pytest.raises(quad.InvalidInputError):
        quad.trapezoid_x_u([0.0, 1.0], [1.0], [0.1, 0.1])
