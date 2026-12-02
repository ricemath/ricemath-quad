# Copyright (c) 2026 Kevin J. Rice
from collections.abc import Sequence
from enum import IntEnum
from types import ModuleType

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
