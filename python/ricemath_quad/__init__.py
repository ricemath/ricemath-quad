# Copyright (c) 2026 Kevin J. Rice
"""Standard-library Python bindings over the ricemath quadrature C library."""

from ._errors import InvalidInputError, NonFiniteValueError, QuadError
from ._native import LibraryNotFoundError, lib
from ._sampled import (
    Extrapolation,
    epsilon_limit,
    epsilon_limit_f32,
    gauss_legendre_orders,
    pair_points,
    simpson,
    simpson_f32,
    trapezoid,
    trapezoid_f32,
    trapezoid_x,
    trapezoid_x_f32,
)

__all__ = [
    "Extrapolation",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NonFiniteValueError",
    "QuadError",
    "epsilon_limit",
    "epsilon_limit_f32",
    "gauss_legendre_orders",
    "pair_points",
    "simpson",
    "simpson_f32",
    "trapezoid",
    "trapezoid_f32",
    "trapezoid_x",
    "trapezoid_x_f32",
]
__version__: str = lib.rm_quad_version().decode()
