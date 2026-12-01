# Copyright (c) 2026 Kevin J. Rice
"""Standard-library Python bindings over the ricemath quadrature C library."""

from . import _rules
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

globals().update({name: getattr(_rules, name) for name in _rules.exports})
_sampled_exports = [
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
__all__ = _sampled_exports + _rules.exports
__version__: str = lib.rm_quad_version().decode()
