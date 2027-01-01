"""Shared type selection without importing optional numeric packages."""

import ctypes as ct
import inspect
import math
import sys
from collections.abc import Callable, Iterator, Sequence
from functools import wraps
from typing import Any, SupportsFloat, cast


def _leaves(value: object) -> Iterator[Any]:
    """Visit real entries without copying a caller's array."""
    if isinstance(value, Sequence) and not isinstance(value, (str, bytes)):
        for item in value:
            yield from _leaves(item)
    elif hasattr(value, "flat"):
        yield from value.flat
    else:
        yield value


def _float32(value: object) -> bool:
    """Recognize NumPy scalars only when NumPy is already loaded."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _bind(
    plain: Callable,
    f32: Callable | None,
    params: tuple[str, ...],
    real: tuple[str, ...],
    *,
    single: bool,
) -> Callable:
    """Wrap a backend function while retaining its name and public signature."""
    signature = inspect.signature(plain)

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        values = [v for p in real if p in bound.arguments for v in _leaves(bound.arguments[p])]
        numpy = sys.modules.get("numpy")
        if any(
            isinstance(v, bool) or (numpy is not None and isinstance(v, numpy.bool_))
            for v in values
        ):
            msg = "bool is not a real-number argument"
            raise TypeError(msg)
        use_single = single or (bool(values) and all(_float32(v) for v in values))
        if use_single:
            for value in values:
                number = float(cast("SupportsFloat", value))
                if math.isfinite(number) and not math.isfinite(ct.c_float(number).value):
                    msg = "real-number argument is outside the f32 range"
                    raise OverflowError(msg)
        target = f32 if use_single and f32 is not None else plain
        # Some ctypes sampled wrappers accept positional arguments only despite their signature.
        positional = [bound.arguments[p] for p in params if p in bound.arguments]
        return target(*positional)

    return call
