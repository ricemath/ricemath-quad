# Copyright (c) 2026 Kevin J. Rice
# pyright: reportUnsupportedDunderAll=false
# Reason: the public names are bound at import time from the compiled module or from globals(),
# so static analysis cannot see them; the __all__ list is the authoritative export list.
"""Numerical integration over the compiled pyo3 module, else the ctypes layer.

The wheel holds the compiled module ``pyrmathquad._native_pyo3``. A source checkout without it
loads the ctypes layer over a self-built C library (``RICEMATH_QUAD_LIB``). Both expose the
same public names, signatures and error classes.
"""

from pkgutil import extend_path

from ._enums import Pair, Status
from ._missing import LibraryNotFoundError

# A source checkout on PYTHONPATH next to an unpacked pyo3 wheel: find the compiled module in
# the other pyrmathquad/ folder too.
__path__ = extend_path(__path__, __name__)

try:
    from . import _native_pyo3 as _backend  # pyright: ignore[reportMissingModuleSource]
except ImportError:
    _backend = None

if _backend is not None:
    globals().update(
        {
            name: value
            for name, value in vars(_backend).items()
            if not name.startswith("_") and not isinstance(value, type(_backend))
        }
    )
    __version__: str = _backend.__version__
else:
    from . import _rules, _uncertain
    from ._errors import InvalidInputError, NonFiniteValueError, QuadError
    from ._native import lib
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
    globals().update(_uncertain.exports)
    __version__: str = lib.rm_quad_version().decode()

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
    "cauchy_pv",
    "cauchy_pv_f32",
    "cauchy_pv_infinite",
    "cauchy_pv_infinite_f32",
    "cumulative_simpson_x",
    "cumulative_simpson_x_f32",
    "cumulative_trapezoid",
    "cumulative_trapezoid_f32",
    "cumulative_trapezoid_x",
    "cumulative_trapezoid_x_f32",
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
    "integral_u_cov",
    "integral_u_cov_f32",
    "integral_u_with_common",
    "integral_u_with_common_f32",
    "pair_points",
    "peak_area_with_baseline",
    "peak_area_with_baseline_f32",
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
    "simpson_x",
    "simpson_x_f32",
    "simpson_x_u",
    "simpson_x_u_f32",
    "sinh_sinh",
    "sinh_sinh_f32",
    "tanh_sinh",
    "tanh_sinh_f32",
    "trapezoid",
    "trapezoid_f32",
    "trapezoid_x",
    "trapezoid_x_f32",
    "trapezoid_x_u",
    "trapezoid_x_u_f32",
    "trapezoid_xy_u",
    "trapezoid_xy_u_f32",
    "weights_between",
    "weights_between_f32",
    "weights_simpson_x",
    "weights_simpson_x_f32",
    "weights_trapezoid_x",
    "weights_trapezoid_x_f32",
]

from ._number_forms import _install

_install(globals())
if _backend is not None:
    for _name in __all__:
        if hasattr(_backend, _name):
            setattr(_backend, _name, globals()[_name])
