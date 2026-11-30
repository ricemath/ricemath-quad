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

import math

import mpmath
from mpmath import mpf


def _guard(fn):
    def call(*args):
        try:
            return fn(*args)
        except OverflowError:
            return math.inf
        except (ValueError, ZeroDivisionError):
            return math.nan
    return call


class MP:
    exp = staticmethod(mpmath.exp)
    expm1 = staticmethod(mpmath.expm1)
    log = staticmethod(lambda x: mpmath.log(x) if x != 0 else mpmath.ninf)
    sqrt = staticmethod(mpmath.sqrt)
    sin = staticmethod(mpmath.sin)
    cos = staticmethod(mpmath.cos)
    cosh = staticmethod(mpmath.cosh)
    fabs = staticmethod(abs)

    @staticmethod
    def pow(x, y):
        if x == 0:
            return mpf(0) if y > 0 else (mpf(1) if y == 0 else mpmath.inf)
        if x < 0 and y == int(y):
            return x ** int(y)
        return mpmath.power(x, y)

    @staticmethod
    def num(v):
        return mpf(v)


def _pow(x, y):
    if x == 0.0 and y < 0:
        return math.inf
    return math.pow(x, y)


def _log(x):
    if x == 0.0:
        return -math.inf
    return math.log(x)


def _div(a, b):
    if b == 0.0:
        return math.copysign(math.inf, a) if a != 0 else math.nan
    return a / b


class FL:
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
    def num(v):
        return float(v)


def div(M, a, b):
    if M is FL:
        return _div(a, b)
    if b == 0:
        return mpmath.inf if a > 0 else (mpmath.ninf if a < 0 else mpmath.nan)
    return a / b


# ---- families: f(M, x, p). Keep the same operations in tests/common/catalog.rs. ----------------

FAMILIES = {
    # x^p0
    "power": lambda M, x, p: M.pow(x, p[0]),
    # exp(p0 x)
    "exp": lambda M, x, p: M.exp(p[0] * x),
    # 1 / (1 + p0 x x)
    "runge": lambda M, x, p: div(M, 1.0, 1.0 + p[0] * x * x),
    # cos(p0 x)
    "cos": lambda M, x, p: M.cos(p[0] * x),
    # x sin(p0 x)
    "xsin": lambda M, x, p: x * M.sin(p[0] * x),
    # 1 / ((x - p0)^2 + p1^2)
    "lorentz": lambda M, x, p: div(M, 1.0, (x - p[0]) * (x - p[0]) + p[1] * p[1]),
    # exp(-d^2), d = (x - p0) / p1
    "gpeak": lambda M, x, p: M.exp(-(((x - p[0]) / p[1]) * ((x - p[0]) / p[1]))),
    # x^p0 ln(x)
    "xlog": lambda M, x, p: M.pow(x, p[0]) * M.log(x),
    # 1 / sqrt((1 - x)(1 + x))
    "chebw": lambda M, x, p: div(M, 1.0, M.sqrt((1.0 - x) * (1.0 + x))),
    # sqrt(x (1 - x))
    "sqrtends": lambda M, x, p: M.sqrt(x * (1.0 - x)),
    # ln(x) / (1 + x)
    "logratio": lambda M, x, p: M.log(x) / (1.0 + x),
    # sqrt(1 + x)
    "sqrt1p": lambda M, x, p: M.sqrt(1.0 + x),
    # sin(x) / x
    "sinc": lambda M, x, p: div(M, M.sin(x), x),
    # ln|x - p0|
    "logabs": lambda M, x, p: M.log(M.fabs(x - p[0])),
    # |x - p0|
    "absk": lambda M, x, p: M.fabs(x - p[0]),
    # 1 / sqrt(|x - p0|)
    "invsqrtabs": lambda M, x, p: div(M, 1.0, M.sqrt(M.fabs(x - p[0]))),
    # 0 for x < p0, else 1
    "step": lambda M, x, p: M.num(0.0) if x < p[0] else M.num(1.0),
    # x^p0 exp(-x)
    "gammaint": lambda M, x, p: M.pow(x, p[0]) * M.exp(-x),
    # 1 / ((1 + x) sqrt(x))
    "invsqrt1px": lambda M, x, p: div(M, 1.0, (1.0 + x) * M.sqrt(x)),
    # ln(x) / (1 + x x)
    "loglorentz": lambda M, x, p: M.log(x) / (1.0 + x * x),
    # 1 / cosh(x)
    "sech": lambda M, x, p: div(M, 1.0, M.cosh(x)),
    # 1 / ((1 + x)(1 + x))
    "alg2": lambda M, x, p: div(M, 1.0, (1.0 + x) * (1.0 + x)),
    # 1 / (1 + x x x x)
    "alg4": lambda M, x, p: div(M, 1.0, 1.0 + x * x * x * x),
    # exp(-x) cos(x)
    "expcos": lambda M, x, p: M.exp(-x) * M.cos(x),
    # x / expm1(x)
    "bose": lambda M, x, p: div(M, x, M.expm1(x)),
}

CLASSES = ["smooth", "peaked", "oscillatory", "endpoint", "interior", "discontinuous", "infinite"]
INF = math.inf


def f_mp(family, x, params):
    return FAMILIES[family](MP, x, [mpf(v) for v in params])


def f_fl(family, x, params):
    return FAMILIES[family](FL, x, list(params))


# ---- exact values -----------------------------------------------------------------------------


def _anti(family, p):
    """An antiderivative F(x) in mpmath, or None."""
    m = [mpf(v) for v in p]
    if family == "power":
        return lambda x: MP.pow(x, m[0] + 1) / (m[0] + 1)
    if family == "exp":
        return lambda x: mpmath.exp(m[0] * x) / m[0]
    if family == "runge":
        r = mpmath.sqrt(m[0])
        return lambda x: mpmath.atan(r * x) / r
    if family == "cos":
        return lambda x: mpmath.sin(m[0] * x) / m[0]
    if family == "xsin":
        k = m[0]
        return lambda x: (mpmath.sin(k * x) - k * x * mpmath.cos(k * x)) / (k * k)
    if family == "lorentz":
        c, e = m
        return lambda x: mpmath.atan((x - c) / e) / e
    if family == "gpeak":
        c, s = m
        return lambda x: mpmath.sqrt(mpmath.pi) * s / 2 * mpmath.erf((x - c) / s)
    if family == "xlog":
        a = m[0] + 1
        return lambda x: mpf(0) if x == 0 else MP.pow(x, a) * (mpmath.log(x) / a - 1 / (a * a))
    if family == "chebw":
        return mpmath.asin
    if family == "sqrt1p":
        return lambda x: 2 * mpmath.sqrt(1 + x) ** 3 / 3
    if family == "sinc":
        return mpmath.si
    if family == "logabs":
        c = m[0]
        return lambda x: (x - c) * MP.log(abs(x - c)) - x if x != c else -x
    if family == "absk":
        c = m[0]
        return lambda x: (x - c) * abs(x - c) / 2
    if family == "invsqrtabs":
        c = m[0]
        return lambda x: mpmath.sign(x - c) * 2 * mpmath.sqrt(abs(x - c))
    if family == "step":
        c = m[0]
        return lambda x: max(x - c, mpf(0))
    return None


def exact_value(prob):
    """The exact integral at the working precision."""
    if prob.get("value") is not None:
        return prob["value"]()
    F = _anti(prob["family"], prob["params"])
    if F is None:
        raise RuntimeError(f"{prob['id']}: no closed form")
    return F(mpf(prob["b"])) - F(mpf(prob["a"]))


# ---- the catalog ------------------------------------------------------------------------------

PROBLEMS = []


def add(id_, family, params, a, b, cls, *, hard=False, value=None, splits=(), pieces=1, osc=None,
        power_map=1):
    if cls not in CLASSES:
        raise ValueError(cls)
    PROBLEMS.append(dict(id=id_, family=family, params=tuple(float(v) for v in params),
                         a=float(a), b=float(b), cls=cls, hard=hard, value=value,
                         splits=tuple(float(s) for s in splits), pieces=pieces, osc=osc,
                         power_map=power_map))


pi = mpmath.pi
for k in (0, 1, 2, 3, 5, 10, 20, 40):
    add(f"power.k{k}", "power", [k], 0, 1, "smooth")
add("power.k3.wide", "power", [3], -1, 2, "smooth")
add("power.k7.wide", "power", [7], -1, 2, "smooth")
add("exp.c1", "exp", [1], 0, 1, "smooth")
add("exp.cm1", "exp", [-1], 0, 1, "smooth")
add("exp.c10", "exp", [10], 0, 1, "smooth")
add("exp.half.wide", "exp", [0.5], -2, 3, "smooth")
add("runge.c1", "runge", [1], -1, 1, "smooth")
add("runge.c25", "runge", [25], -1, 1, "smooth")
add("runge.c1.wide", "runge", [1], -4, 4, "smooth")
add("runge.c1e4", "runge", [1e4], -1, 1, "peaked", splits=[0])
add("cos.k1", "cos", [1], 0, 1, "smooth")
add("cos.k10", "cos", [10], 0, 1, "smooth")
add("cos.k100", "cos", [100], 0, 1, "oscillatory", pieces=32)
add("cos.k1000", "cos", [1000], 0, 1, "oscillatory", pieces=320)
add("cos.k1.long", "cos", [1], 0, 100, "oscillatory", pieces=32)
add("xsin.k1", "xsin", [1], 0, 10, "smooth", pieces=4)
add("xsin.k20", "xsin", [20], 0, 10, "oscillatory", pieces=64)
add("lorentz.e1e-1", "lorentz", [0.3, 0.1], 0, 1, "peaked", splits=[0.3])
add("lorentz.e1e-2", "lorentz", [0.3, 0.01], 0, 1, "peaked", splits=[0.2, 0.3, 0.4])
add("lorentz.e1e-3", "lorentz", [0.7, 1e-3], 0, 1, "peaked", splits=[0.69, 0.7, 0.71])
add("lorentz.e1e-4", "lorentz", [0.5, 1e-4], 0, 1, "peaked", hard=True,
    splits=[0.499, 0.5, 0.501])
add("gpeak.s1e-1", "gpeak", [0.5, 0.1], 0, 1, "peaked", splits=[0.5])
add("gpeak.s1e-2", "gpeak", [0.25, 0.01], 0, 1, "peaked", splits=[0.2, 0.25, 0.3])
add("gpeak.unit.wide", "gpeak", [0, 1], -3, 3, "smooth", splits=[0])
for tag, alpha in (("0.5", 0.5), ("1.5", 1.5), ("0.1", 0.1), ("m0.5", -0.5), ("m0.75", -0.75)):
    add(f"power.a{tag}", "power", [alpha], 0, 1, "endpoint", power_map=8)
add("power.am0.9", "power", [-0.9], 0, 1, "endpoint", hard=True, power_map=20)
add("power.am0.99", "power", [-0.99], 0, 1, "endpoint", hard=True, power_map=200)
add("xlog.a0", "xlog", [0], 0, 1, "endpoint")
add("xlog.a1", "xlog", [1], 0, 1, "endpoint")
add("xlog.am0.5", "xlog", [-0.5], 0, 1, "endpoint")
add("chebw.full", "chebw", [], -1, 1, "endpoint", splits=[0])
add("chebw.half", "chebw", [], 0, 1, "endpoint")
add("sqrtends", "sqrtends", [], 0, 1, "endpoint", value=lambda: pi / 8)
add("logratio", "logratio", [], 0, 1, "endpoint", value=lambda: -pi**2 / 12)
add("sqrt1p", "sqrt1p", [], 0, 3, "smooth")
add("sinc.long", "sinc", [], 1, 100, "oscillatory", pieces=32)
add("logabs.c0.3", "logabs", [0.3], 0, 1, "interior", splits=[0.3])
add("logabs.c0.7", "logabs", [0.7], 0, 1, "interior", splits=[0.7])
add("invsqrtabs.c0.3", "invsqrtabs", [0.3], 0, 1, "interior", splits=[0.3])
add("invsqrtabs.c0.3.wide", "invsqrtabs", [0.3], -1, 1, "interior", splits=[0.3])
add("absk.c0.3", "absk", [0.3], 0, 1, "interior", splits=[0.3])
add("absk.c1/3", "absk", [1 / 3], 0, 1, "interior", splits=[1 / 3])
add("absk.c0.5", "absk", [0.5], 0, 1, "interior", splits=[0.5])
add("step.c0.3", "step", [0.3], 0, 1, "discontinuous", splits=[0.3])
add("step.c0.5", "step", [0.5], 0, 1, "discontinuous", splits=[0.5])
add("step.c0.3.wide", "step", [0.3], -1, 2, "discontinuous", splits=[0.3])
# infinite ranges
add("exp.cm1.inf", "exp", [-1], 0, INF, "infinite", value=lambda: mpf(1))
add("exp.cm0.5.inf", "exp", [-0.5], 1, INF, "infinite", value=lambda: 2 * mpmath.exp(-0.5))
add("exp.c1.minf", "exp", [1], -INF, 0, "infinite", value=lambda: mpf(1))
add("exp.c2.minf", "exp", [2], -INF, 1, "infinite", value=lambda: mpmath.exp(2) / 2)
add("runge.c1.inf", "runge", [1], 0, INF, "infinite", value=lambda: pi / 2)
add("runge.c1.both", "runge", [1], -INF, INF, "infinite", value=lambda: pi)
add("runge.c1.minf", "runge", [1], -INF, 0, "infinite", value=lambda: pi / 2)
add("runge.c1.from1", "runge", [1], 1, INF, "infinite", value=lambda: pi / 4)
add("gpeak.unit.both", "gpeak", [0, 1], -INF, INF, "infinite", value=lambda: mpmath.sqrt(pi))
add("gpeak.unit.inf", "gpeak", [0, 1], 0, INF, "infinite", value=lambda: mpmath.sqrt(pi) / 2)
add("gpeak.s10.both", "gpeak", [0, 10], -INF, INF, "infinite", value=lambda: 10 * mpmath.sqrt(pi))
add("gammaint.a1", "gammaint", [1], 0, INF, "infinite", value=lambda: mpf(1))
add("gammaint.a2.5", "gammaint", [2.5], 0, INF, "infinite", value=lambda: mpmath.gamma(3.5))
add("gammaint.am0.5", "gammaint", [-0.5], 0, INF, "infinite", value=lambda: mpmath.sqrt(pi),
    splits=[1])
add("invsqrt1px", "invsqrt1px", [], 0, INF, "infinite", value=lambda: pi, splits=[1])
add("loglorentz", "loglorentz", [], 0, INF, "infinite", value=lambda: mpf(0), splits=[1])
add("sech.both", "sech", [], -INF, INF, "infinite", value=lambda: pi)
add("sech.inf", "sech", [], 0, INF, "infinite", value=lambda: pi / 2)
add("alg2.inf", "alg2", [], 0, INF, "infinite", value=lambda: mpf(1))
add("alg4.inf", "alg4", [], 0, INF, "infinite", value=lambda: pi / (2 * mpmath.sqrt(2)))
add("alg4.both", "alg4", [], -INF, INF, "infinite", value=lambda: pi / mpmath.sqrt(2))
add("expcos.inf", "expcos", [], 0, INF, "infinite", value=lambda: mpf(1) / 2)
add("bose.inf", "bose", [], 0, INF, "infinite", value=lambda: pi**2 / 6)
add("sinc.from1", "sinc", [], 1, INF, "infinite", hard=True, value=lambda: pi / 2 - mpmath.si(1),
    osc=1)


def check_value(prob, dps):
    """mpmath.quad of the problem (interval split at its singular points), for the cross-check
    with the closed form."""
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
