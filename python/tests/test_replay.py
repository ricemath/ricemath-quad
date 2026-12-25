#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given Rust fixture calls, when Python replays them, then all result bits agree."""

import ctypes as ct
import math
import os
import struct
from collections.abc import Callable
from dataclasses import astuple
from functools import partial
from pathlib import Path
from unittest import TestCase

import pyrmathquad as quad
import pytest
from pyrmathquad import _native as native
from pyrmathquad._rules import _call_native

expect = TestCase().assertTrue
PROBLEM_COUNT, CALL_COUNT, ROUTINE_COUNT = 82, 986, 16
MIDPOINT = 0.5

# These four catalog families use only arithmetic, in this exact operation order.
ARITHMETIC = {
    "runge": lambda p: lambda x: 1.0 / (1.0 + p[0] * x * x),
    "lorentz": lambda p: lambda x: 1.0 / ((x - p[0]) * (x - p[0]) + p[1] * p[1]),
    "alg2": lambda _: lambda x: 1.0 / ((1.0 + x) * (1.0 + x)),
    "alg4": lambda _: lambda x: 1.0 / (1.0 + x * x * x * x),
}


def number(bits: str, precision: str) -> float:
    """Decode an IEEE bit pattern without decimal conversion."""
    return struct.unpack(">f" if precision == "f32" else ">d", bytes.fromhex(bits))[0]


def numbers(text: str, precision: str) -> list[float]:
    """Decode a list, including the empty-list marker."""
    return [] if text == "-" else [number(v, precision) for v in text.split(",")]


@pytest.fixture
def catalog() -> tuple[dict, list]:
    """Require the gate's complete Rust output, with no silently skipped replay."""
    filename = os.environ.get("RICEMATH_QUAD_CATALOG")
    if not filename:
        pytest.fail("RICEMATH_QUAD_CATALOG must name catalog_results.tsv")
    problems, calls = {}, []
    end = None
    for line in Path(filename).read_text().splitlines():
        expect(end is None, "data after END")
        kind, *fields = line.split("\t")
        if kind == "P":
            index, identifier, family, a, b, params = fields
            expect(index not in problems, "duplicate problem")
            problems[index] = (
                identifier,
                family,
                number(a, "f64"),
                number(b, "f64"),
                numbers(params, "f64"),
            )
        elif kind == "END":
            end = int(fields[0])
        else:
            expect(kind in {"C", "S", "Q"}, f"unknown line kind {kind}")
            calls.append((kind, fields))
    expect(len(problems) == PROBLEM_COUNT)
    expect(len(calls) == end == CALL_COUNT)
    return problems, calls


def compare(
    where: tuple[str, str],
    code: str,
    expected: list[str],
    call: Callable,
    failures: list[str],
) -> None:
    """Compare codes first, then every scalar or record field, retaining useful context."""
    at, precision = where
    actual_code, fields = 0, []
    try:
        result = call()
        values = (result,) if isinstance(result, float) else astuple(result)
        fields = [
            struct.pack(">f" if precision == "f32" else ">d", value).hex()
            if isinstance(value, float)
            else str(int(value))
            for value in values
        ]
    except quad.QuadError as error:
        actual_code = error.code
    if actual_code != int(code):
        failures.append(f"{at}: code {actual_code} != {code}")
    elif not actual_code and fields != expected:
        failures.append(f"{at}: fields {fields} != {expected}")


def case_call(
    fields: list[str], problem: tuple, callback: object, ctx: object = None
) -> Callable:
    """Prepare the package call using the fixture's options and workspace size."""
    precision, _, routine, ea, er, budget, *_ = fields
    suffix = "_f32" if precision == "f32" else ""
    _, _, a, b, _ = problem
    args = [] if routine == "sinh_sinh" else [a, b]
    if routine == "qag":
        args.append(quad.Pair.GK21)
    if routine in {"qag", "qags", "qagi"}:
        args.append(50)
    args.append(quad.Options(number(ea, precision), number(er, precision), int(budget)))
    if ctx is None:
        return lambda: getattr(quad, routine + suffix)(callback, *args)
    return lambda: _call_native(routine, suffix, callback, ctx, *args)


def test_fixture_calls_native_callbacks(catalog: tuple[dict, list]) -> None:
    """Given every f64/f32 fixture call, when replayed, then codes and bits agree."""
    problems, calls = catalog
    length = ct.CFUNCTYPE(ct.c_uint32)(("rm_quad_catalog_len", native.lib))
    expect(length() == len(problems))
    failures, routines = [], set()
    for kind, fields in calls:
        precision = fields[0]
        suffix = "_f32" if precision == "f32" else ""
        if kind == "C":
            _, index, routine, _, _, _, code, *expected = fields
            callback_type = native.rm_quad_fn_f32 if suffix else native.rm_quad_fn
            callback = callback_type(("rm_quad_catalog_f" + suffix, native.lib))
            context = ct.c_uint32(int(index))
            problem = problems[index]
            at = f"{problem[0]} {routine} {precision}"
            call = case_call(fields, problem, callback, ct.byref(context))
            routines.add((precision, routine))
        elif kind == "S":
            _, routine, dx, xs, ys, code, *expected = fields
            x, y = numbers(xs, precision), numbers(ys, precision)
            args = [x, y] if routine == "trapezoid_x" else [y, number(dx, precision)]
            call = partial(getattr(quad, routine + suffix), *args)
            at = f"samples {routine} {precision}"
        else:
            _, terms, code, *expected = fields
            call = partial(
                getattr(quad, "epsilon_limit" + suffix), numbers(terms, precision)
            )
            at = f"sequence epsilon_limit {precision}"
        compare((at, precision), code, expected, call, failures)
    expect(len(routines) == ROUTINE_COUNT)
    expect(not failures, "\n".join(failures[:10]))


def test_python_callbacks_arithmetic_families(catalog: tuple[dict, list]) -> None:
    """Given arithmetic-only families, when public callbacks run, then Rust bits agree."""
    problems, calls = catalog
    failures, covered = [], set()
    for kind, fields in calls:
        if kind != "C":
            continue
        precision, index, routine, _, _, _, code, *expected = fields
        problem = problems[index]
        identifier, family, _, _, params = problem
        if family not in ARITHMETIC:
            continue
        callback = ARITHMETIC[family](params)
        compare(
            (f"{identifier} {routine} {precision}", precision),
            code,
            expected,
            case_call(fields, problem, callback),
            failures,
        )
        covered.add((family, precision))
    expect(
        covered
        == {
            (family, precision) for family in ARITHMETIC for precision in ("f64", "f32")
        },
    )
    expect(not failures, "\n".join(failures[:10]))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_catalog_invalid_context(suffix: str) -> None:
    """Given null or out-of-range context, when called, then NaN becomes native detail."""
    callback_type = native.rm_quad_fn_f32 if suffix else native.rm_quad_fn
    callback = callback_type(("rm_quad_catalog_f" + suffix, native.lib))
    for context in (
        None,
        ct.byref(ct.c_uint32(PROBLEM_COUNT)),
        ct.byref(ct.c_uint32(2**32 - 1)),
    ):
        with pytest.raises(quad.NonFiniteValueError) as caught:
            _call_native("gauss_legendre", suffix, callback, context, 0, 1, 1)
        expect(caught.value.x == MIDPOINT)
        expect(math.isnan(caught.value.value))
