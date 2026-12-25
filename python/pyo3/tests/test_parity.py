# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes layer and the pyo3 module, then names, signatures and errors agree."""

import enum
import inspect
from collections.abc import Callable
from typing import Any, cast
from unittest import TestCase

import pyrmathquad
import pytest
from pyrmathquad import (  # pyright: ignore[reportMissingModuleSource]
    _errors,
    _missing,
    _native_pyo3,  # pyright: ignore[reportMissingModuleSource]
    _rules,
    _sampled,
    _uncertain,
)

expect = TestCase().assertTrue
ERRORS = ("QuadError", "InvalidInputError", "NonFiniteValueError")


def ctypes_layer() -> dict:
    """Return the public names of the ctypes layer, as its __init__ exports them."""
    names = {n: getattr(_rules, n) for n in _rules.exports}
    names.update(
        {n: getattr(_sampled, n) for n in dir(_sampled) if n in pyrmathquad.__all__}
    )
    names.update(_uncertain.exports)
    names.update({n: getattr(_errors, n) for n in ERRORS})
    names["LibraryNotFoundError"] = _missing.LibraryNotFoundError
    expect(
        set(names) == set(pyrmathquad.__all__),
        sorted(set(pyrmathquad.__all__) ^ set(names)),
    )
    return names


def parameters(value: Callable[..., object]) -> list[tuple]:
    """Return name, kind and default of each parameter, enum defaults as int."""
    out = []
    for p in inspect.signature(value).parameters.values():
        default: Any = p.default
        if isinstance(default, enum.Enum) or type(default).__name__ in {
            "Pair",
            "Status",
        }:
            default = int(cast("Any", default))
        out.append((p.name, p.kind, default))
    return out


def test_import_uses_pyo3() -> None:
    """Given the built package, when pyrmathquad is imported, then the pyo3 module is in use."""
    expect(pyrmathquad.qag is _native_pyo3.qag)
    expect(pyrmathquad.__version__ == _native_pyo3.__version__)


def test_same_names_and_signatures() -> None:
    """Given each public ctypes name, then pyo3 has it with the same signature."""
    for name, reference in ctypes_layer().items():
        expect(hasattr(pyrmathquad, name), f"pyrmathquad lacks {name}")
        value = getattr(pyrmathquad, name)
        if isinstance(reference, type) and issubclass(reference, enum.Enum):
            members = {m.name: int(m.value) for m in reference}
            expect({k: int(getattr(value, k)) for k in members} == members, name)
        elif isinstance(reference, type) and issubclass(reference, BaseException):
            expect(isinstance(value, type) and issubclass(value, Exception), name)
        else:
            expect(parameters(value) == parameters(reference), name)


def test_same_error_classes() -> None:
    """Given both layers, then the error hierarchy and the raised class agree."""
    for name in ERRORS[1:]:
        expect(issubclass(getattr(pyrmathquad, name), pyrmathquad.QuadError), name)
        expect(issubclass(getattr(_errors, name), _errors.QuadError), name)
    expect(pyrmathquad.LibraryNotFoundError is _missing.LibraryNotFoundError)
    messages = []
    for layer, error in (
        (_native_pyo3, _native_pyo3.InvalidInputError),
        (_sampled, _errors.InvalidInputError),
    ):
        with pytest.raises(error) as caught:
            layer.trapezoid_x([0.0, 1.0], [1.0])
        messages.append((type(caught.value).__name__, str(caught.value)))
    expect(messages[0] == messages[1], str(messages))
