# Copyright (c) 2026 Kevin J. Rice
from collections.abc import Sequence
from dataclasses import dataclass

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
__version__: str

class LibraryNotFoundError(OSError): ...

class QuadError(Exception):
    code: int
    code_name: str
    def __init__(self, code: int) -> None: ...

class InvalidInputError(QuadError):
    reason: str
    def __init__(self, reason: str) -> None: ...

class NonFiniteValueError(QuadError):
    x: float
    value: float
    def __init__(self, x: float, value: float) -> None: ...

@dataclass(frozen=True)
class Extrapolation:
    value: float
    abserr: float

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
