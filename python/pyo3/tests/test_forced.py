# Copyright (c) 2026 Kevin J. Rice
"""Given forced cases, when the pyo3 routines compute, then each nonconverged status is returned."""

import math
import sys
from collections.abc import Callable
from typing import Any

import pytest
from pyrmathquad import _native_pyo3 as quad  # pyright: ignore[reportMissingModuleSource]

EPS = {"": sys.float_info.epsilon, "_f32": 2.0**-23}


def options(
    suffix: str, epsabs: float, epsrel: float, budget: int | None = None
) -> object:
    """Build an Options record from the defaults of the precision."""
    default = getattr(quad, "default_options" + suffix)()
    return quad.Options(
        epsabs, epsrel, default.max_evaluations if budget is None else budget
    )


def cases(
    suffix: str,
) -> list[tuple[str, Any, Callable[[float], float], Callable[..., Any]]]:
    """List (label, status, routine, call, integrand) for the six forced statuses."""
    width = 100 * EPS[suffix]
    cut = 1 + 0.3 * width

    def fn(name: str) -> Callable[..., Any]:
        return getattr(quad, name + suffix)

    def wave(x: float) -> float:
        return math.sin(1000 * x)

    return [
        (
            "budget",
            quad.Status.EVALUATION_LIMIT,
            wave,
            lambda f: fn("qag")(f, 0.0, 1.0, 2, 200, options(suffix, 1e-14, 0.0, 100)),
        ),
        (
            "roundoff",
            quad.Status.ROUNDOFF,
            lambda _x: 1.0,
            lambda f: fn("qags")(f, 0.0, 1.0, 200, options(suffix, 1e-30, 0.0)),
        ),
        (
            "workspace",
            quad.Status.SUBDIVISION_LIMIT,
            wave,
            lambda f: fn("qag")(
                f, 0.0, 1.0, 2, 50, options(suffix, 1e-14, 0.0, 1_000_000)
            ),
        ),
        (
            "small interval",
            quad.Status.BAD_INTEGRAND,
            lambda x: -1.0 if x < cut else 1.0,
            lambda f: fn("qag")(
                f, 1.0, 1.0 + width, 2, 50, options(suffix, 1e-30, 0.0)
            ),
        ),
        (
            "level",
            quad.Status.NO_CONVERGENCE,
            lambda x: 1.0 if x == 0 else 0.0,
            lambda f: fn("romberg")(
                f, 0.0, 1.0, options(suffix, 1e-30, 0.0, (1 << 19) + 1)
            ),
        ),
        (
            "divergent",
            quad.Status.DIVERGENT,
            lambda x: 1 / (x * x),
            lambda f: fn("qags")(f, 0.0, 1.0, 200),
        ),
    ]


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_forced_statuses(suffix: str) -> None:
    """Given six forced cases, when computed, then each status and all fields come back."""
    for label, status, f, call in cases(suffix):
        count = [0]

        def counted(
            x: float, f: Callable[[float], float] = f, count: list = count
        ) -> float:
            count[0] += 1
            return f(x)

        r = call(counted)
        assert r.status == status, label
        assert r.evaluations == count[0], label
        assert math.isfinite(r.value), label
        assert math.isfinite(r.abserr), label
        assert r.abserr >= 0, label
        assert r.steps > 0, label
