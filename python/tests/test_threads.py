#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given independent calls, when eight threads run, then serial bits are preserved."""

import ctypes as ct
import struct
import time
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from dataclasses import astuple
from functools import partial
from pathlib import Path
from threading import Barrier
from unittest import TestCase

import pyrmathquad as quad
import pytest
from pyrmathquad import _native as native
from pyrmathquad._rules import _call_native
from test_replay import ARITHMETIC, case_call, number, numbers
from test_replay import catalog as replay_catalog

catalog = replay_catalog
expect = TestCase().assertTrue
# The C header says: no global state; calls on separate data can run at the same time.
# ctypes releases the Python lock during the C call and reacquires it for a Python callback.
ROUTINES = {"qag", "qags", "tanh_sinh"}
THREAD_SECONDS = 20


def snapshot(call: Callable, precision: str) -> tuple:
    """Retain every result bit, or the error code and precision-specific detail."""
    bits = partial(struct.pack, ">f" if precision == "f32" else ">d")

    try:
        result = call()
    except quad.NonFiniteValueError as error:
        return error.code, bits(error.x), bits(error.value)
    except quad.InvalidInputError as error:
        return error.code, error.reason
    except quad.QuadError as error:
        return (error.code,)
    values = (result,) if isinstance(result, float) else astuple(result)
    return (
        0,
        *(bits(value) if isinstance(value, float) else int(value) for value in values),
    )


def replay_work(catalog: tuple[dict, list]) -> list[tuple[Callable, str]]:
    """Return the replay calls as (call, precision) pairs."""
    problems, calls = catalog
    work: list[tuple[Callable, str]] = []
    for kind, fields in calls:
        precision = fields[0]
        suffix = "_f32" if precision == "f32" else ""
        if kind == "S" and fields[1] == "simpson":
            work.append(
                (
                    partial(
                        getattr(quad, "simpson" + suffix),
                        numbers(fields[4], precision),
                        number(fields[2], precision),
                    ),
                    precision,
                ),
            )
        elif kind == "C" and fields[2] in ROUTINES:
            problem = problems[fields[1]]
            callback_type = native.rm_quad_fn_f32 if suffix else native.rm_quad_fn
            callback = callback_type(("rm_quad_catalog_f" + suffix, native.lib))
            context = ct.c_uint32(int(fields[1]))
            # A fixed rule uses the same catalog problem, with no adaptive options.
            work.extend(
                (
                    (
                        case_call(fields, problem, callback, ct.byref(context)),
                        precision,
                    ),
                    (
                        partial(
                            _call_native,
                            "gauss_kronrod",
                            suffix,
                            callback,
                            ct.byref(context),
                            problem[2],
                            problem[3],
                            quad.Pair.GK21,
                        ),
                        precision,
                    ),
                ),
            )
            if problem[1] in ARITHMETIC:
                python_f = ARITHMETIC[problem[1]](problem[4])
                work.extend(
                    (
                        (case_call(fields, problem, python_f), precision),
                        (
                            partial(
                                getattr(quad, "gauss_kronrod" + suffix),
                                python_f,
                                problem[2],
                                problem[3],
                                quad.Pair.GK21,
                            ),
                            precision,
                        ),
                    ),
                )
    return work


def test_concurrent_calls_equal_serial_bits(catalog: tuple[dict, list]) -> None:
    """Given replay problems, when run four times on eight threads, then all bits agree."""
    started = time.monotonic()
    work = replay_work(catalog)
    serial = [snapshot(*job) for job in work]
    expect(work and {precision for _, precision in work} == {"f64", "f32"})
    with ThreadPoolExecutor(max_workers=8) as pool:
        futures = [pool.submit(snapshot, *job) for _ in range(4) for job in work]
        actual = [future.result() for future in futures]
    expect(actual == serial * 4)
    expect(time.monotonic() - started < THREAD_SECONDS)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_exception_is_local_to_one_thread(suffix: str) -> None:
    """Given one failing callback, when calls overlap, then only its future raises."""
    barrier = Barrier(8)
    error = RuntimeError("one callback failed")
    integrate = getattr(quad, "qags" + suffix)
    precision = "f32" if suffix else "f64"
    expected = snapshot(partial(integrate, lambda x: x * x, 0, 1), precision)

    def run(*, fail: bool) -> tuple:
        def integrand(x: float) -> float:
            nonlocal first
            if first:
                first = False
                barrier.wait(timeout=5)
            if fail:
                raise error
            return x * x

        first = True
        return snapshot(partial(integrate, integrand, 0, 1), precision)

    with ThreadPoolExecutor(max_workers=8) as pool:
        futures = [pool.submit(run, fail=index == 0) for index in range(8)]
        with pytest.raises(RuntimeError) as caught:
            futures[0].result()
        expect(caught.value is error)
        expect(all(future.result() == expected for future in futures[1:]))


def test_document_api_and_example_output() -> None:
    """Given the Python document, when checked, then exports and the C output agree."""
    root = Path(__file__).resolve().parents[2]
    document = (root / "docs/python.md").read_text()
    for name in vars(quad)["__all__"]:
        expect(f"`{name}`" in document, name)
    for section in (
        "Status",
        "Why ctypes",
        "Setup",
        "API",
        "Callbacks",
        "Equal bits",
        "Example",
    ):
        expect(f"## {section}\n" in document, section)
    c_document = (root / "docs/c-api.md").read_text()
    python_lines = document.split("```text\n")[1].split("```")[0].splitlines()
    marker = "<!-- expected output of capi/examples/example.c -->\n```text\n"
    c_lines = c_document.split(marker)[1].split("```")[0].splitlines()
    # The success lines agree; the error line differs: C prints the full code and position.
    expect(python_lines[:-1] == c_lines[:-2])
    expect(python_lines[-1] == "error: 3 invalid_input: limit must be 50, 200 or 1000")
    expect(
        c_lines[-2]
        == "error: 1283 invalid_input position 4: limit must be 50, 200 or 1000"
    )
    expect(c_lines[-1] == "detail: limit: limit must be 50, 200 or 1000")
