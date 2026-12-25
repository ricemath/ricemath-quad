# Copyright (c) 2026 Kevin J. Rice
"""Callback quadrature rules and adaptive integration over the native library."""

import ctypes as ct
import math
from collections.abc import Callable
from dataclasses import dataclass
from enum import IntEnum
from functools import partial
from inspect import Parameter, Signature
from numbers import Real
from typing import Any, cast

from . import _native as native
from ._errors import check

_CALLBACK_ERROR = BaseException


Status = IntEnum(
    "Status",
    "CONVERGED SUBDIVISION_LIMIT ROUNDOFF BAD_INTEGRAND "
    "NO_CONVERGENCE DIVERGENT EVALUATION_LIMIT UNKNOWN",
    start=0,
)
Pair = IntEnum("Pair", "GK15 GK21 GK31 GK41 GK51 GK61", start=1)


@dataclass(frozen=True)
class Options:
    """Immutable native quadrature tolerances and evaluation budget."""

    epsabs: float
    epsrel: float
    max_evaluations: int


@dataclass(frozen=True)
class Integral:
    """Immutable native integral result and convergence status."""

    value: float
    abserr: float
    evaluations: int
    steps: int
    status: Status


@dataclass(frozen=True)
class RuleEstimate:
    """Immutable native Gauss-Kronrod estimate and error measures."""

    result: float
    abserr: float
    resabs: float
    resasc: float
    evaluations: int


def _defaults(suffix: str) -> Options:
    """Read the native default tolerances and budget."""
    output = getattr(native, "rm_quad_options" + suffix)()
    detail = native.rm_quad_error_detail()
    check(
        getattr(native.lib, "rm_quad_options_default" + suffix)(ct.byref(output)),
        detail,
    )
    return Options(output.epsabs, output.epsrel, output.max_evaluations)


def _call(
    name: str,
    suffix: str,
    f: Callable[[float], float],
    *args: object,
) -> float | RuleEstimate | Integral:
    errors: list[BaseException] = []

    def callback(x: float, _ctx: object) -> float:
        if errors:
            return math.nan
        try:
            value = f(x)
            if isinstance(value, Real):
                return float(value)
        except (
            _CALLBACK_ERROR
        ) as error:  # Callback exceptions must never cross the C ABI.
            errors.append(error)
        else:
            errors.append(TypeError("callback must return a real number"))
        return math.nan

    wrapped = (native.rm_quad_fn_f32 if suffix else native.rm_quad_fn)(callback)
    try:
        return _call_native(name, suffix, wrapped, None, *args)
    finally:
        if errors:
            raise errors[0]


def _call_native(
    name: str,
    suffix: str,
    callback: object,
    ctx: object,
    *args: object,
) -> float | RuleEstimate | Integral:
    """Run a native callback with caller-owned context through the shared result handling."""
    arguments = list(args)
    kind = "rule" if name == "gauss_kronrod" else "integral"
    scalar = ct.c_float if suffix else ct.c_double
    # The ctypes output struct depends on the rule name, so its type is only known at run time.
    output: Any = (
        scalar()
        if name == "gauss_legendre"
        else getattr(native, "rm_quad_" + kind + suffix)()
    )
    if not name.startswith("gauss_"):
        options = cast("Options", arguments.pop() or _defaults(suffix))
        options_type = getattr(native, "rm_quad_options" + suffix)
        options = options_type(options.epsabs, options.epsrel, options.max_evaluations)
        arguments.append(ct.byref(options))
    detail = native.rm_quad_error_detail()
    function = getattr(native.lib, "rm_quad_" + name + suffix)
    code = function(callback, ctx, *arguments, ct.byref(output), ct.byref(detail))
    check(code, detail)
    if name == "gauss_legendre":
        return output.value
    if kind == "integral":
        return Integral(
            output.value,
            output.abserr,
            output.evaluations,
            output.steps,
            Status(output.status),
        )
    return RuleEstimate(
        output.result,
        output.abserr,
        output.resabs,
        output.resasc,
        output.evaluations,
    )


def _bind(name: str, suffix: str) -> Callable:
    parameters = ["f"] + ([] if name == "sinh_sinh" else ["a", "b"])
    if name == "cauchy_pv":
        parameters += ["c"]
    elif name == "cauchy_pv_infinite":
        parameters = ["f", "c"]
    if name in ("gauss_legendre", "gauss_kronrod", "qag"):
        parameters += ["n" if name == "gauss_legendre" else "pair"]
    if name in ("qag", "qags", "qagi", "cauchy_pv", "cauchy_pv_infinite"):
        parameters += ["limit"]
    if not name.startswith("gauss_"):
        parameters += ["options"]
    defaults = {"limit": 200, "options": None}
    if name == "qag":
        defaults["pair"] = Pair.GK21
    positional = Parameter.POSITIONAL_OR_KEYWORD
    signature = Signature(
        [
            Parameter(key, positional, default=defaults.get(key, Parameter.empty))
            for key in parameters
        ],
    )

    def integrate(*args: object, **kwargs: object) -> float | RuleEstimate | Integral:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        return _call(name, suffix, *bound.arguments.values())

    integrate.__name__ = name + suffix
    integrate.__doc__ = f"Integrate a Python callback with native {integrate.__name__}."
    integrate.__signature__ = signature
    return integrate


exports = ["Integral", "Options", "Pair", "RuleEstimate", "Status"]
for _suffix in ("", "_f32"):
    globals()["default_options" + _suffix] = partial(_defaults, _suffix)
    exports += ["default_options" + _suffix]
    for _name in native.rule_names.split():
        globals()[_name + _suffix] = _bind(_name, _suffix)
        exports += [_name + _suffix]
