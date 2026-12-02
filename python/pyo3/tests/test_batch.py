#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given buffer batches, when integrated, then scalar bits and faults agree."""

import csv
import math
from array import array
from pathlib import Path
from unittest import TestCase

import pytest
import ricemath_quad_pyo3 as quad

expect = TestCase().assertTrue
CHUNK, SENTINEL, NONFINITE = 64, 42, 2


@pytest.mark.parametrize(("fmt", "suffix"), [("d", ""), ("f", "_f32")])
@pytest.mark.parametrize("lanes", [0, 1, 63, 64, 65, 200])
@pytest.mark.parametrize("order", [5, 20])
def test_gauss(fmt: str, suffix: str, lanes: int, order: int) -> None:
    """Given chunk boundaries, when batched, then each lane equals scalar bits."""
    a, b = array(fmt, [0] * lanes), array(fmt, range(1, lanes + 1))
    out, codes = array(fmt, [0] * lanes), array("i", [0] * lanes)

    def f(first: int, xs: list[float]) -> list[float]:
        expect(first % CHUNK == 0 and len(xs) <= CHUNK)
        return [x * x * x - x for x in xs]

    getattr(quad, "gauss_legendre_batch" + suffix)(f, memoryview(a), b, order, out, codes)
    expected = array(
        fmt,
        [getattr(quad, "gauss_legendre" + suffix)(lambda x: x * x * x - x, 0, c, order) for c in b],
    )
    expect(out.tobytes() == expected.tobytes() and not any(codes))


@pytest.mark.parametrize(("fmt", "suffix"), [("d", ""), ("f", "_f32")])
def test_samples(fmt: str, suffix: str) -> None:
    """Given sampled fixtures grouped by length, when batched, then scalar bits agree."""
    path = Path(__file__).resolve().parents[3] / f"tests/fixtures/samples{suffix}.tsv"
    groups = {}
    for row in csv.DictReader(
        (s for s in path.read_text().splitlines() if not s.startswith("#")),
        delimiter="\t",
    ):
        if row["rule"] != "trapezoid_x":
            ys = list(map(float, row["ys"].split(",")))
            groups.setdefault((row["rule"], len(ys)), []).append((ys, float(row["dx"])))
    for (rule, size), rows in groups.items():
        y = array(fmt, [ys[i] for i in range(size) for ys, _ in rows])
        dx = array(fmt, [d for _, d in rows])
        out, code = array(fmt, [0] * len(rows)), array("i", [0] * len(rows))
        getattr(quad, rule + "_batch" + suffix)(memoryview(y), len(rows), dx, out, code)
        expected = array(fmt, [getattr(quad, rule + suffix)(array(fmt, ys), d) for ys, d in rows])
        expect(out.tobytes() == expected.tobytes() and not any(code))


def test_faults() -> None:
    """Given malformed buffers or callbacks, when called, then outputs stay untouched."""
    a, out, code = array("d", [0]), array("d", [SENTINEL]), array("i", [SENTINEL])

    def fail(*_args: object) -> list[float]:
        pytest.fail("shape fault called callback")

    for argument, args in [
        ("b", (a, array("d"), out, code)),
        ("out_value", (a, a, array("d"), code)),
        ("out_code", (a, a, out, array("i"))),
    ]:
        with pytest.raises(quad.LengthMismatchError) as caught:
            quad.gauss_legendre_batch(fail, args[0], args[1], 5, args[2], args[3])
        expect(
            (caught.value.argument, caught.value.expected, caught.value.found) == (argument, 1, 0),
        )
    for y, series in [(a, 0), (a, 2)]:
        with pytest.raises(quad.SampleLayoutError) as caught:
            quad.simpson_batch(
                y,
                series,
                array("d", [1] * series),
                array("d", [0] * series),
                array("i", [0] * series),
            )
        expect((caught.value.len, caught.value.series) == (1, series))
    for bad in (
        memoryview(out).toreadonly(),
        array("f", [0]),
        memoryview(array("d", [0] * 4))[::2],
    ):
        with pytest.raises(BufferError):
            quad.gauss_legendre_batch(fail, a, a, 5, bad, code)
    for callback, exception in [(lambda *_: [], ValueError), (lambda *_: ["bad"], TypeError)]:
        with pytest.raises(exception):
            quad.gauss_legendre_batch(callback, a, array("d", [1]), 5, out, code)
    expect(out[0] == SENTINEL and code[0] == SENTINEL)
    quad.gauss_legendre_batch(lambda *_: [math.nan], a, array("d", [1]), 5, out, code)
    expect(math.isnan(out[0]) and code[0] == NONFINITE and isinstance(quad.batch_kernel(), str))
