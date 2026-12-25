#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Measure call overhead of the ctypes package against the pyo3 package.

Run with PYTHONPATH naming the pyo3 package directory and `python`, and with
RICEMATH_QUAD_LIB naming the C library. The numbers vary per machine.
"""

import argparse
import platform
import sys
import timeit
from array import array

import pyrmathquad as ctypes_package
from pyrmathquad import _native_pyo3 as pyo3_package  # pyright: ignore[reportMissingModuleSource]

LANES = 10_000


def runge(x: float) -> float:
    """Return the integrand 1 / (1 + x * x)."""
    return 1.0 / (1.0 + x * x)


def lanes_callback(_first: int, xs: list[float]) -> list[float]:
    """Return the integrand for every point of a batch chunk."""
    return [runge(x) for x in xs]


def nanoseconds(call: object, number: int, repeat: int) -> float:
    """Return the median nanoseconds per call over the repeats."""
    times = sorted(timeit.repeat(call, number=number, repeat=repeat))
    return times[len(times) // 2] / number * 1e9


def main() -> int:
    """Print the Markdown table and the machine line."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--quick", action="store_true", help="fewer calls, under 10 s")
    quick = parser.parse_args().quick
    repeat, scale = (3, 1) if quick else (5, 10)
    samples = [float(i) for i in range(101)]
    quick_lanes = LANES // 10 if quick else LANES
    zeros = array("d", [0.0] * quick_lanes)
    ones = array("d", [1.0] * quick_lanes)
    out, code = array("d", zeros), array("i", [0] * quick_lanes)
    c, p = ctypes_package, pyo3_package
    rows = [
        (
            "gauss_legendre n=5",
            lambda m: lambda: m.gauss_legendre(runge, 0.0, 1.0, 5),
            100 * scale,
        ),
        ("qags", lambda m: lambda: m.qags(runge, 0.0, 1.0), 10 * scale),
        (
            "simpson 101 samples",
            lambda m: lambda: m.simpson(samples, 0.01),
            100 * scale,
        ),
    ]
    table = []
    for name, make, number in rows:
        table.append(
            (
                name,
                nanoseconds(make(c), number, repeat),
                nanoseconds(make(p), number, repeat),
            ),
        )
    loop_calls = quick_lanes
    per_loop = nanoseconds(
        lambda: [p.gauss_legendre(runge, 0.0, 1.0, 5) for _ in range(loop_calls)],
        1,
        repeat,
    )
    per_batch = nanoseconds(
        lambda: p.gauss_legendre_batch(lanes_callback, zeros, ones, 5, out, code),
        1,
        repeat,
    )
    table.append(
        (
            f"gauss_legendre_batch {quick_lanes} lanes (loop vs batch, both pyo3)",
            per_loop / loop_calls,
            per_batch / loop_calls,
        ),
    )
    sys.stdout.write("| function | ctypes ns/call | pyo3 ns/call | ratio |" + "\n")
    sys.stdout.write("|---|---|---|---|" + "\n")
    for name, first, second in table:
        sys.stdout.write(
            f"| {name} | {first:.0f} | {second:.0f} | {first / second:.2f} |\n"
        )
    sys.stdout.write(
        f"Machine: {platform.machine()}, Python {platform.python_version()}, "
        f"batch_kernel {p.batch_kernel()}\n",
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
