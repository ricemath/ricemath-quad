# Copyright (c) 2026 Kevin J. Rice
from collections.abc import Callable, Sequence
from enum import IntEnum
from types import ModuleType
from typing import Any

__version__: str
ricemath_quad_pyo3: ModuleType

class QuadError(Exception):
    code: int
    code_name: str

class InvalidInputError(QuadError):
    reason: str

class NonFiniteValueError(QuadError):
    x: float
    value: float

class Extrapolation:
    @property
    def value(self) -> float: ...
    @property
    def abserr(self) -> float: ...
    def __init__(self, value: float, abserr: float) -> None: ...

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

class LengthMismatchError(ValueError):
    argument: str
    expected: int
    found: int

class SampleLayoutError(ValueError):
    len: int
    series: int

class Options:
    @property
    def epsabs(self) -> float: ...
    @property
    def epsrel(self) -> float: ...
    @property
    def max_evaluations(self) -> int: ...
    def __init__(self, epsabs: float, epsrel: float, max_evaluations: int) -> None: ...

class Integral:
    @property
    def value(self) -> float: ...
    @property
    def abserr(self) -> float: ...
    @property
    def evaluations(self) -> int: ...
    @property
    def steps(self) -> int: ...
    @property
    def status(self) -> Status: ...
    def __init__(
        self, value: float, abserr: float, evaluations: int, steps: int, status: Status
    ) -> None: ...

class RuleEstimate:
    @property
    def result(self) -> float: ...
    @property
    def abserr(self) -> float: ...
    @property
    def resabs(self) -> float: ...
    @property
    def resasc(self) -> float: ...
    @property
    def evaluations(self) -> int: ...
    def __init__(
        self, result: float, abserr: float, resabs: float, resasc: float, evaluations: int
    ) -> None: ...

def default_options() -> Options: ...
def gauss_legendre(f: Callable[[float], float], a: float, b: float, n: int) -> float: ...
def gauss_kronrod(f: Callable[[float], float], a: float, b: float, pair: int) -> RuleEstimate: ...
def qag(
    f: Callable[[float], float],
    a: float,
    b: float,
    pair: int = ...,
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
def qagi(
    f: Callable[[float], float],
    a: float,
    b: float,
    limit: int = 200,
    options: Options | None = None,
) -> Integral: ...
def tanh_sinh(
    f: Callable[[float], float], a: float, b: float, options: Options | None = None
) -> Integral: ...
def exp_sinh(
    f: Callable[[float], float], a: float, b: float, options: Options | None = None
) -> Integral: ...
def sinh_sinh(f: Callable[[float], float], options: Options | None = None) -> Integral: ...
def romberg(
    f: Callable[[float], float], a: float, b: float, options: Options | None = None
) -> Integral: ...
def adaptive_simpson(
    f: Callable[[float], float], a: float, b: float, options: Options | None = None
) -> Integral: ...
def gauss_legendre_batch(
    f: Callable[[int, list[float]], Sequence[float]],
    a: Any,
    b: Any,
    n: int,
    out_value: Any,
    out_code: Any,
) -> None: ...
def trapezoid_batch(y: Any, series: int, dx: Any, out_value: Any, out_code: Any) -> None: ...
def simpson_batch(y: Any, series: int, dx: Any, out_value: Any, out_code: Any) -> None: ...
def default_options_f32() -> Options: ...
def gauss_legendre_f32(f: Callable[[float], float], a: float, b: float, n: int) -> float: ...
def gauss_kronrod_f32(
    f: Callable[[float], float], a: float, b: float, pair: int
) -> RuleEstimate: ...
def qag_f32(
    f: Callable[[float], float],
    a: float,
    b: float,
    pair: int = ...,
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
def qagi_f32(
    f: Callable[[float], float],
    a: float,
    b: float,
    limit: int = 200,
    options: Options | None = None,
) -> Integral: ...
def tanh_sinh_f32(
    f: Callable[[float], float], a: float, b: float, options: Options | None = None
) -> Integral: ...
def exp_sinh_f32(
    f: Callable[[float], float], a: float, b: float, options: Options | None = None
) -> Integral: ...
def sinh_sinh_f32(f: Callable[[float], float], options: Options | None = None) -> Integral: ...
def romberg_f32(
    f: Callable[[float], float], a: float, b: float, options: Options | None = None
) -> Integral: ...
def adaptive_simpson_f32(
    f: Callable[[float], float], a: float, b: float, options: Options | None = None
) -> Integral: ...
def gauss_legendre_batch_f32(
    f: Callable[[int, list[float]], Sequence[float]],
    a: Any,
    b: Any,
    n: int,
    out_value: Any,
    out_code: Any,
) -> None: ...
def trapezoid_batch_f32(y: Any, series: int, dx: Any, out_value: Any, out_code: Any) -> None: ...
def simpson_batch_f32(y: Any, series: int, dx: Any, out_value: Any, out_code: Any) -> None: ...
def batch_kernel() -> str: ...
