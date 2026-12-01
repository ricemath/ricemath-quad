#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given fixture inputs, when bindings run, then independent oracles agree."""

import csv
import math
import struct
from pathlib import Path

import pytest
import ricemath_quad as quad

ROOT = Path(__file__).resolve().parents[2]


def expect(condition: object) -> None:
    """Fail when the observed contract does not hold."""
    if not condition:
        pytest.fail("Observed result violates the asserted contract")


def rows(name: str) -> list[dict[str, str]]:
    """Read generated TSV columns by their header names."""
    text = (ROOT / "tests/fixtures" / name).read_text().splitlines()
    return list(csv.DictReader((line for line in text if not line.startswith("#")), delimiter="\t"))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_sampled_fixtures(suffix: str) -> None:
    """Given every sampled row, when evaluated, then tolerance and f32 precision hold."""
    for row in rows(f"samples{suffix}.tsv"):
        y = list(map(float, row["ys"].split(",")))
        function = getattr(quad, row["rule"] + suffix)
        value = (
            function(list(map(float, row["xs"].split(","))), y)
            if row["rule"] == "trapezoid_x"
            else function(y, float(row["dx"]))
        )
        expect(abs(value - float(row["o"])) <= float(row["tol"]))
        if suffix:
            expect(struct.unpack("<f", struct.pack("<f", value))[0] == value)


def test_example_and_epsilon() -> None:
    """Given documented samples and sequence rows, when evaluated, then references agree."""
    expected = next(
        line
        for line in (ROOT / "docs/c-api.md").read_text().splitlines()
        if line.startswith("simpson: ")
    )
    expect(
        f"simpson: {quad.simpson([float(i * i) for i in range(1, 6)], 1):.12g}" == expected,
    )
    for suffix in ("", "_f32"):
        for row in rows(f"sequences{suffix}.tsv"):
            result = getattr(quad, "epsilon_limit" + suffix)(
                list(map(float, row["terms"].split(","))),
            )
            expect(abs(result.value - float(row["o"])) <= float(row["tol"]))
            expect(result.abserr >= 0)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given invalid inputs, when called, then exact library reasons survive."""
    for name in ("trapezoid", "simpson", "trapezoid_x"):
        function = getattr(quad, name + suffix)
        cases = [
            ([], "at least one sample is required"),
            ([math.nan], "samples and spacing must be finite"),
        ]
        for samples, reason in cases:
            with pytest.raises(quad.InvalidInputError, match=reason) as caught:
                function(samples, samples if name == "trapezoid_x" else 1)
            expect(caught.value.reason == reason)
            expect(caught.value.code == quad.InvalidInputError("").code)
            expect(caught.value.code_name == "invalid_input")
        with pytest.raises(quad.InvalidInputError, match="samples and spacing must be finite"):
            function([1], [math.inf] if name == "trapezoid_x" else math.inf)
    with pytest.raises(
        quad.InvalidInputError,
        match="coordinates and samples must have equal lengths",
    ):
        getattr(quad, "trapezoid_x" + suffix)([1], [])
    with pytest.raises(quad.InvalidInputError):
        getattr(quad, "epsilon_limit" + suffix)([])
