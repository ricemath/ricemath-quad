# Copyright (c) 2026 Kevin J. Rice
"""Sampled quadrature and sequence extrapolation for both native precisions."""

import ctypes as ct
from collections.abc import Sequence
from dataclasses import dataclass
from functools import partial
from typing import Any

from . import _native as native
from ._errors import InvalidInputError, check


@dataclass(frozen=True)
class Extrapolation:
    """An extrapolated value and its absolute error estimate."""

    value: float
    abserr: float


def _call(
    name: str,
    suffix: str,
    y: Sequence[float],
    dx: float = 0,
    x: Sequence[float] = (),
) -> tuple[float, float]:
    scalar = ct.c_float if suffix else ct.c_double
    array = (scalar * len(y))(*y)
    detail = native.rm_quad_error_detail()
    # The ctypes output is a struct for epsilon_limit and a scalar otherwise, so type it as Any.
    output: Any = (
        getattr(native, "rm_quad_extrapolation" + suffix)()
        if name == "epsilon_limit"
        else scalar()
    )
    arguments: list[object] = [array, len(y)]
    if name == "trapezoid_x":
        if len(x) != len(y):
            reason = "coordinates and samples must have equal lengths"
            raise InvalidInputError(reason)
        arguments = [(scalar * len(x))(*x), array, len(y)]
    elif name != "epsilon_limit":
        arguments.append(dx)
    function = getattr(native.lib, "rm_quad_" + name + suffix)
    code = function(*arguments, ct.byref(output), ct.byref(detail))
    check(code, detail)
    return output.value, output.abserr if name == "epsilon_limit" else 0.0


def _uniform(name: str, suffix: str, y: Sequence[float], dx: float) -> float:
    """Integrate equally spaced samples with the selected rule and precision."""
    return _call(name, suffix, y, dx)[0]


def _coordinates(suffix: str, x: Sequence[float], y: Sequence[float]) -> float:
    """Integrate samples at supplied coordinates in the selected precision."""
    return _call("trapezoid_x", suffix, y, x=x)[0]


def _epsilon(suffix: str, terms: Sequence[float]) -> Extrapolation:
    """Extrapolate a sequence in the selected precision."""
    return Extrapolation(*_call("epsilon_limit", suffix, terms))


trapezoid = partial(_uniform, "trapezoid", "")
trapezoid_f32 = partial(_uniform, "trapezoid", "_f32")
simpson = partial(_uniform, "simpson", "")
simpson_f32 = partial(_uniform, "simpson", "_f32")
trapezoid_x = partial(_coordinates, "")
trapezoid_x_f32 = partial(_coordinates, "_f32")
epsilon_limit = partial(_epsilon, "")
epsilon_limit_f32 = partial(_epsilon, "_f32")


def gauss_legendre_orders() -> tuple[int, ...]:
    """Return supported Gauss-Legendre orders."""
    return tuple(
        native.lib.rm_quad_gauss_legendre_order(i)
        for i in range(native.lib.rm_quad_gauss_legendre_order_count())
    )


def pair_points(pair: int) -> int:
    """Return the Kronrod point count, or zero for an invalid pair."""
    return (
        native.lib.rm_quad_pair_points(pair)
        if 0 <= pair <= ct.c_uint32(-1).value
        else 0
    )
