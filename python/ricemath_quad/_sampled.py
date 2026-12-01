# Copyright (c) 2026 Kevin J. Rice
"""Sampled quadrature and sequence extrapolation for both native precisions."""

import ctypes as ct
from collections.abc import Sequence
from dataclasses import dataclass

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
    detail = getattr(native, "rm_quad_error" + suffix)()
    output = (
        getattr(native, "rm_quad_extrapolation" + suffix)() if name == "epsilon_limit" else scalar()
    )
    arguments: list[object] = [array, len(y)]
    if name == "trapezoid_x":
        if len(x) != len(y):
            reason = "coordinates and samples must have equal lengths"
            raise InvalidInputError(reason)
        arguments = [(scalar * len(x))(*x), array, len(y)]
    elif name != "epsilon_limit":
        arguments.append(dx)
    code = getattr(native.lib, "rm_quad_" + name + suffix)(
        *arguments,
        ct.byref(output),
        ct.byref(detail),
    )
    check(code, detail)
    return output.value, output.abserr if name == "epsilon_limit" else 0.0


def trapezoid(y: Sequence[float], dx: float) -> float:
    """Integrate equally spaced samples in double precision."""
    return _call("trapezoid", "", y, dx)[0]


def trapezoid_f32(y: Sequence[float], dx: float) -> float:
    """Integrate equally spaced samples in single precision."""
    return _call("trapezoid", "_f32", y, dx)[0]


def trapezoid_x(x: Sequence[float], y: Sequence[float]) -> float:
    """Integrate samples at supplied coordinates in double precision."""
    return _call("trapezoid_x", "", y, x=x)[0]


def trapezoid_x_f32(x: Sequence[float], y: Sequence[float]) -> float:
    """Integrate samples at supplied coordinates in single precision."""
    return _call("trapezoid_x", "_f32", y, x=x)[0]


def simpson(y: Sequence[float], dx: float) -> float:
    """Integrate samples with Simpson's rule in double precision."""
    return _call("simpson", "", y, dx)[0]


def simpson_f32(y: Sequence[float], dx: float) -> float:
    """Integrate samples with Simpson's rule in single precision."""
    return _call("simpson", "_f32", y, dx)[0]


def epsilon_limit(terms: Sequence[float]) -> Extrapolation:
    """Extrapolate sequence terms in double precision."""
    return Extrapolation(*_call("epsilon_limit", "", terms))


def epsilon_limit_f32(terms: Sequence[float]) -> Extrapolation:
    """Extrapolate sequence terms in single precision."""
    return Extrapolation(*_call("epsilon_limit", "_f32", terms))


def gauss_legendre_orders() -> tuple[int, ...]:
    """Return supported Gauss-Legendre orders."""
    return tuple(
        native.lib.rm_quad_gauss_legendre_order(i)
        for i in range(native.lib.rm_quad_gauss_legendre_order_count())
    )


def pair_points(pair: int) -> int:
    """Return the Kronrod point count, or zero for an invalid pair."""
    return native.lib.rm_quad_pair_points(pair) if 0 <= pair <= ct.c_uint32(-1).value else 0
