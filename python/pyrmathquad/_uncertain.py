# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: ANN401
# Reason: values cross the C boundary as ctypes objects of many types.
"""Integrals of sampled data: weights, running integrals and uncertainty (ctypes layer)."""

import ctypes as ct
import inspect
from collections.abc import Sequence
from typing import Any

from . import _native as native
from ._errors import InvalidInputError, check

try:  # NumPy is optional: its arrays are passed without a copy.
    import numpy as np
except ImportError:  # pragma: no cover
    np = None

# name: (kind, arrays, scalars); kind: fill (array), one (number), unc ((value, uncertainty)).
_SPECS: dict[str, tuple[str, tuple[str, ...], tuple[str, ...]]] = {
    "weights_trapezoid_x": ("fill", ("x",), ()),
    "cumulative_trapezoid_x": ("fill", ("x", "y"), ()),
    "cumulative_trapezoid": ("fill", ("y",), ("dx",)),
    "weights_simpson_x": ("fill", ("x",), ()),
    "cumulative_simpson_x": ("fill", ("x", "y"), ()),
    "weights_between": ("fill", ("x",), ("a", "b")),
    "simpson_x": ("one", ("x", "y"), ()),
    "trapezoid_x_u": ("unc", ("x", "y", "u_y"), ()),
    "simpson_x_u": ("unc", ("x", "y", "u_y"), ()),
    "integral_u_cov": ("unc", ("weights", "y", "cov"), ()),
    "integral_u_with_common": ("unc", ("weights", "y", "u_y"), ("u_common",)),
    "trapezoid_xy_u": ("unc", ("x", "u_x", "y", "u_y"), ()),
    "peak_area_with_baseline": ("unc", ("x", "y", "u_y"), ("i_start", "i_end", "n_base")),
}
_COUNTS = ("i_start", "i_end", "n_base")


def _pair_type(suffix: str, scalar: Any) -> Any:
    return type(
        f"rm_quad_uncertain{suffix}",
        (ct.Structure,),
        {"_fields_": [("value", scalar), ("uncertainty", scalar)]},
    )


def _pointer_to(values: Sequence[float], scalar: Any, keep: list[Any]) -> Any:
    """Return a pointer to the values; a matching NumPy array is not copied."""
    wanted = "float32" if scalar is ct.c_float else "float64"
    if np is not None and isinstance(values, np.ndarray):
        array = np.ascontiguousarray(values, dtype=wanted)
        keep.append(array)
        return array.ctypes.data_as(ct.POINTER(scalar))
    array = (scalar * len(values))(*values)
    keep.append(array)
    return ct.cast(array, ct.POINTER(scalar))


def _make(name: str, suffix: str) -> Any:
    kind, arrays, scalars = _SPECS[name]
    scalar = ct.c_float if suffix else ct.c_double
    pair = _pair_type(suffix, scalar)
    pointer = ct.POINTER(scalar)
    function = getattr(native.lib, f"rm_quad_{name}{suffix}")
    argtypes: list[Any] = [pointer] * len(arrays) + [ct.c_size_t]
    argtypes += [ct.c_size_t if s in _COUNTS else scalar for s in scalars]
    if name == "simpson_x_u":
        argtypes.append(pointer)
    argtypes.append(pointer if kind in ("fill", "one") else ct.POINTER(pair))
    argtypes.append(ct.POINTER(native.rm_quad_error_detail))
    function.argtypes, function.restype = argtypes, ct.c_int32
    sample_arrays = [a for a in arrays if a != "cov"]

    def call(*args: Any) -> Any:
        values = dict(zip(arrays + scalars, args, strict=True))
        n = len(values[arrays[0]])
        if any(len(values[a]) != n for a in sample_arrays) or (
            "cov" in values and len(values["cov"]) != n * n
        ):
            msg = "arrays must have the lengths that the call requires"
            raise InvalidInputError(msg)
        keep: list[Any] = []
        call_args: list[Any] = [_pointer_to(values[a], scalar, keep) for a in arrays]
        call_args.append(n)
        call_args += [values[s] for s in scalars]
        if name == "simpson_x_u":
            call_args.append(_pointer_to([0.0] * n, scalar, keep))
        detail = native.rm_quad_error_detail()
        result: Any
        if kind == "fill":
            result = (scalar * n)()
            call_args.append(ct.cast(result, pointer))
        elif kind == "one":
            result = scalar()
            call_args.append(ct.byref(result))
        else:
            result = pair()
            call_args.append(ct.byref(result))
        check(function(*call_args, ct.byref(detail)), detail)
        if kind == "fill":
            return np.array(result) if np is not None and _is_numpy(args) else list(result)
        return result.value if kind == "one" else (result.value, result.uncertainty)

    names = [*arrays, *scalars]
    call.__signature__ = inspect.Signature(  # type: ignore[attr-defined]
        [inspect.Parameter(a, inspect.Parameter.POSITIONAL_OR_KEYWORD) for a in names]
    )
    call.__name__ = name + suffix
    call.__qualname__ = name + suffix
    call.__doc__ = f"Call rm_quad_{name}{suffix}; see the Python page for inputs and result."
    return call


def _is_numpy(args: tuple[Any, ...]) -> bool:
    return np is not None and any(isinstance(a, np.ndarray) for a in args)


exports: dict[str, Any] = {}
for _name in _SPECS:
    for _suffix in ("", "_f32"):
        exports[_name + _suffix] = _make(_name, _suffix)
globals().update(exports)
