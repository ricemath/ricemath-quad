# Copyright (c) 2026 Kevin J. Rice
"""Callback quadrature rules and adaptive integration over the native library."""

import ctypes as ct
import math
from collections.abc import Callable
from dataclasses import make_dataclass
from enum import IntEnum
from functools import partial
from inspect import Parameter, Signature
from numbers import Real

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
for _name, _schema in (
    ("Options", "epsabs epsrel max_evaluations"),
    ("Integral", "value abserr evaluations steps status"),
    ("RuleEstimate", "result abserr resabs resasc evaluations"),
):
    globals()[_name] = make_dataclass(
        _name,
        [
            (
                key,
                Status
                if key == "status"
                else int
                if key in ("max_evaluations", "evaluations", "steps")
                else float,
            )
            for key in _schema.split()
        ],
        frozen=True,
        namespace={"__module__": __name__, "__doc__": "Immutable native quadrature data."},
    )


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
            if isinstance(value, Real):
                return float(value)
            errors.append(TypeError("callback must return a real number"))
            return math.nan
        except _CALLBACK_ERROR as error:  # Callback exceptions must never cross the C ABI.
            errors.append(error)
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
    for _name in [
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
    ]:
        globals()[_name + _suffix] = _bind(_name, _suffix)
        exports += [_name + _suffix]
