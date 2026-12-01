# Copyright (c) 2026 Kevin J. Rice
"""Structured exceptions for native return codes."""

import ctypes as ct

from ._native import lib

NON_FINITE = 2
INVALID_INPUT = 3


class QuadError(Exception):
    """A native quadrature call failed."""

    def __init__(self, code: int) -> None:
        self.code = code
        self.code_name: str = lib.rm_quad_code_name(code).decode()
        super().__init__(self.code_name)


class NonFiniteValueError(QuadError):
    """A callback returned a non-finite value at x."""

    def __init__(self, x: float, value: float) -> None:
        super().__init__(NON_FINITE)
        self.x, self.value = x, value


class InvalidInputError(QuadError):
    """The library rejected an input, with a reason."""

    def __init__(self, reason: str) -> None:
        super().__init__(INVALID_INPUT)
        self.reason = reason
        self.args = (reason,)


def check(code: int, detail: ct.Structure) -> None:
    """Raise the exception described by a native error detail."""
    if code == NON_FINITE:
        raise NonFiniteValueError(detail.x, detail.value)
    if code == INVALID_INPUT:
        raise InvalidInputError(detail.reason.decode())
    if code:
        raise QuadError(code)
