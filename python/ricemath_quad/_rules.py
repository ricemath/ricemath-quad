# Copyright (c) 2026 Kevin J. Rice
"""Callback quadrature rules and adaptive integration over the native library."""

import ctypes as ct
import math
import sys
from collections.abc import Callable
from dataclasses import dataclass
from enum import IntEnum
from functools import partial
from inspect import Parameter, Signature
from numbers import Real

from . import _native as native
from ._errors import check

_CALLBACK_ERROR = BaseException


class Status(IntEnum):
    """Native convergence status, including QUADPACK ier codes."""

    CONVERGED, SUBDIVISION_LIMIT, ROUNDOFF, BAD_INTEGRAND = range(4)
    NO_CONVERGENCE, DIVERGENT, EVALUATION_LIMIT, UNKNOWN = range(4, 8)


class Pair(IntEnum):
    """Supported Gauss-Kronrod pairs."""

    GK15, GK21, GK31, GK41, GK51, GK61 = range(1, 7)


@dataclass(frozen=True)
class Options:
    """Absolute and relative tolerances and callback evaluation budget."""

    epsabs: float
    epsrel: float
    max_evaluations: int


@dataclass(frozen=True)
class Integral:
    """Best integral estimate, error, work counts and convergence status."""

    value: float
    abserr: float
    evaluations: int
    steps: int
    status: Status


@dataclass(frozen=True)
class RuleEstimate:
    """Kronrod estimate, error, absolute integral and mean deviation."""

    result: float
    abserr: float
    resabs: float
    resasc: float
    evaluations: int


def _defaults(suffix: str) -> Options:
    """Read the native default tolerances and budget."""
    output = getattr(native, "rm_quad_options" + suffix)()
    check(getattr(native.lib, "rm_quad_options_default" + suffix)(ct.byref(output)), None)
    return Options(output.epsabs, output.epsrel, output.max_evaluations)


def _call(name: str, suffix: str, f: Callable[[float], float], *args: object) -> object:
    errors: list[BaseException] = []

    def callback(x: float, _ctx: object) -> float:
        if errors:
            return math.nan
        try:
            value = f(x)
            return _real(value)
        except _CALLBACK_ERROR:  # Callback exceptions must never cross the C ABI.
            errors.append(sys.exc_info()[1])
            return math.nan

    arguments = list(args)
    kind = "rule" if name == "gauss_kronrod" else "integral"
    scalar = ct.c_float if suffix else ct.c_double
    output = scalar() if name == "gauss_legendre" else getattr(native, "rm_quad_" + kind + suffix)()
    if not name.startswith("gauss_"):
        options = arguments.pop() or _defaults(suffix)
        options = getattr(native, "rm_quad_options" + suffix)(
            options.epsabs,
            options.epsrel,
            options.max_evaluations,
        )
        arguments.append(ct.byref(options))
    detail = getattr(native, "rm_quad_error" + suffix)()
    wrapped = (native.rm_quad_fn_f32 if suffix else native.rm_quad_fn)(callback)
    code = getattr(native.lib, "rm_quad_" + name + suffix)(
        wrapped,
        None,
        *arguments,
        ct.byref(output),
        ct.byref(detail),
    )
    if errors:
        raise errors[0]
    check(code, detail)
    if name == "gauss_legendre":
        return output.value
    values = [getattr(output, key) for key, _ in output._fields_]
    if kind == "rule":
        return RuleEstimate(*values)
    values[-1] = Status(values[-1])
    return Integral(*values)


def _real(value: object) -> float:
    if not isinstance(value, Real):
        message = "callback must return a real number"
        raise TypeError(message)
    return float(value)


def _bind(name: str, suffix: str) -> Callable:
    parameters = ["f"] + ([] if name == "sinh_sinh" else ["a", "b"])
    if name in ("gauss_legendre", "gauss_kronrod", "qag"):
        parameters += ["n" if name == "gauss_legendre" else "pair"]
    if name in ("qag", "qags", "qagi"):
        parameters += ["limit"]
    if not name.startswith("gauss_"):
        parameters += ["options"]
    defaults = {"limit": 200, "options": None}
    if name == "qag":
        defaults["pair"] = Pair.GK21
    signature = Signature(
        [
            Parameter(
                key,
                Parameter.POSITIONAL_OR_KEYWORD,
                default=defaults.get(key, Parameter.empty),
            )
            for key in parameters
        ],
    )

    def integrate(*args: object, **kwargs: object) -> float | RuleEstimate | Integral:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        return _call(name, suffix, *bound.arguments.values())

    integrate.__name__ = name + suffix
    integrate.__doc__ = f"Integrate a Python callback using the native {name} routine."
    integrate.__signature__ = signature
    return integrate


exports = ["Integral", "Options", "Pair", "RuleEstimate", "Status"]
for _suffix in ("", "_f32"):
    globals()["default_options" + _suffix] = partial(_defaults, _suffix)
    exports += ["default_options" + _suffix]
    for _name in (
        "gauss_legendre",
        "gauss_kronrod",
        "qag",
        "qags",
        "qagi",
        "tanh_sinh",
        "exp_sinh",
        "sinh_sinh",
        "romberg",
        "adaptive_simpson",
    ):
        globals()[_name + _suffix] = _bind(_name, _suffix)
        exports += [_name + _suffix]
