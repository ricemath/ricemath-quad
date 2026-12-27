# Copyright (c) 2026 Kevin J. Rice
"""Status and Pair are one IntEnum in both layers: members are int, plain integers work."""

import copy
import importlib
import pickle

import pyrmathquad
import pytest
from pyrmathquad import InvalidInputError, Pair, Status

LAYERS = ["ctypes", "pyo3"]


def _layer(name: str) -> object:
    """Return rule module for selected binding layer."""
    if name == "ctypes":
        return importlib.import_module("pyrmathquad._rules")
    try:
        return importlib.import_module("pyrmathquad._native_pyo3")
    except ImportError:
        pytest.skip("compiled pyo3 layer is not built here")


@pytest.mark.parametrize("layer", LAYERS)
def test_each_enum_member_is_an_int(layer: str) -> None:
    """Check exported enum members have integer type in each layer."""
    _layer(layer)
    assert issubclass(Status, int)
    assert issubclass(Pair, int)
    for member in (*Status, *Pair):
        assert isinstance(member, int)
        assert isinstance(member, pyrmathquad.Status | pyrmathquad.Pair)


@pytest.mark.parametrize("layer", LAYERS)
def test_results_hold_status_members(layer: str) -> None:
    """Check result status is the exported enum member."""
    module = _layer(layer)
    run = module.qag
    assert run(lambda x: x * x, 0.0, 1.0, pair=Pair.GK21).status is Status.CONVERGED
    assert run(lambda x: x * x, 0.0, 1.0, pair=Pair.GK21).status == 0


@pytest.mark.parametrize("layer", LAYERS)
def test_member_and_plain_integer_give_equal_results(layer: str) -> None:
    """Check enum and integer inputs produce equal result fields."""
    module = _layer(layer)
    member = module.qag(lambda x: x * x, 0.0, 1.0, pair=Pair.GK31)
    plain = module.qag(lambda x: x * x, 0.0, 1.0, pair=3)
    assert member.value == plain.value
    assert member.abserr == plain.abserr
    assert member.evaluations == plain.evaluations
    assert member.steps == plain.steps
    assert member.status == plain.status


@pytest.mark.parametrize("layer", LAYERS)
def test_wrong_integer_gives_the_same_error_class_and_text(layer: str) -> None:
    """Check invalid integer inputs raise matching errors."""
    module = _layer(layer)
    try:
        module.qag(lambda x: x, 0.0, 1.0, pair=99)
    except InvalidInputError as error:
        assert type(error).__name__ == "InvalidInputError"
        assert error.reason == "pair must be 1 to 6"
    else:
        pytest.fail("invalid pair did not raise InvalidInputError")


@pytest.mark.parametrize("layer", LAYERS)
def test_pickle_and_copy_keep_the_member(layer: str) -> None:
    """Check pickle and copy preserve enum members."""
    _layer(layer)
    for member in (Status.CONVERGED, Status.UNKNOWN, Pair.GK61):
        # Enum values are trusted literals created in this test.
        restored = pickle.loads(pickle.dumps(member))  # noqa: S301
        assert restored == member
        assert copy.copy(member) == member
        assert copy.deepcopy(member) == member
