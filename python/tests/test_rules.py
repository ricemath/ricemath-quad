#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given callback rules, when called, then native results and errors survive."""

import ctypes as ct
import math
import struct
from dataclasses import FrozenInstanceError, astuple
from pathlib import Path
from unittest import TestCase

import pytest
import ricemath_quad as quad

expect = TestCase().assertTrue


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_callback_errors(suffix: str) -> None:
    """Given invalid callbacks or arguments, when integrated, then errors survive."""
    routine = getattr(quad, "qags" + suffix)
    with pytest.raises(quad.InvalidInputError, match="limit must be 50, 200 or 1000"):
        routine(lambda x: x, 0, 2, limit=51)
    with pytest.raises(quad.NonFiniteValueError) as caught:
        routine(lambda _: math.nan, 0, 2)
    expect(caught.value.x == 1)
    error = RuntimeError("callback failure")

    def fail(_: float) -> float:
        raise error

    with pytest.raises(RuntimeError) as caught:
        routine(fail, 0, 2)
    expect(caught.value is error)
    for value in (None, "1", 1j):
        with pytest.raises(TypeError):
            routine(lambda _, value=value: value, 0, 2)
    with pytest.raises(quad.InvalidInputError):
        getattr(quad, "gauss_legendre" + suffix)(lambda x: x, 0, 2, 23)
    with pytest.raises(quad.InvalidInputError):
        getattr(quad, "gauss_kronrod" + suffix)(lambda x: x, 0, 2, 0)


# Bit patterns recorded from one direct run of the Rust core routines with default options.
EXPECTED = {
    "gauss_legendre": "4000000000000000",
    "gauss_kronrod": "4000000000000001 3d1f282ac5484341 4003f0bf3694a5ec 4006eb0c5f1f5977 15",
    "qag": "4000000000000001 3d1f282ac5484341 15 1 0",
    "qags": "4000000000000001 3d1f282ac5484341 15 1 0",
    "qagi": "3ff921fb54442d18 3df1b6e617d80000 2d 2 0",
    "tanh_sinh": "4000000000000005 3dfaffe500000000 47 4 0",
    "exp_sinh": "3ff921fb54442d1a 3e452b77f0000000 25 3 0",
    "sinh_sinh": "400921fb54442d19 3e552b77f8000000 25 3 0",
    "romberg": "4000000000000000 0 21 6 0",
    "adaptive_simpson": "4000000000000000 0 5 1 0",
    "gauss_legendre_f32": "40000001",
    "gauss_kronrod_f32": "40000000 37794157 401f85fa 40375863 15",
    "qag_f32": "40000000 37794157 15 1 0",
    "qags_f32": "40000000 37794157 15 1 0",
    "qagi_f32": "3fc90fda 394f9066 f 1 0",
    "tanh_sinh_f32": "40000004 34800000 31 4 0",
    "exp_sinh_f32": "3fc90fdb 0 1f 3 0",
    "sinh_sinh_f32": "40490fdb 34800000 1f 3 0",
    "romberg_f32": "40000000 0 21 6 0",
    "adaptive_simpson_f32": "40000000 0 5 1 0",
}


def invoke(name: str, f: object) -> object:
    """Call each rule on its reference interval, order or pair."""
    base = name.removesuffix("_f32")
    args = [] if base == "sinh_sinh" else [0, math.inf if base in ("qagi", "exp_sinh") else 2]
    if base in ("gauss_legendre", "gauss_kronrod"):
        args += [8 if base == "gauss_legendre" else quad.Pair.GK21]
    return getattr(quad, name)(f, *args)


@pytest.mark.parametrize("name", EXPECTED)
def test_rust_bits(name: str) -> None:
    """Given reference integrands, when each wrapper runs, then Rust bits match exactly."""
    single = name.endswith("_f32")

    def integrand(x: float) -> float:
        expect(isinstance(x, float))

        def cast(v: float) -> float:
            return ct.c_float(v).value if single else v

        return (
            cast(1 / cast(1 + cast(x * x)))
            if name.startswith(("qagi", "exp_sinh", "sinh_sinh"))
            else cast(cast(cast(x * x) * x) - x)
        )

    result = invoke(name, integrand)
    fields = (result,) if isinstance(result, float) else astuple(result)
    bits = [
        struct.unpack("<I" if single else "<Q", struct.pack("<f" if single else "<d", v))[0]
        if isinstance(v, float)
        else int(v)
        for v in fields
    ]
    expect(bits == [int(v, 16) for v in EXPECTED[name].split()])


@pytest.mark.parametrize("name", EXPECTED)
def test_all_callback_errors(name: str) -> None:
    """Given callback failures, when any rule runs, then exceptions and sample x survive."""
    samples = []

    def nonfinite(x: float) -> float:
        samples.append(x)
        return math.nan

    with pytest.raises(quad.NonFiniteValueError) as caught:
        invoke(name, nonfinite)
    expect(caught.value.x == samples[0] and math.isnan(caught.value.value))
    error = KeyboardInterrupt("original callback error")

    def fail(_: float) -> float:
        raise error

    with pytest.raises(KeyboardInterrupt) as caught:
        invoke(name, fail)
    expect(caught.value is error)
    with pytest.raises(TypeError):
        invoke(name, lambda _: "1")


def test_example() -> None:
    """Given C example integrands, when printed, then all four documented lines match."""
    document = (Path(__file__).resolve().parents[2] / "docs/c-api.md").read_text().splitlines()
    for name, b in (("qags", 1), ("qagi", math.inf), ("tanh_sinh_f32", 1)):

        def integrand(x: float) -> float:
            return (
                ct.c_float(1 / ct.c_float(1 + ct.c_float(x * x).value).value).value
                if name.endswith("_f32")
                else 1 / (1 + x * x)
            )

        r = getattr(quad, name)(integrand, 0, b)
        precision = 5 if name.endswith("_f32") else 12
        line = (
            f"{name}: {r.value:.{precision}g} error {r.abserr:.3g} "
            f"evaluations {r.evaluations} {r.status.name.lower()}"
        )
        expect(line in document)
    expect(f"simpson: {quad.simpson([1, 4, 9, 16, 25], 1):.12g}" in document)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_options_and_status(suffix: str) -> None:
    """Given defaults and a small budget, when integrated, then status remains a result."""
    options = getattr(quad, "default_options" + suffix)()
    tolerance = ct.c_float(3.45e-4).value if suffix else 1.49e-8
    expect(astuple(options) == (tolerance, tolerance, 100000))
    with pytest.raises(FrozenInstanceError):
        options.epsabs = 0
    for limit in (50, 200, 1000):
        r = getattr(quad, "qags" + suffix)(lambda x: x, 0, 1, limit, quad.Options(0, tolerance, 1))
        expect(r.status == quad.Status.EVALUATION_LIMIT)
