"""The problem catalog of ricemath-quad: the integrands, their limits and their exact values.

This is the only Python definition of the problems. gen_fixtures.py imports it.
tests/common/catalog.rs holds the same problems in Rust (f64 code through libm), in the same
order and with the same ids.

Source: the problems are defined for this crate (read: none). They are the usual test classes
of one-dimensional quadrature (smooth, peaked, oscillatory, end-point singularity, interior
singularity or kink, discontinuous, infinite range); no test set of a book or paper was read.
Each problem has a closed form (an antiderivative or a known value), evaluated in mpmath.

A family is written once, as code for two backends: `MP` (mpmath, exact math at the working
precision) and `FL` (Python floats and the C math library, the same operations in the same
order as the Rust code). The parameters are binary64 values; the exact value of the problem is
the integral of the mathematical function of the float code between the binary64 limits.
"""

from __future__ import annotations

import math
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from typing import Any, SupportsFloat, TypeAlias, TypedDict, Unpack

import mpmath
from mpmath import mpf

# mpmath ships no type stubs, so its number type is Any for the type checker.
Mpf: TypeAlias = Any
Num: TypeAlias = float | Mpf
Fn = Callable[[Num], Num]


def _guard(fn: Callable[..., float]) -> Callable[..., float]:
    def call(*args: float) -> float:
        try:
            return fn(*args)
        except OverflowError:
            return math.inf
        except (ValueError, ZeroDivisionError):
            return math.nan
    return call


class MP:
    """The mpmath backend: exact math at the working precision."""

    exp = staticmethod(mpmath.exp)
    expm1 = staticmethod(mpmath.expm1)
    log = staticmethod(lambda x: mpmath.log(x) if x != 0 else mpmath.ninf)
    sqrt = staticmethod(mpmath.sqrt)
    sin = staticmethod(mpmath.sin)
    cos = staticmethod(mpmath.cos)
    cosh = staticmethod(mpmath.cosh)
    fabs = staticmethod(abs)

    @staticmethod
    def pow(x: Mpf, y: Mpf) -> Mpf:
        """Return x^y, with the limits at x = 0 and exact integer powers of a negative x."""
        if x == 0:
            return mpf(0) if y > 0 else (mpf(1) if y == 0 else mpmath.inf)
        if x < 0 and y == int(y):
            return x ** int(y)
        return mpmath.power(x, y)

    @staticmethod
    def num(v: float) -> Mpf:
        """Return v as an mpmath number."""
        return mpf(v)


def _pow(x: float, y: float) -> float:
    if x == 0.0 and y < 0:
        return math.inf
    return math.pow(x, y)


def _log(x: float) -> float:
    if x == 0.0:
        return -math.inf
    return math.log(x)


def _div(a: float, b: float) -> float:
    if b == 0.0:
        return math.copysign(math.inf, a) if a != 0 else math.nan
    return a / b


class FL:
    """The float backend: Python floats and the C math library."""

    exp = staticmethod(_guard(math.exp))
    expm1 = staticmethod(_guard(math.expm1))
    log = staticmethod(_guard(_log))
    sqrt = staticmethod(_guard(math.sqrt))
    sin = staticmethod(math.sin)
    cos = staticmethod(math.cos)
    cosh = staticmethod(_guard(math.cosh))
    fabs = staticmethod(math.fabs)
    pow = staticmethod(_guard(_pow))

    @staticmethod
    def num(v: float) -> float:
        """Return v as a float."""
        return v


Backend = type[MP] | type[FL]


def div(M: Backend, a: Num, b: Num) -> Num:
    """Return a / b in the backend M, with the limits of a division by zero."""
    if M is FL:
        return _div(a, b)
    if b == 0:
        return mpmath.inf if a > 0 else (mpmath.ninf if a < 0 else mpmath.nan)
    return a / b


# ---- families: f(M, x, p). Keep the same operations in tests/common/catalog.rs. ----------------
# Each family is listed with its formula in words, as the comment above it.

FAMILIES = {
    # power: x to the power p0
    "power": lambda M, x, p: M.pow(x, p[0]),
    # exp: the exponential of p0 times x
    "exp": lambda M, x, p: M.exp(p[0] * x),
    # runge: one over one plus p0 times x squared
    "runge": lambda M, x, p: div(M, 1.0, 1.0 + p[0] * x * x),
    # cos: the cosine of p0 times x
    "cos": lambda M, x, p: M.cos(p[0] * x),
    # xsin: x times the sine of p0 times x
    "xsin": lambda M, x, p: x * M.sin(p[0] * x),
    # lorentz: one over the square of x minus p0 plus the square of p1
    "lorentz": lambda M, x, p: div(M, 1.0, (x - p[0]) * (x - p[0]) + p[1] * p[1]),
    # gpeak: the exponential of minus d squared, with d equal to x minus p0, over p1
    "gpeak": lambda M, x, p: M.exp(-(((x - p[0]) / p[1]) * ((x - p[0]) / p[1]))),
    # xlog: x to the power p0, times the natural log of x
    "xlog": lambda M, x, p: M.pow(x, p[0]) * M.log(x),
    # chebw: one over the square root of one minus x, times one plus x
    "chebw": lambda M, x, _p: div(M, 1.0, M.sqrt((1.0 - x) * (1.0 + x))),
    # sqrtends: the square root of x times one minus x
    "sqrtends": lambda M, x, _p: M.sqrt(x * (1.0 - x)),
    # logratio: the natural log of x, over one plus x
    "logratio": lambda M, x, _p: M.log(x) / (1.0 + x),
    # sqrt1p: the square root of one plus x
    "sqrt1p": lambda M, x, _p: M.sqrt(1.0 + x),
    # sinc: the sine of x, over x
    "sinc": lambda M, x, _p: div(M, M.sin(x), x),
    # logabs: the natural log of the absolute value of x minus p0
    "logabs": lambda M, x, p: M.log(M.fabs(x - p[0])),
    # absk: the absolute value of x minus p0
    "absk": lambda M, x, p: M.fabs(x - p[0]),
    # invsqrtabs: one over the square root of the absolute value of x minus p0
    "invsqrtabs": lambda M, x, p: div(M, 1.0, M.sqrt(M.fabs(x - p[0]))),
    # step: zero below p0, else one
    "step": lambda M, x, p: M.num(0.0) if x < p[0] else M.num(1.0),
    # gammaint: x to the power p0, times the exponential of minus x
    "gammaint": lambda M, x, p: M.pow(x, p[0]) * M.exp(-x),
    # invsqrt1px: one over one plus x, times the square root of x
    "invsqrt1px": lambda M, x, _p: div(M, 1.0, (1.0 + x) * M.sqrt(x)),
    # loglorentz: the natural log of x, over one plus x squared
    "loglorentz": lambda M, x, _p: M.log(x) / (1.0 + x * x),
    # sech: one over the hyperbolic cosine of x
    "sech": lambda M, x, _p: div(M, 1.0, M.cosh(x)),
    # alg2: one over the square of one plus x
    "alg2": lambda M, x, _p: div(M, 1.0, (1.0 + x) * (1.0 + x)),
    # alg4: one over one plus x to the fourth power
    "alg4": lambda M, x, _p: div(M, 1.0, 1.0 + x * x * x * x),
    # expcos: the exponential of minus x, times the cosine of x
    "expcos": lambda M, x, _p: M.exp(-x) * M.cos(x),
    # bose: x over expm1 of x
    "bose": lambda M, x, _p: div(M, x, M.expm1(x)),
}

CLASSES = ["smooth", "peaked", "oscillatory", "endpoint", "interior", "discontinuous", "infinite"]
INF = math.inf


def f_mp(family: str, x: Mpf, params: Sequence[float]) -> Mpf:
    """Return the integrand of the family at x in mpmath."""
    return FAMILIES[family](MP, x, [mpf(v) for v in params])


def f_fl(family: str, x: float, params: Sequence[float]) -> float:
    """Return the integrand of the family at x in floats (the same operations as the Rust code)."""
    return FAMILIES[family](FL, x, list(params))


# ---- exact values -----------------------------------------------------------------------------


def _anti_power(m: list[Mpf]) -> Fn:
    return lambda x: MP.pow(x, m[0] + 1) / (m[0] + 1)


def _anti_exp(m: list[Mpf]) -> Fn:
    return lambda x: mpmath.exp(m[0] * x) / m[0]


def _anti_runge(m: list[Mpf]) -> Fn:
    r = mpmath.sqrt(m[0])
    return lambda x: mpmath.atan(r * x) / r


def _anti_cos(m: list[Mpf]) -> Fn:
    return lambda x: mpmath.sin(m[0] * x) / m[0]


def _anti_xsin(m: list[Mpf]) -> Fn:
    k = m[0]
    return lambda x: (mpmath.sin(k * x) - k * x * mpmath.cos(k * x)) / (k * k)


def _anti_lorentz(m: list[Mpf]) -> Fn:
    c, e = m
    return lambda x: mpmath.atan((x - c) / e) / e


def _anti_gpeak(m: list[Mpf]) -> Fn:
    c, s = m
    return lambda x: mpmath.sqrt(mpmath.pi) * s / 2 * mpmath.erf((x - c) / s)


def _anti_xlog(m: list[Mpf]) -> Fn:
    a = m[0] + 1
    return lambda x: mpf(0) if x == 0 else MP.pow(x, a) * (mpmath.log(x) / a - 1 / (a * a))


def _anti_chebw(_m: list[Mpf]) -> Fn:
    return mpmath.asin


def _anti_sqrt1p(_m: list[Mpf]) -> Fn:
    return lambda x: 2 * mpmath.sqrt(1 + x) ** 3 / 3


def _anti_sinc(_m: list[Mpf]) -> Fn:
    return mpmath.si


def _anti_logabs(m: list[Mpf]) -> Fn:
    c = m[0]
    return lambda x: (x - c) * MP.log(abs(x - c)) - x if x != c else -x


def _anti_absk(m: list[Mpf]) -> Fn:
    c = m[0]
    return lambda x: (x - c) * abs(x - c) / 2


def _anti_invsqrtabs(m: list[Mpf]) -> Fn:
    c = m[0]
    return lambda x: mpmath.sign(x - c) * 2 * mpmath.sqrt(abs(x - c))


def _anti_step(m: list[Mpf]) -> Fn:
    c = m[0]
    return lambda x: max(x - c, mpf(0))


_ANTI: dict[str, Callable[[list[Mpf]], Fn]] = {
    "power": _anti_power,
    "exp": _anti_exp,
    "runge": _anti_runge,
    "cos": _anti_cos,
    "xsin": _anti_xsin,
    "lorentz": _anti_lorentz,
    "gpeak": _anti_gpeak,
    "xlog": _anti_xlog,
    "chebw": _anti_chebw,
    "sqrt1p": _anti_sqrt1p,
    "sinc": _anti_sinc,
    "logabs": _anti_logabs,
    "absk": _anti_absk,
    "invsqrtabs": _anti_invsqrtabs,
    "step": _anti_step,
}


def _anti(family: str, p: Sequence[float]) -> Fn | None:
    """Return an antiderivative F(x) in mpmath, or None."""
    m = [mpf(v) for v in p]
    build = _ANTI.get(family)
    if build is None:
        return None
    return build(m)


class NoClosedFormError(RuntimeError):
    """A problem has no value and its family has no antiderivative."""

    def __init__(self, id_: str) -> None:
        """Name the problem that has no closed form."""
        super().__init__(f"{id_}: no closed form")


def exact_value(prob: dict) -> Mpf:
    """Return the exact integral at the working precision."""
    if prob.get("value") is not None:
        return prob["value"]()
    F = _anti(prob["family"], prob["params"])
    if F is None:
        raise NoClosedFormError(prob["id"])
    return F(mpf(prob["b"])) - F(mpf(prob["a"]))


# ---- the catalog ------------------------------------------------------------------------------

PROBLEMS = []


class Options(TypedDict, total=False):
    """The optional fields of a problem, as the keyword arguments of add."""

    hard: bool
    value: Callable[[], Mpf] | None
    splits: Sequence[SupportsFloat]
    pieces: int
    osc: float | None
    power_map: int


@dataclass(frozen=True)
class _Fields:
    """The optional fields of a problem, with their defaults."""

    hard: bool = False
    value: Callable[[], Mpf] | None = None
    splits: Sequence[SupportsFloat] = ()
    pieces: int = 1
    osc: float | None = None
    power_map: int = 1


def add(id_: str, family: str, params: Sequence[SupportsFloat],
        limits: tuple[SupportsFloat, SupportsFloat], cls: str, **opts: Unpack[Options]) -> None:
    """Append a problem to PROBLEMS; limits is the pair (a, b)."""
    if cls not in CLASSES:
        raise ValueError(cls)
    a, b = limits
    o = _Fields(**opts)
    PROBLEMS.append({"id": id_, "family": family, "params": tuple(float(v) for v in params),
                     "a": float(a), "b": float(b), "cls": cls, "hard": o.hard,
                     "value": o.value, "splits": tuple(float(s) for s in o.splits),
                     "pieces": o.pieces, "osc": o.osc, "power_map": o.power_map})

pi = mpmath.pi
for k in (0, 1, 2, 3, 5, 10, 20, 40):
    add(f"power.k{k}", "power", [k], (0, 1), "smooth")
add("power.k3.wide", "power", [3], (-1, 2), "smooth")
add("power.k7.wide", "power", [7], (-1, 2), "smooth")
add("exp.c1", "exp", [1], (0, 1), "smooth")
add("exp.cm1", "exp", [-1], (0, 1), "smooth")
add("exp.c10", "exp", [10], (0, 1), "smooth")
add("exp.half.wide", "exp", [0.5], (-2, 3), "smooth")
add("runge.c1", "runge", [1], (-1, 1), "smooth")
add("runge.c25", "runge", [25], (-1, 1), "smooth")
add("runge.c1.wide", "runge", [1], (-4, 4), "smooth")
add("runge.c1e4", "runge", [1e4], (-1, 1), "peaked", splits=[0])
add("cos.k1", "cos", [1], (0, 1), "smooth")
add("cos.k10", "cos", [10], (0, 1), "smooth")
add("cos.k100", "cos", [100], (0, 1), "oscillatory", pieces=32)
add("cos.k1000", "cos", [1000], (0, 1), "oscillatory", pieces=320)
add("cos.k1.long", "cos", [1], (0, 100), "oscillatory", pieces=32)
add("xsin.k1", "xsin", [1], (0, 10), "smooth", pieces=4)
add("xsin.k20", "xsin", [20], (0, 10), "oscillatory", pieces=64)
add("lorentz.e1e-1", "lorentz", [0.3, 0.1], (0, 1), "peaked", splits=[0.3])
add("lorentz.e1e-2", "lorentz", [0.3, 0.01], (0, 1), "peaked", splits=[0.2, 0.3, 0.4])
add("lorentz.e1e-3", "lorentz", [0.7, 1e-3], (0, 1), "peaked", splits=[0.69, 0.7, 0.71])
add("lorentz.e1e-4", "lorentz", [0.5, 1e-4], (0, 1), "peaked", hard=True,
    splits=[0.499, 0.5, 0.501])
add("gpeak.s1e-1", "gpeak", [0.5, 0.1], (0, 1), "peaked", splits=[0.5])
add("gpeak.s1e-2", "gpeak", [0.25, 0.01], (0, 1), "peaked", splits=[0.2, 0.25, 0.3])
add("gpeak.unit.wide", "gpeak", [0, 1], (-3, 3), "smooth", splits=[0])
for tag, alpha in (("0.5", 0.5), ("1.5", 1.5), ("0.1", 0.1), ("m0.5", -0.5), ("m0.75", -0.75)):
    add(f"power.a{tag}", "power", [alpha], (0, 1), "endpoint", power_map=8)
add("power.am0.9", "power", [-0.9], (0, 1), "endpoint", hard=True, power_map=20)
add("power.am0.99", "power", [-0.99], (0, 1), "endpoint", hard=True, power_map=200)
add("xlog.a0", "xlog", [0], (0, 1), "endpoint")
add("xlog.a1", "xlog", [1], (0, 1), "endpoint")
add("xlog.am0.5", "xlog", [-0.5], (0, 1), "endpoint")
add("chebw.full", "chebw", [], (-1, 1), "endpoint", splits=[0])
add("chebw.half", "chebw", [], (0, 1), "endpoint")
add("sqrtends", "sqrtends", [], (0, 1), "endpoint", value=lambda: pi / 8)
add("logratio", "logratio", [], (0, 1), "endpoint", value=lambda: -pi**2 / 12)
add("sqrt1p", "sqrt1p", [], (0, 3), "smooth")
add("sinc.long", "sinc", [], (1, 100), "oscillatory", pieces=32)
add("logabs.c0.3", "logabs", [0.3], (0, 1), "interior", splits=[0.3])
add("logabs.c0.7", "logabs", [0.7], (0, 1), "interior", splits=[0.7])
add("invsqrtabs.c0.3", "invsqrtabs", [0.3], (0, 1), "interior", splits=[0.3])
add("invsqrtabs.c0.3.wide", "invsqrtabs", [0.3], (-1, 1), "interior", splits=[0.3])
add("absk.c0.3", "absk", [0.3], (0, 1), "interior", splits=[0.3])
add("absk.c1/3", "absk", [1 / 3], (0, 1), "interior", splits=[1 / 3])
add("absk.c0.5", "absk", [0.5], (0, 1), "interior", splits=[0.5])
add("step.c0.3", "step", [0.3], (0, 1), "discontinuous", splits=[0.3])
add("step.c0.5", "step", [0.5], (0, 1), "discontinuous", splits=[0.5])
add("step.c0.3.wide", "step", [0.3], (-1, 2), "discontinuous", splits=[0.3])
# infinite ranges
add("exp.cm1.inf", "exp", [-1], (0, INF), "infinite", value=lambda: mpf(1))
add("exp.cm0.5.inf", "exp", [-0.5], (1, INF), "infinite", value=lambda: 2 * mpmath.exp(-0.5))
add("exp.c1.minf", "exp", [1], (-INF, 0), "infinite", value=lambda: mpf(1))
add("exp.c2.minf", "exp", [2], (-INF, 1), "infinite", value=lambda: mpmath.exp(2) / 2)
add("runge.c1.inf", "runge", [1], (0, INF), "infinite", value=lambda: pi / 2)
add("runge.c1.both", "runge", [1], (-INF, INF), "infinite", value=lambda: pi)
add("runge.c1.minf", "runge", [1], (-INF, 0), "infinite", value=lambda: pi / 2)
add("runge.c1.from1", "runge", [1], (1, INF), "infinite", value=lambda: pi / 4)
add("gpeak.unit.both", "gpeak", [0, 1], (-INF, INF), "infinite", value=lambda: mpmath.sqrt(pi))
add("gpeak.unit.inf", "gpeak", [0, 1], (0, INF), "infinite", value=lambda: mpmath.sqrt(pi) / 2)
add("gpeak.s10.both", "gpeak", [0, 10], (-INF, INF), "infinite", value=lambda: 10 * mpmath.sqrt(pi))
add("gammaint.a1", "gammaint", [1], (0, INF), "infinite", value=lambda: mpf(1))
add("gammaint.a2.5", "gammaint", [2.5], (0, INF), "infinite", value=lambda: mpmath.gamma(3.5))
add("gammaint.am0.5", "gammaint", [-0.5], (0, INF), "infinite", value=lambda: mpmath.sqrt(pi),
    splits=[1])
add("invsqrt1px", "invsqrt1px", [], (0, INF), "infinite", value=lambda: pi, splits=[1])
add("loglorentz", "loglorentz", [], (0, INF), "infinite", value=lambda: mpf(0), splits=[1])
add("sech.both", "sech", [], (-INF, INF), "infinite", value=lambda: pi)
add("sech.inf", "sech", [], (0, INF), "infinite", value=lambda: pi / 2)
add("alg2.inf", "alg2", [], (0, INF), "infinite", value=lambda: mpf(1))
add("alg4.inf", "alg4", [], (0, INF), "infinite", value=lambda: pi / (2 * mpmath.sqrt(2)))
add("alg4.both", "alg4", [], (-INF, INF), "infinite", value=lambda: pi / mpmath.sqrt(2))
add("expcos.inf", "expcos", [], (0, INF), "infinite", value=lambda: mpf(1) / 2)
add("bose.inf", "bose", [], (0, INF), "infinite", value=lambda: pi**2 / 6)
add("sinc.from1", "sinc", [], (1, INF), "infinite", hard=True, value=lambda: pi / 2 - mpmath.si(1),
    osc=1)


def check_value(prob: dict, _dps: int) -> Mpf:
    """Return mpmath.quad of the problem, for the cross-check with the closed form.

    The interval is split at the singular points of the problem.
    """
    fam, p = prob["family"], prob["params"]
    f = lambda x: f_mp(fam, x, p)  # noqa: E731
    a, b = mpf(prob["a"]), mpf(prob["b"])
    if prob["osc"]:
        return mpmath.quadosc(f, [a, b], omega=prob["osc"])
    if prob["power_map"] > 1:
        # x = u^m (a = 0, b = 1) takes the end-point singularity away from the integrand.
        m = prob["power_map"]
        return mpmath.quad(lambda u: m * u ** (m - 1) * f(u**m), [a, b], maxdegree=10)
    pts = [a] + [mpf(s) for s in prob["splits"]] + [b]
    if prob["pieces"] > 1:
        n = prob["pieces"]
        pts = [a + (b - a) * i / n for i in range(n + 1)]
    return mpmath.quad(f, pts, maxdegree=10)
