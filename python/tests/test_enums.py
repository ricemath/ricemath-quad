# Copyright (c) 2026 Kevin J. Rice
"""Status and Pair are one IntEnum in both layers: members are int, plain integers work."""

import copy
import importlib
import pickle

import pytest

import pyrmathquad
from pyrmathquad import Pair, Status

LAYERS = ["ctypes", "pyo3"]


def _layer(name: str):
    """The module that holds the rule functions of one layer; skip the pyo3 layer when absent."""
    if name == "ctypes":
        return importlib.import_module("pyrmathquad._rules")
    try:
        return importlib.import_module("pyrmathquad._native_pyo3")
    except ImportError:
        pytest.skip("compiled pyo3 layer is not built here")


@pytest.mark.parametrize("layer", LAYERS)
def test_each_enum_member_is_an_int(layer: str) -> None:
    _layer(layer)
    assert issubclass(Status, int)
    assert issubclass(Pair, int)
    for member in [*Status, *Pair]:
        assert isinstance(member, int)
        assert isinstance(member, pyrmathquad.Status | pyrmathquad.Pair)


@pytest.mark.parametrize("layer", LAYERS)
def test_results_hold_status_members(layer: str) -> None:
    module = _layer(layer)
    result = module.qag(lambda x: x * x, 0.0, 1.0, pair=Pair.GK21)
    assert type(result.status) is Status
    assert result.status is Status.CONVERGED
    assert result.status == 0


@pytest.mark.parametrize("layer", LAYERS)
def test_member_and_plain_integer_give_equal_results(layer: str) -> None:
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
    module = _layer(layer)
    with pytest.raises(pyrmathquad.QuadError) as caught:
        module.qag(lambda x: x, 0.0, 1.0, pair=99)
    assert isinstance(caught.value, pyrmathquad.InvalidInputError)
    assert "pair" in str(caught.value)


@pytest.mark.parametrize("layer", LAYERS)
def test_pickle_and_copy_keep_the_member(layer: str) -> None:
    _layer(layer)
    for member in (Status.CONVERGED, Status.UNKNOWN, Pair.GK61):
        assert pickle.loads(pickle.dumps(member)) is member
        assert copy.copy(member) is member
        assert copy.deepcopy(member) is member
