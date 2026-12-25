#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given generated inputs, when pyo3 runs, then ctypes bits and errors agree."""

import csv
import math
import struct
from pathlib import Path
from types import SimpleNamespace
from unittest import TestCase

import pytest
from pyrmathquad import _errors, _rules, _sampled
from pyrmathquad import _native_pyo3 as quad  # pyright: ignore[reportMissingModuleSource]

# The ctypes layer itself: `import pyrmathquad` resolves to the pyo3 module when it is present.
ctypes = SimpleNamespace(
    **{n: getattr(_sampled, n) for n in dir(_sampled) if not n.startswith("_")}
    | {n: getattr(_rules, n) for n in _rules.exports}
    | {
        n: getattr(_errors, n)
        for n in ("QuadError", "InvalidInputError", "NonFiniteValueError")
    }
)

expect = TestCase().assertTrue
ROOT = Path(__file__).resolve().parents[3]


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_fixture_parity(suffix: str) -> None:
    """Given every fixture row, when evaluated, then both outputs have identical bits."""
    for stem in ("samples", "sequences"):
        lines = (
            (ROOT / "tests/fixtures" / f"{stem}{suffix}.tsv").read_text().splitlines()
        )
        for row in csv.DictReader(
            (s for s in lines if not s.startswith("#")), delimiter="\t"
        ):
            if stem == "sequences":
                args = [list(map(float, row["terms"].split(",")))]
                name = "epsilon_limit"
            else:
                y = list(map(float, row["ys"].split(",")))
                name = row["rule"]
                args = (
                    [list(map(float, row["xs"].split(","))), y]
                    if name == "trapezoid_x"
                    else [y, float(row["dx"])]
                )
            actual = getattr(quad, name + suffix)(*args)
            expected = getattr(ctypes, name + suffix)(*args)
            values = (
                ((actual.value, expected.value), (actual.abserr, expected.abserr))
                if stem == "sequences"
                else [(actual, expected)]
            )
            for a, b in values:
                expect(struct.pack("d", a) == struct.pack("d", b))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_parity(suffix: str) -> None:
    """Given invalid samples, when called, then structured error reasons agree."""
    for name in ("trapezoid", "simpson", "trapezoid_x", "epsilon_limit"):
        cases = [([],)]
        if name == "trapezoid_x":
            cases = [([], []), ([math.nan], [math.nan]), ([1], [math.inf]), ([1], [])]
        elif name != "epsilon_limit":
            cases = [([], 1), ([math.nan], 1), ([1], math.inf)]
        for args in cases:
            with pytest.raises(ctypes.InvalidInputError) as expected:
                getattr(ctypes, name + suffix)(*args)
            with pytest.raises(quad.InvalidInputError) as actual:
                getattr(quad, name + suffix)(*args)
            expect(isinstance(actual.value, quad.QuadError))
            for attr in ("reason", "code", "code_name"):
                expect(getattr(actual.value, attr) == getattr(expected.value, attr))


def test_metadata() -> None:
    """Given rule metadata, when queried, then ctypes and pyo3 agree."""
    expect(quad.gauss_legendre_orders() == ctypes.gauss_legendre_orders())
    expect(quad.pair_points(quad.Pair.GK15) == ctypes.pair_points(ctypes.Pair.GK15))
    for value in (*range(8), -1, 2**32, -(2**64), 2**64):
        expect(quad.pair_points(value) == ctypes.pair_points(value))
    for name in ("Status", "Pair"):
        for member in getattr(ctypes, name):
            expect(int(getattr(getattr(quad, name), member.name)) == int(member))
