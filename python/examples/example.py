#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print the same integrations and input error as the checked C example."""

import ctypes as ct
import sys

import ricemath_quad as quad


def integrand(x: float) -> float:
    """Evaluate the f64 rational integrand."""
    return 1 / (1 + x * x)


def integrand_f32(x: float) -> float:
    """Round each operation to match the C float integrand."""
    return ct.c_float(1 / ct.c_float(1 + ct.c_float(x * x).value).value).value


def write_integral(name: str, result: quad.Integral, digits: int = 12) -> None:
    """Write the integral using the C example's general formats."""
    sys.stdout.write(
        f"{name}: {result.value:.{digits}g} error {result.abserr:.3g} "
        f"evaluations {result.evaluations} {result.status.name.lower()}\n",
    )


write_integral("qags", quad.qags(integrand, 0, 1, limit=50))
write_integral("qagi", quad.qagi(integrand, 0, float("inf"), limit=50))
write_integral("tanh_sinh_f32", quad.tanh_sinh_f32(integrand_f32, 0, 1), digits=5)
sys.stdout.write(f"simpson: {quad.simpson([1, 4, 9, 16, 25], 1):.12g}\n")
try:
    quad.qags(integrand, 0, 1, limit=51)
except quad.InvalidInputError as error:
    sys.stdout.write(f"error: {error.code} {error.code_name}: {error.reason}\n")
