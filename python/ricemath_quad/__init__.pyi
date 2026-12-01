# Copyright (c) 2026 Kevin J. Rice
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from enum import IntEnum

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

__version__: str

def trapezoid(y: Sequence[float], dx: float) -> float: ...
def trapezoid_f32(y: Sequence[float], dx: float) -> float: ...
def trapezoid_x(x: Sequence[float], y: Sequence[float]) -> float: ...
def trapezoid_x_f32(x: Sequence[float], y: Sequence[float]) -> float: ...
def simpson(y: Sequence[float], dx: float) -> float: ...
def simpson_f32(y: Sequence[float], dx: float) -> float: ...
def epsilon_limit(terms: Sequence[float]) -> Extrapolation: ...
def epsilon_limit_f32(terms: Sequence[float]) -> Extrapolation: ...
def gauss_legendre_orders() -> tuple[int, ...]: ...
def pair_points(pair: int) -> int: ...
def default_options() -> Options: ...
def default_options_f32() -> Options: ...
def gauss_legendre(f: Callable[[float], float], a: float, b: float, n: int) -> float: ...
def gauss_legendre_f32(f: Callable[[float], float], a: float, b: float, n: int) -> float: ...
def gauss_kronrod(f: Callable[[float], float], a: float, b: float, pair: Pair) -> RuleEstimate: ...
def gauss_kronrod_f32(
    f: Callable[[float], float],
    a: float,
    b: float,
    pair: Pair,
) -> RuleEstimate: ...
def qag(
    f: Callable[[float], float],
    a: float,
    b: float,
    pair: Pair = ...,
    limit: int = 200,
    options: Options | None = None,
) -> Integral: ...
def qag_f32(
    f: Callable[[float], float],
    a: float,
    b: float,
    pair: Pair = ...,
    limit: int = 200,
    options: Options | None = None,
) -> Integral: ...
def qags(
    f: Callable[[float], float],
    a: float,
    b: float,
    limit: int = 200,
    options: Options | None = None,
) -> Integral: ...
def qags_f32(
    f: Callable[[float], float],
    a: float,
    b: float,
    limit: int = 200,
    options: Options | None = None,
) -> Integral: ...
def qagi(
    f: Callable[[float], float],
    a: float,
    b: float,
    limit: int = 200,
    options: Options | None = None,
) -> Integral: ...
def qagi_f32(
    f: Callable[[float], float],
    a: float,
    b: float,
    limit: int = 200,
    options: Options | None = None,
) -> Integral: ...
def tanh_sinh(
    f: Callable[[float], float],
    a: float,
    b: float,
    options: Options | None = None,
) -> Integral: ...
def tanh_sinh_f32(
    f: Callable[[float], float],
    a: float,
    b: float,
    options: Options | None = None,
) -> Integral: ...
def exp_sinh(
    f: Callable[[float], float],
    a: float,
    b: float,
    options: Options | None = None,
) -> Integral: ...
def exp_sinh_f32(
    f: Callable[[float], float],
    a: float,
    b: float,
    options: Options | None = None,
) -> Integral: ...
def sinh_sinh(f: Callable[[float], float], options: Options | None = None) -> Integral: ...
def sinh_sinh_f32(f: Callable[[float], float], options: Options | None = None) -> Integral: ...
def romberg(
    f: Callable[[float], float],
    a: float,
    b: float,
    options: Options | None = None,
) -> Integral: ...
def romberg_f32(
    f: Callable[[float], float],
    a: float,
    b: float,
    options: Options | None = None,
) -> Integral: ...
def adaptive_simpson(
    f: Callable[[float], float],
    a: float,
    b: float,
    options: Options | None = None,
) -> Integral: ...
def adaptive_simpson_f32(
    f: Callable[[float], float],
    a: float,
    b: float,
    options: Options | None = None,
) -> Integral: ...
