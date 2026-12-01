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
__all__ = [
    "Extrapolation",
    "Integral",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NonFiniteValueError",
    "Options",
    "Pair",
    "QuadError",
    "RuleEstimate",
    "Status",
    "adaptive_simpson",
    "adaptive_simpson_f32",
    "default_options",
    "default_options_f32",
    "epsilon_limit",
    "epsilon_limit_f32",
    "exp_sinh",
    "exp_sinh_f32",
    "gauss_kronrod",
    "gauss_kronrod_f32",
    "gauss_legendre",
    "gauss_legendre_f32",
    "gauss_legendre_orders",
    "pair_points",
    "qag",
    "qag_f32",
    "qagi",
    "qagi_f32",
    "qags",
    "qags_f32",
    "romberg",
    "romberg_f32",
    "simpson",
    "simpson_f32",
    "sinh_sinh",
    "sinh_sinh_f32",
    "tanh_sinh",
    "tanh_sinh_f32",
    "trapezoid",
    "trapezoid_f32",
    "trapezoid_x",
    "trapezoid_x_f32",
]
__all__ += _rules.exports
__version__: str = lib.rm_quad_version().decode()
