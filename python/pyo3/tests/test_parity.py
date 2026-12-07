#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes layer and the pyo3 module, then names, signatures and errors agree."""

import enum
import inspect
from unittest import TestCase

import pyrmquad
import pytest
from pyrmquad import _errors, _native_pyo3, _rules, _sampled

expect = TestCase().assertTrue
ERRORS = ("QuadError", "InvalidInputError", "NonFiniteValueError")


def ctypes_layer() -> dict:
    """Return the public names of the ctypes layer, as its __init__ exports them."""
    names = {n: getattr(_rules, n) for n in _rules.exports}
    names.update({n: getattr(_sampled, n) for n in dir(_sampled) if n in pyrmquad.__all__})
    names.update({n: getattr(_errors, n) for n in (*ERRORS, "LibraryNotFoundError")})
    expect(set(names) == set(pyrmquad.__all__), sorted(set(pyrmquad.__all__) ^ set(names)))
    return names


def parameters(value: object) -> list[tuple]:
    """Return name, kind and default of each parameter, enum defaults as int."""
    out = []
    for p in inspect.signature(value).parameters.values():
        default = p.default
        if isinstance(default, enum.Enum) or type(default).__name__ in {"Pair", "Status"}:
            default = int(default)
        out.append((p.name, p.kind, default))
    return out


def test_import_uses_pyo3() -> None:
    """Given the built package, when pyrmquad is imported, then the pyo3 module is in use."""
    expect(pyrmquad._backend is _native_pyo3)
    expect(pyrmquad.qag is _native_pyo3.qag)
    expect(pyrmquad.__version__ == _native_pyo3.__version__)


def test_same_names_and_signatures() -> None:
    """Given each public ctypes name, then pyo3 has it with the same signature."""
    for name, reference in ctypes_layer().items():
        expect(hasattr(pyrmquad, name), f"pyrmquad lacks {name}")
        value = getattr(pyrmquad, name)
        if isinstance(reference, type) and issubclass(reference, enum.Enum):
            members = {m.name: int(m) for m in reference}
            expect({k: int(getattr(value, k)) for k in members} == members, name)
        elif isinstance(reference, type) and issubclass(reference, BaseException):
            expect(isinstance(value, type) and issubclass(value, Exception), name)
        else:
            expect(parameters(value) == parameters(reference), name)


def test_same_error_classes() -> None:
    """Given both layers, then the error hierarchy and the raised class agree."""
    for name in ERRORS[1:]:
        expect(issubclass(getattr(pyrmquad, name), pyrmquad.QuadError), name)
        expect(issubclass(getattr(_errors, name), _errors.QuadError), name)
    expect(pyrmquad.LibraryNotFoundError is _errors.LibraryNotFoundError)
    for layer, errors in ((_native_pyo3, _native_pyo3), (_sampled, _errors)):
        with pytest.raises(errors.InvalidInputError) as caught:
            layer.pair_points(99)
        expect(type(caught.value).__name__ == "InvalidInputError")
    messages = []
    for layer, error in ((_native_pyo3, _native_pyo3.InvalidInputError), (_sampled, _errors.InvalidInputError)):
        with pytest.raises(error) as caught:
            layer.trapezoid_x([0.0, 1.0], [1.0])
        messages.append(type(caught.value).__name__)
    expect(messages[0] == messages[1], str(messages))
