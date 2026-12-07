# Copyright (c) 2026 Kevin J. Rice
"""Structured exceptions for native return codes."""

import ctypes as ct

from ._native import lib


class QuadError(Exception):
    """A native quadrature call failed."""

    def __init__(self, code: int) -> None:
        self.code = code
        self.code_name: str = lib.rm_quad_code_name(code).decode()
        super().__init__(self.code_name)


class NonFiniteValueError(QuadError):
    """A callback returned a non-finite value at x."""

    def __init__(self, x: float, value: float) -> None:
        super().__init__(2)
        self.x, self.value = x, value


class InvalidInputError(QuadError):
    """The library rejected an input, with a reason."""

    def __init__(self, reason: str) -> None:
        super().__init__(3)
        self.reason = reason
        self.args = (reason,)


def check(code: int, detail: ct.Structure) -> None:
    """Raise the exception described by a native error detail."""
    code &= 0xFF
    match code:
        case 2:
            raise NonFiniteValueError(detail.expected_value, detail.found_value)
        case 3:
            raise InvalidInputError(detail.reason.decode())
        case _ if code:
            raise QuadError(code)


class LibraryNotFoundError(OSError):
    """The native library could not be loaded."""
