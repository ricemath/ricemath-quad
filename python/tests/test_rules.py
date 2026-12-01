#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given callback rules, when called, then native results and errors survive."""

import math
from unittest import TestCase

import pytest
import ricemath_quad as quad

expect = TestCase().assertTrue


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_callback_errors(suffix: str) -> None:
    """Given invalid callbacks or arguments, when integrated, then errors survive."""
    routine = getattr(quad, "qags" + suffix)
    with pytest.raises(quad.InvalidInputError, match="limit must be 50, 200 or 1000"):
        routine(lambda x: x, 0, 2, limit=51)
    with pytest.raises(quad.NonFiniteValueError) as caught:
        routine(lambda _: math.nan, 0, 2)
    expect(caught.value.x == 1)
    error = RuntimeError("callback failure")

    def fail(_: float) -> float:
        raise error

    with pytest.raises(RuntimeError) as caught:
        routine(fail, 0, 2)
    expect(caught.value is error)
    for value in (None, "1", 1j):
        with pytest.raises(TypeError):
            routine(lambda _, value=value: value, 0, 2)
    with pytest.raises(quad.InvalidInputError):
        getattr(quad, "gauss_legendre" + suffix)(lambda x: x, 0, 2, 23)
    with pytest.raises(quad.InvalidInputError):
        getattr(quad, "gauss_kronrod" + suffix)(lambda x: x, 0, 2, 0)
