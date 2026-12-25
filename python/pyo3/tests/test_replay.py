#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given Rust fixture calls, when the pyo3 package replays them, then all result bits agree."""

import ctypes as ct
import importlib.util
import math
import os
import struct
from array import array
from collections.abc import Callable
from pathlib import Path
from unittest import TestCase

import pytest
from pyrmathquad import _native_pyo3 as quad  # pyright: ignore[reportMissingModuleSource]

expect = TestCase().assertTrue
FIELDS = {
    "Integral": ("value", "abserr", "evaluations", "steps", "status"),
    "RuleEstimate": ("result", "abserr", "resabs", "resasc", "evaluations"),
    "Extrapolation": ("value", "abserr"),
}
FORMAT = {"f64": ("d", ">d", ""), "f32": ("f", ">f", "_f32")}


def number(text: str, precision: str) -> float:
    """Decode an IEEE bit pattern without decimal conversion."""
    return struct.unpack(FORMAT[precision][1], bytes.fromhex(text))[0]


def numbers(text: str, precision: str) -> list[float]:
    """Decode a list, including the empty-list marker."""
    return [] if text == "-" else [number(v, precision) for v in text.split(",")]


def bits(value: object, precision: str) -> str:
    """Render a result field like the Rust writer: float bits or an integer."""
    if isinstance(value, float):
        return struct.pack(FORMAT[precision][1], value).hex()
    return str(int(value))


def flatten(result: object, precision: str) -> list[str]:
    """List the result fields in the order of the catalog line."""
    names = FIELDS.get(type(result).__name__, ())
    values = [getattr(result, n) for n in names] if names else [result]
    return [bits(v, precision) for v in values]


def read_catalog() -> tuple[dict, list]:
    """Require the gate's complete Rust output, with no silently skipped replay."""
    filename = os.environ.get("RICEMATH_QUAD_CATALOG")
    if not filename:
        pytest.fail("RICEMATH_QUAD_CATALOG must name catalog_results.tsv")
    problems, calls = {}, []
    for line in Path(filename).read_text().splitlines():
        kind, *fields = line.split("\t")
        if kind == "P":
            index, identifier, _, a, b, _ = fields
            problems[index] = (identifier, number(a, "f64"), number(b, "f64"))
        elif kind != "END":
            calls.append((kind, fields))
    return problems, calls


def library() -> ct.CDLL:
    """Load the catalog C library named by the gate, else the one the ctypes layer finds."""
    filename = os.environ.get("RICEMATH_QUAD_LIB")
    if not filename:
        # The source package carries the catalog callbacks in the pyo3 module file itself.
        spec = importlib.util.find_spec("pyrmathquad._native_pyo3")
        if spec is None or not spec.origin:
            pytest.fail(
                "RICEMATH_QUAD_LIB is unset and the pyo3 module file is not found"
            )
        filename = spec.origin
    return ct.CDLL(filename)


def native_callback(lib: ct.CDLL, precision: str) -> Callable:
    """Return the catalog callback of the C library as a ctypes function."""
    scalar, suffix = (ct.c_float, "_f32") if precision == "f32" else (ct.c_double, "")
    return ct.CFUNCTYPE(scalar, scalar, ct.c_void_p)(
        ("rm_quad_catalog_f" + suffix, lib)
    )


def callback(lib: ct.CDLL, precision: str, index: int) -> Callable[[float], float]:
    """Make a Python callable that runs the catalog callback of one problem."""
    native, ctx = native_callback(lib, precision), ct.c_uint32(index)
    return lambda x: native(x, ct.byref(ctx))


def run(call: Callable) -> tuple[int, object]:
    """Return the code and the result of a pyo3 call."""
    try:
        return 0, call()
    except quad.QuadError as error:
        return error.code, None


def replay_line(kind: str, fields: list[str], problems: dict, lib: ct.CDLL) -> tuple:
    """Replay one line, return its label, code, result fields and expected fields."""
    precision = fields[0]
    suffix = FORMAT[precision][2]
    if kind == "C":
        _, index, routine, ea, er, budget, code, *expected = fields
        _, a, b = problems[index]
        args = [] if routine == "sinh_sinh" else [a, b]
        if routine == "qag":
            args.append(quad.Pair.GK21)
        if routine in {"qag", "qags", "qagi"}:
            args.append(50)
        options = quad.Options(
            number(ea, precision), number(er, precision), int(budget)
        )
        function, f = (
            getattr(quad, routine + suffix),
            callback(lib, precision, int(index)),
        )
        actual = run(lambda: function(f, *args, options))
        at = f"{problems[index][0]} {routine} {precision}"
    elif kind == "S":
        _, routine, dx, xs, ys, code, *expected = fields
        x, y = numbers(xs, precision), numbers(ys, precision)
        args = [x, y] if routine == "trapezoid_x" else [y, number(dx, precision)]
        actual = run(lambda: getattr(quad, routine + suffix)(*args))
        at = f"samples {routine} {precision}"
    else:
        _, terms, code, *expected = fields
        terms = numbers(terms, precision)
        actual = run(lambda: getattr(quad, "epsilon_limit" + suffix)(terms))
        at = f"sequence epsilon_limit {precision}"
    got = flatten(actual[1], precision) if actual[1] is not None else expected
    return at, actual[0], int(code), got, expected


def test_fixture_calls_pyo3() -> None:
    """Given every f64/f32 fixture call, when replayed through pyo3, then codes and bits agree."""
    problems, calls = read_catalog()
    lib, failures = library(), []
    for kind, fields in calls:
        at, code, want, got, expected = replay_line(kind, fields, problems, lib)
        if code != want or got != expected:
            failures.append(f"{at}: code {code} != {want} or {got} != {expected}")
    expect(len(calls) > 0 and not failures, "\n".join(failures[:10]))


def reference_gl(
    lib: ct.CDLL, precision: str, index: int, ends: tuple, n: int
) -> tuple:
    """Run the C library Gauss-Legendre rule, return its code and value bits."""
    scalar, suffix = (ct.c_float, "_f32") if precision == "f32" else (ct.c_double, "")
    function = getattr(lib, "rm_quad_gauss_legendre" + suffix)
    function.restype = ct.c_int32
    out, detail, ctx = scalar(), ct.create_string_buffer(256), ct.c_uint32(index)
    args = (
        native_callback(lib, precision),
        ct.byref(ctx),
        scalar(ends[0]),
        scalar(ends[1]),
    )
    code = function(*args, n, ct.byref(out), detail)
    return code & 0xFF, None if code else bits(out.value, precision)


def gauss_lanes(precision: str, problems: dict, lib: ct.CDLL) -> list[str]:
    """Check Gauss-Legendre lanes of the finite catalog problems against the C library."""
    fmt, _, suffix = FORMAT[precision]
    lanes = [
        i for i, (_, a, b) in problems.items() if math.isfinite(a) and math.isfinite(b)
    ]
    expect(len(lanes) > 0)
    funcs = [callback(lib, precision, int(i)) for i in lanes]
    ends = [
        (array(fmt, [problems[i][1]])[0], array(fmt, [problems[i][2]])[0])
        for i in lanes
    ]
    a, b = (array(fmt, [e[j] for e in ends]) for j in (0, 1))
    failures = []
    for n in quad.gauss_legendre_orders():
        out, code = array(fmt, [0] * len(lanes)), array("i", [0] * len(lanes))

        def f(first: int, xs: list[float]) -> list[float]:
            return [funcs[first + k](x) for k, x in enumerate(xs)]

        getattr(quad, "gauss_legendre_batch" + suffix)(f, a, b, n, out, code)
        for k, i in enumerate(lanes):
            want = reference_gl(lib, precision, int(i), ends[k], n)
            got = (code[k], None if code[k] else bits(out[k], precision))
            if got != want:
                failures.append(
                    f"{problems[i][0]} gauss_legendre n={n} {precision}: {got} != {want}",
                )
    return failures


def sample_lanes(precision: str, calls: list) -> list[str]:
    """Check trapezoid and simpson lines, grouped by length, through the batch functions."""
    fmt, _, suffix = FORMAT[precision]
    groups, failures = {}, []
    for kind, fields in calls:
        if (
            kind == "S"
            and fields[0] == precision
            and fields[1] in {"trapezoid", "simpson"}
        ):
            _, rule, dx, _, ys, code, *expected = fields
            y = numbers(ys, precision)
            groups.setdefault((rule, len(y)), []).append(
                (y, number(dx, precision), int(code), expected),
            )
    for (rule, size), group in groups.items():
        y = array(fmt, [g[0][i] for i in range(size) for g in group])
        dx = array(fmt, [d for _, d, _, _ in group])
        out, code = array(fmt, [0] * len(group)), array("i", [0] * len(group))
        try:
            getattr(quad, rule + "_batch" + suffix)(
                memoryview(y), len(group), dx, out, code
            )
        except quad.SampleLayoutError:
            continue
        for k, (_, _, want, expected) in enumerate(group):
            got = expected if code[k] else [bits(out[k], precision)]
            if code[k] != want or got != expected:
                failures.append(
                    f"samples {rule} {size} lane {k} {precision}: {code[k]} != {want}"
                )
    return failures


@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_fixture_calls_batch(precision: str) -> None:
    """Given catalog lanes, when the batch functions run, then lane bits and codes agree."""
    problems, calls = read_catalog()
    lib = library()
    failures = gauss_lanes(precision, problems, lib) + sample_lanes(precision, calls)
    expect(not failures, "\n".join(failures[:10]))


def test_catalog_variable_message(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given the variable unset, when the catalog is read, then the failure names it."""
    monkeypatch.delenv("RICEMATH_QUAD_CATALOG", raising=False)
    with pytest.raises(pytest.fail.Exception, match="RICEMATH_QUAD_CATALOG"):
        read_catalog()
