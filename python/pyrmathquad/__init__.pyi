# Copyright (c) 2026 Kevin J. Rice
# Precision and units: unsuffixed calls use f64; _f32 calls compute in f32,
# including intermediate sums. Inputs and callback returns round to that type;
# Python callback arithmetic itself uses Python floats. Tables convert f64 to the
# selected type once (PLAN Q7); this is separate from rounding a whole algorithm.
# Coordinates/spacing use X, samples/callbacks Y, integrals/abserr/epsabs X*Y;
# epsrel/counts/codes are dimensionless. Sequence results/errors use term units.
# See docs/python.md for input ranges and spec/*.yaml for source/read status.
# Neither Python package exposes qagp.
from collections.abc import Callable, Iterator
from dataclasses import dataclass
from enum import IntEnum
from fractions import Fraction
from typing import Protocol, SupportsFloat, TypeAlias

from ._errors import InvalidInputError as InvalidInputError
from ._errors import NonFiniteValueError as NonFiniteValueError
from ._errors import QuadError as QuadError
from ._native import LibraryNotFoundError as LibraryNotFoundError
from ._sampled import Extrapolation as Extrapolation

class Status(IntEnum):
    CONVERGED = 0
    SUBDIVISION_LIMIT = 1
    ROUNDOFF = 2
    BAD_INTEGRAND = 3
    NO_CONVERGENCE = 4
    DIVERGENT = 5
    EVALUATION_LIMIT = 6
    UNKNOWN = 7

class Pair(IntEnum):
    GK15 = 1
    GK21 = 2
    GK31 = 3
    GK41 = 4
    GK51 = 5
    GK61 = 6

@dataclass(frozen=True)
class Options:
    epsabs: float
    epsrel: float
    max_evaluations: int

@dataclass(frozen=True)
class Integral:
    value: float
    abserr: float
    evaluations: int
    steps: int
    status: Status

@dataclass(frozen=True)
class RuleEstimate:
    result: float
    abserr: float
    resabs: float
    resasc: float
    evaluations: int

_F: TypeAlias = Callable[[float], float]
_O: TypeAlias = Options | None
_T: TypeAlias = float | Fraction | SupportsFloat
_I: TypeAlias = Integral
_P: TypeAlias = Pair

class _Samples(Protocol):
    """Sized iterable accepted by sampled bindings, including NumPy arrays."""

    def __len__(self) -> int: ...
    def __iter__(self) -> Iterator[_T]: ...

__version__: str

def trapezoid(y: _Samples, dx: _T) -> float: ...
def trapezoid_f32(y: _Samples, dx: _T) -> float: ...
def trapezoid_x(x: _Samples, y: _Samples) -> float: ...
def trapezoid_x_f32(x: _Samples, y: _Samples) -> float: ...
def simpson(y: _Samples, dx: _T) -> float: ...
def simpson_f32(y: _Samples, dx: _T) -> float: ...
def weights_trapezoid_x(x: _Samples) -> list[float]: ...
def weights_trapezoid_x_f32(x: _Samples) -> list[float]: ...
def cumulative_trapezoid_x(x: _Samples, y: _Samples) -> list[float]: ...
def cumulative_trapezoid_x_f32(x: _Samples, y: _Samples) -> list[float]: ...
def cumulative_trapezoid(y: _Samples, dx: _T) -> list[float]: ...
def cumulative_trapezoid_f32(y: _Samples, dx: _T) -> list[float]: ...
def weights_simpson_x(x: _Samples) -> list[float]: ...
def weights_simpson_x_f32(x: _Samples) -> list[float]: ...
def cumulative_simpson_x(x: _Samples, y: _Samples) -> list[float]: ...
def cumulative_simpson_x_f32(x: _Samples, y: _Samples) -> list[float]: ...
def weights_between(x: _Samples, a: _T, b: _T) -> list[float]: ...
def weights_between_f32(x: _Samples, a: _T, b: _T) -> list[float]: ...
def simpson_x(x: _Samples, y: _Samples) -> float: ...
def simpson_x_f32(x: _Samples, y: _Samples) -> float: ...
def trapezoid_x_u(x: _Samples, y: _Samples, u_y: _Samples) -> tuple[float, float]: ...
def trapezoid_x_u_f32(
    x: _Samples, y: _Samples, u_y: _Samples
) -> tuple[float, float]: ...
def simpson_x_u(x: _Samples, y: _Samples, u_y: _Samples) -> tuple[float, float]: ...
def simpson_x_u_f32(x: _Samples, y: _Samples, u_y: _Samples) -> tuple[float, float]: ...
def integral_u_cov(
    weights: _Samples, y: _Samples, cov: _Samples
) -> tuple[float, float]: ...
def integral_u_cov_f32(
    weights: _Samples, y: _Samples, cov: _Samples
) -> tuple[float, float]: ...
def integral_u_with_common(
    weights: _Samples, y: _Samples, u_y: _Samples, u_common: _T
) -> tuple[float, float]: ...
def integral_u_with_common_f32(
    weights: _Samples, y: _Samples, u_y: _Samples, u_common: _T
) -> tuple[float, float]: ...
def trapezoid_xy_u(
    x: _Samples, u_x: _Samples, y: _Samples, u_y: _Samples
) -> tuple[float, float]: ...
def trapezoid_xy_u_f32(
    x: _Samples, u_x: _Samples, y: _Samples, u_y: _Samples
) -> tuple[float, float]: ...
def peak_area_with_baseline(
    x: _Samples,
    y: _Samples,
    u_y: _Samples,
    i_start: int,
    i_end: int,
    n_base: int,
) -> tuple[float, float]: ...
def peak_area_with_baseline_f32(
    x: _Samples,
    y: _Samples,
    u_y: _Samples,
    i_start: int,
    i_end: int,
    n_base: int,
) -> tuple[float, float]: ...
def epsilon_limit(terms: _Samples) -> Extrapolation: ...
def epsilon_limit_f32(terms: _Samples) -> Extrapolation: ...
def gauss_legendre_orders() -> tuple[int, ...]: ...
def pair_points(pair: int) -> int: ...
def default_options() -> Options: ...
def default_options_f32() -> Options: ...
def gauss_legendre(f: _F, a: _T, b: _T, n: int) -> float: ...
def gauss_legendre_f32(f: _F, a: _T, b: _T, n: int) -> float: ...
def gauss_kronrod(f: _F, a: _T, b: _T, pair: _P) -> RuleEstimate: ...
def gauss_kronrod_f32(f: _F, a: _T, b: _T, pair: _P) -> RuleEstimate: ...
def qag(f: _F, a: _T, b: _T, pair: _P = ..., limit: int = 200, options: _O = None) -> _I: ...
def qag_f32(f: _F, a: _T, b: _T, pair: _P = ..., limit: int = 200, options: _O = None) -> _I: ...
def qags(f: _F, a: _T, b: _T, limit: int = 200, options: _O = None) -> _I: ...
def qags_f32(f: _F, a: _T, b: _T, limit: int = 200, options: _O = None) -> _I: ...
def qagi(f: _F, a: _T, b: _T, limit: int = 200, options: _O = None) -> _I: ...
def qagi_f32(f: _F, a: _T, b: _T, limit: int = 200, options: _O = None) -> _I: ...
def cauchy_pv(f: _F, a: _T, b: _T, c: _T, limit: int = 200, options: _O = None) -> _I: ...
def cauchy_pv_f32(f: _F, a: _T, b: _T, c: _T, limit: int = 200, options: _O = None) -> _I: ...
def cauchy_pv_infinite(f: _F, c: _T, limit: int = 200, options: _O = None) -> _I: ...
def cauchy_pv_infinite_f32(f: _F, c: _T, limit: int = 200, options: _O = None) -> _I: ...
def tanh_sinh(f: _F, a: _T, b: _T, options: _O = None) -> _I: ...
def tanh_sinh_f32(f: _F, a: _T, b: _T, options: _O = None) -> _I: ...
def exp_sinh(f: _F, a: _T, b: _T, options: _O = None) -> _I: ...
def exp_sinh_f32(f: _F, a: _T, b: _T, options: _O = None) -> _I: ...
def sinh_sinh(f: _F, options: _O = None) -> _I: ...
def sinh_sinh_f32(f: _F, options: _O = None) -> _I: ...
def romberg(f: _F, a: _T, b: _T, options: _O = None) -> _I: ...
def romberg_f32(f: _F, a: _T, b: _T, options: _O = None) -> _I: ...
def adaptive_simpson(f: _F, a: _T, b: _T, options: _O = None) -> _I: ...
def adaptive_simpson_f32(f: _F, a: _T, b: _T, options: _O = None) -> _I: ...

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
