#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given buffer batches, when integrated, then scalar bits and faults agree."""

import csv
import math
from array import array
from pathlib import Path
from unittest import TestCase

import pytest
from pyrmathquad import _native_pyo3 as quad  # pyright: ignore[reportMissingModuleSource]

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

    getattr(quad, "gauss_legendre_batch" + suffix)(
        f, memoryview(a), b, order, out, codes
    )
    scalar = getattr(quad, "gauss_legendre" + suffix)
    expected = array(fmt, [scalar(lambda x: x * x * x - x, 0, c, order) for c in b])
    expect(out.tobytes() == expected.tobytes() and not any(codes))


@pytest.mark.parametrize(("fmt", "suffix"), [("d", ""), ("f", "_f32")])
@pytest.mark.parametrize("lanes", [0, 1, 63, 64, 65, 200])
def test_samples(fmt: str, suffix: str, lanes: int) -> None:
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
    for (rule, size), group in groups.items():
        rows = [group[i % len(group)] for i in range(lanes)]
        y = array(fmt, [ys[i] for i in range(size) for ys, _ in rows])
        dx = array(fmt, [d for _, d in rows])
        out, code = array(fmt, [0] * len(rows)), array("i", [0] * len(rows))
        getattr(quad, rule + "_batch" + suffix)(memoryview(y), len(rows), dx, out, code)
        expected = array(
            fmt, [getattr(quad, rule + suffix)(array(fmt, ys), d) for ys, d in rows]
        )
        expect(out.tobytes() == expected.tobytes() and not any(code))


@pytest.mark.parametrize(("fmt", "suffix"), [("d", ""), ("f", "_f32")])
def test_faults(fmt: str, suffix: str) -> None:
    """Given malformed buffers or callbacks, when called, then outputs stay untouched."""
    gl, sample = [
        getattr(quad, name + suffix)
        for name in ("gauss_legendre_batch", "simpson_batch")
    ]
    a, out, code = array(fmt, [0]), array(fmt, [SENTINEL]), array("i", [SENTINEL])

    marker = RuntimeError("callback")

    def fail(*_args: object) -> list[float]:
        raise marker

    for i, argument in enumerate(("b", "out_value", "out_code")):
        args = [a, a, out, code]
        args[i + 1] = array("i" if i == NONFINITE else fmt)
        with pytest.raises(quad.LengthMismatchError) as caught:
            gl(fail, args[0], args[1], 5, args[2], args[3])
        expect(vars(caught.value) == {"argument": argument, "expected": 1, "found": 0})
    for y, series in [(a, 0), (a, 2)]:
        buffers = [array(t, [0] * series) for t in (fmt, "i")]
        with pytest.raises(quad.SampleLayoutError) as caught:
            sample(y, series, array(fmt, [1] * series), *buffers)
        expect((caught.value.len, caught.value.series) == (1, series))
    strided = memoryview(array(fmt, range(4)))[::2]
    for bad in (
        memoryview(out).toreadonly(),
        array("f" if fmt == "d" else "d", [0]),
        strided,
    ):
        with pytest.raises(BufferError):
            gl(fail, a, a, 5, bad, code)
    for callback, exception in [
        (lambda *_: [], ValueError),
        (lambda *_: ["bad"], TypeError),
    ]:
        with pytest.raises(exception):
            gl(callback, a, array(fmt, [1]), 5, out, code)
    with pytest.raises(RuntimeError):
        gl(fail, a, array(fmt, [1]), 5, out, code)
    with pytest.raises(quad.LengthMismatchError) as caught:
        sample(a, 1, array(fmt), out, code)
    expect(vars(caught.value) == {"argument": "dx", "expected": 1, "found": 0})
    expect(out[0] == SENTINEL and code[0] == SENTINEL)
    gl(lambda *_: [math.nan], a, array(fmt, [1]), 5, out, code)
    expect(
        math.isnan(out[0])
        and code[0] == NONFINITE
        and isinstance(quad.batch_kernel(), str)
    )
