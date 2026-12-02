#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given callable rules, when invoked, then native bits and errors agree."""

import math
import struct
from unittest import TestCase

import pytest
import ricemath_quad as ctypes
import ricemath_quad_pyo3 as quad

expect = TestCase().assertTrue


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_rules(suffix: str) -> None:
    """Given all ten routines, when integrating, then every field equals ctypes bits."""
    names = "gauss_legendre gauss_kronrod qag qags qagi tanh_sinh exp_sinh sinh_sinh"
    for name in (names + " romberg adaptive_simpson").split():
        infinite = name in {"qagi", "exp_sinh", "sinh_sinh"}
        f = (lambda x: 1 / (1 + x * x)) if infinite else (lambda x: x * x * x - x)
        args = [] if name == "sinh_sinh" else [0, math.inf if infinite else 2]
        args += [5 if name == "gauss_legendre" else 2] if name.startswith("gauss_") else []
        a, b = [getattr(m, name + suffix)(f, *args) for m in (quad, ctypes)]
        fields = (
            "result abserr resabs resasc evaluations"
            if name == "gauss_kronrod"
            else "value abserr evaluations steps status"
        )
        pairs = (
            [(a, b)]
            if name == "gauss_legendre"
            else [(getattr(a, k), getattr(b, k)) for k in fields.split()]
        )
        expect(all(struct.pack("d", float(x)) == struct.pack("d", float(y)) for x, y in pairs))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given invalid inputs or callbacks, when called, then exception fields agree."""
    for name, kwargs in [
        ("qag", {"limit": 51}),
        ("gauss_legendre", {"n": 21}),
        ("gauss_kronrod", {"pair": 0}),
    ]:
        with pytest.raises(ctypes.InvalidInputError) as expected:
            getattr(ctypes, name + suffix)(lambda x: x, 0, 2, **kwargs)
        with pytest.raises(quad.InvalidInputError) as actual:
            getattr(quad, name + suffix)(lambda x: x, 0, 2, **kwargs)
        expect(vars(actual.value) == vars(expected.value))
    marker = RuntimeError("callback")

    def fail(_x: float) -> float:
        raise marker

    for module in (ctypes, quad):
        with pytest.raises(module.NonFiniteValueError) as error:
            getattr(module, "qags" + suffix)(lambda _: math.nan, 0, 2)
        expect(math.isnan(error.value.value) and error.value.x == 1)
        with pytest.raises(RuntimeError) as caught:
            getattr(module, "qags" + suffix)(fail, 0, 2)
        expect(caught.value is marker)
        with pytest.raises(TypeError):
            getattr(module, "qags" + suffix)(lambda _: "bad", 0, 2)
