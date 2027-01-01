"""Generate independent typed verification inputs; never use crate outputs."""
from __future__ import annotations

import argparse
import csv
import datetime as dt
import functools
import hashlib
import importlib
import itertools
import math
import re
import struct
import sys
from contextlib import suppress
from decimal import Decimal, localcontext
from pathlib import Path
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from collections.abc import Callable

    from mpmath.ctx_mp_python import _mpf
    from numpy import ndarray

ROOT = Path(__file__).resolve().parents[2]
FINITE = ("gauss_legendre", "gauss_kronrod", "qag", "qags", "qagp",
          "tanh_sinh", "romberg", "adaptive_simpson")
ROUTINES = (*FINITE, "qagi", "exp_sinh", "sinh_sinh", "trapezoid",
            "trapezoid_x", "simpson", "epsilon_table")


def packages(upstream_src: Path | None) -> dict[str, str]:
    """Attempt imports of all permitted oracle modules without installing packages."""
    sys.path.insert(0, str(ROOT / "tools/oracle"))
    if upstream_src:
        sys.path.insert(0, str(upstream_src))
    versions = {}
    for name in ("mpmath", "scipy", "numpy", "gen_fixtures", "gen_qagp", "problems", "rules"):
        versions[name] = "unavailable"
        with suppress(Exception):
            module = importlib.import_module(name)
            versions[name] = getattr(module, "__version__", "repository")
    return versions


def fixture_bounds() -> set[tuple[float, float]]:
    """Collect existing bounds in both float types to reject rounded collisions."""
    forbidden = set()
    for path in (ROOT / "tests/fixtures").glob("*.tsv"):
        lines = (x for x in path.read_text().splitlines() if not x.startswith("#"))
        for row in csv.DictReader(lines, delimiter="\t"):
            if "a" in row and "b" in row:
                a, b = float(row["a"]), float(row["b"])
                forbidden.add((a, b))
                forbidden.add(tuple(struct.unpack("f", struct.pack("f", x))[0] for x in (a, b)))
    return forbidden


def atan(z: Decimal) -> Decimal:
    """Sum the convergent arctangent series for the Machin identity."""
    term, total, k = z, z, 1
    while abs(term) > Decimal("1e-65"):
        term *= -z * z
        total += term / (2 * k + 1)
        k += 1
    return total


def point(routine: str, i: int, pi: Decimal) -> tuple[float, float, float, int, Decimal]:
    """Evaluate closed forms from exact dyadic inputs, including sample regime changes."""
    a, b, p, n = 0.3125 + i / 32, 1.6875 + i / 16, 0.4375 + i / 32, i + 2
    A, B, P = map(Decimal, (a, b, p))
    value = (B * B - A * A) / 2 + P * (B - A)
    if routine in ("qagi", "exp_sinh"):
        a, b = (a, math.inf) if i != 1 else (-math.inf, -a)
        value = Decimal(1)
    elif routine == "sinh_sinh":
        a, b, value = -math.inf, math.inf, pi
    elif routine == "epsilon_table":
        value = P
    elif routine in ("trapezoid", "trapezoid_x", "simpson"):
        value = Decimal(n - 1) * P * (n + 1) / 2
    return a, b, p, n, value


try:
    import numpy as np
except ImportError:
    np = None

try:
    from scipy import integrate
except ImportError:
    integrate = None

try:
    import mpmath
except ImportError:
    mpmath = None


def scipy_value(
    routine: str,
    regime: str,
    span: tuple[float, float, float],
    ys: list[float] | None = None,
    xs: list[float] | None = None,
) -> str:
    """Route X: SciPy float64 value, or "-" when SciPy is not importable."""
    a, b, p = span
    if integrate is None:
        return "-"
    if routine in ("trapezoid", "trapezoid_x", "simpson"):
        fn = integrate.simpson if routine == "simpson" else integrate.trapezoid
        return format(float(fn(ys, x=xs)), ".17g")
    if routine == "epsilon_table" or routine in ("gauss_legendre", "gauss_kronrod"):
        return "-"
    if routine in ("tanh_sinh", "exp_sinh", "sinh_sinh"):
        return scipy_double_exponential(routine, regime, span)
    bound = a if math.isfinite(a) else b
    f = {"exp": math.exp, "cusp": lambda x: abs(x - p),
         "jump": lambda x: 1.0 if x < p else 3.0,
         "peak": lambda x: 1.0 / (1.0 / 64 + (x - p)**2),
         "sqrt": lambda x: 1.0 / math.sqrt(x - a)}.get(regime, lambda x: x + p)
    if routine == "qagi":
        def f(x: float) -> float:
            return 1.0 / (1.0 + abs(x - bound))**2
    pts = [p] if regime in ("cusp", "jump") else None
    return format(float(integrate.quad(f, a, b, points=pts, limit=50)[0]), ".17g")


def scipy_double_exponential(routine: str, regime: str, span: tuple[float, float, float]) -> str:
    """SciPy tanhsinh X, splitting cusps and shifting endpoint distances before rounding."""
    if np is None or integrate is None:
        return "-"
    numpy = np
    a, b, p = span
    bound = a if math.isfinite(a) else b
    def vector_f(x: ndarray) -> ndarray:
        with numpy.errstate(over="ignore", divide="ignore", invalid="ignore"):
            if routine == "exp_sinh":
                return 1.0 / (1.0 + numpy.abs(x - bound))**2
            if routine == "sinh_sinh":
                return 1.0 / (1.0 + (x - p)**2)
            return {"exp": numpy.exp, "cusp": lambda t: numpy.abs(t - p),
                    "sqrt": lambda t: 1.0 / numpy.sqrt(t)}.get(
                        regime, lambda t: t + p)(x)
    # Use u=x-a for the singular family, avoiding rounded x-a == 0 near a.
    spans = [(0.0, b-a)] if regime == "sqrt" else [(a, b)]
    if regime == "cusp":
        spans = [(a, p), (p, b)]
    results = [integrate.tanhsinh(vector_f, lo, hi) for lo, hi in spans]
    if not all(result.success for result in results):
        msg = f"SciPy tanhsinh did not converge: {routine}:{regime}"
        raise ValueError(msg)
    return format(math.fsum(float(result.integral) for result in results), ".17g")


def rule_sum(routine: str, xs: list, ys: list) -> _mpf:
    """Exact sampled-rule value in mpmath arithmetic (trapezoid, or composite Simpson)."""
    if mpmath is None:
        msg = "mpmath is required for sampled-rule sums (route O)"
        raise ValueError(msg)
    n = len(ys)
    if routine != "simpson" or n == 2:
        return mpmath.mpf(mpmath.fsum((xs[i+1]-xs[i])*(ys[i]+ys[i+1])/2 for i in range(n-1)))
    h = xs[1] - xs[0]
    stop = n-1 if n % 2 else n-2
    value = h/3 * mpmath.fsum(ys[i]+4*ys[i+1]+ys[i+2] for i in range(0, stop, 2))
    if n % 2 == 0:
        value += h * (5*ys[-1]/12 + 2*ys[-2]/3 - ys[-3]/12)
    return value


def mpmath_value(routine: str, regime: str, span: tuple, n: int,
                 samples: tuple[list, list] | None = None) -> str:
    """Route O: mpmath 60-digit quadrature of the integrand, or "-" without mpmath."""
    if mpmath is None:
        return "-"
    mp = mpmath
    with mp.workdps(60):
        a, b, p = (mp.mpf(x if isinstance(x, float) else str(x)) for x in span)
        if routine == "epsilon_table":
            value = p
        elif routine in ("trapezoid", "trapezoid_x", "simpson"):
            if samples is None:
                ys = [mp.mpf(i + 1) for i in range(n)]
                xs = [i * p for i in range(n)]
            else:
                xs, ys = ([mp.mpf(str(v)) for v in s] for s in samples)
            value = rule_sum(routine, xs, ys)
        elif routine in ("qagi", "exp_sinh"):
            bound = a if mp.isfinite(a) else b
            value = mp.quad(lambda x: 1 / (1 + abs(x - bound))**2, [a, b])
        elif routine == "sinh_sinh":
            value = mp.quad(lambda x: 1 / (1 + (x - p)**2), [-mp.inf, mp.inf])
        else:
            f = {"exp": mp.exp, "cusp": lambda x: abs(x - p),
                 "jump": lambda x: 1 if x < p else 3,
                 "peak": lambda x: 1 / (mp.mpf(1)/64 + (x - p)**2),
                 "sqrt": lambda x: 1 / mp.sqrt(x - a)}.get(regime, lambda x: x + p)
            value = mp.quad(f, [a, p, b] if regime in ("cusp", "jump") else [a, b])
        text = mp.nstr(value, 40)
        assert text is not None
        return format(Decimal(text), ".17g")


def finite_closed_form(regime: str, a: Decimal, b: Decimal, p: Decimal) -> Decimal:
    """Elementary antiderivatives at exact dyadic bounds, independent of quadrature."""
    if regime == "peak":
        if mpmath is None:
            msg = "mpmath is required for the peak antiderivative"
            raise ValueError(msg)
        with mpmath.workdps(60):
            A, B, P = (mpmath.mpf(str(x)) for x in (a, b, p))
            text = mpmath.nstr(8*(mpmath.atan(8*(B-P)) - mpmath.atan(8*(A-P))), 60)
            assert text is not None
            return Decimal(text)
    return {"exp": b.exp() - a.exp(), "cusp": ((p-a)**2 + (b-p)**2) / 2,
            "jump": (p-a) + 3*(b-p), "sqrt": 2*(b-a).sqrt()}[regime]


def extra_points(kind: str, ea: float, er: float, eps: float) -> list[str]:
    """Use elementary antiderivatives and exact sums on fresh typed dyadic data."""
    rows = []
    for routine in FINITE:
        if routine in {"gauss_legendre", "gauss_kronrod"}:
            continue  # Integral values cannot replace actual-node rule oracles.
        regimes = ("exp", "cusp") if routine != "qagp" else ("exp", "cusp", "jump")
        if routine in {"qags", "qagp", "tanh_sinh"}:
            regimes += ("sqrt",)
        regimes = {"qag": ("exp", "cusp", "peak")}.get(routine, regimes)
        for regime in regimes:
            a, b, p = Decimal("0.21875"), Decimal("1.59375"), Decimal("0.6875")
            value = finite_closed_form(regime, a, b, p)
            tol = 4*max(ea, er*abs(float(value))) + 64*eps*max(abs(float(value)), 1)
            selectors = [15, 21, 31, 41, 51, 61] if routine == "qag" else [21]
            rows.extend("	".join(map(str, (kind, f"{routine}:{regime}", a, b, p, selector,
                                           format(value, ".17g"),
                                           scipy_value(routine, regime,
                                                       (float(a), float(b), float(p))),
                                           mpmath_value(routine, regime, (a, b, p), 21),
                                           tol))) for selector in selectors)
    for routine in ("trapezoid", "trapezoid_x", "simpson"):
        for n in (2, 3, 4, 5, 6):
            p = Decimal("-0.34375")
            xs = [Decimal(i*i if routine == "trapezoid_x" else i)*p for i in range(n)]
            ys = [Decimal(i)**3 + Decimal("0.5") for i in range(n)]
            if routine != "simpson" or n == 2:
                value = sum((xs[i+1]-xs[i])*(ys[i]+ys[i+1])/2 for i in range(n-1))
            else:
                stop = n-1 if n % 2 else n-2
                value = p/3 * sum(ys[i]+4*ys[i+1]+ys[i+2] for i in range(0, stop, 2))
                if n % 2 == 0:
                    value += p * (5*ys[-1]/12 + 2*ys[-2]/3 - ys[-3]/12)
            tol = (2*n+8)*eps*abs(float(value))
            rows.append("	".join(map(str, (kind, f"{routine}:cubic", 0, 1, p, n,
                                           format(value, ".17g"),
                                           scipy_value(routine, "cubic", (0, 1, float(p)),
                                                       [float(y) for y in ys],
                                                       [float(x) for x in xs]),
                                           mpmath_value(routine, "cubic", (0, 1, p), n,
                                                        (xs, ys)), tol))))
    p = Decimal("0.71875")
    tol = 4*max(ea, er*float(p)) + 64*eps
    rows.append("	".join(map(str, (kind, "epsilon_table:alternating", 0, 1, p, 12,
                                   format(p, ".17g"), shanks_value(
                                       [typed(kind, float(p) + typed(kind, (-0.5)**i))
                                        for i in range(12)]),
                                   mpmath_value("epsilon_table", "alternating", (0, 1, p), 12),
                                   tol))))
    rows.extend(epsilon_boundaries(kind, ea, er, eps))
    return rows


def typed(kind: str, x: float) -> float:
    """Round one f64 operation result to the row type, as the Rust test does in T."""
    return x if kind == "f64" else struct.unpack("f", struct.pack("f", x))[0]


def shanks_value(terms: list[float]) -> str:
    """Route X: last even-column mpmath.shanks estimate on the same float terms.

    mpmath.shanks stops a row at a zero difference. With no estimate (constant
    sequence) the X value is the last term, which is the exact limit of the terms.
    """
    if mpmath is None:
        return "-"
    with mpmath.workprec(200):
        table = mpmath.shanks([mpmath.mpf(t) for t in terms])
        found = [row[j] for row in table for j in range(1, len(row), 2)]
        return format(float(found[-1] if found else mpmath.mpf(terms[-1])), ".17g")


def epsilon_boundaries(kind: str, ea: float, er: float, eps: float) -> list[str]:
    """Epsilon table rows t_i = p + a*b**i (D3.15 zero denominators, D3.16 precision loss).

    Columns a and b hold the amplitude and ratio. Each power and term is rounded to the
    row type in the same order as tests/sverif.rs. O is the exact limit p.
    """
    shift = 52 if kind == "f64" else 23
    cases = (("zero_constant", Decimal(0), Decimal("0.5"), Decimal("0.71875"), 6),
             ("zero_geometric", Decimal("0.25"), Decimal("-0.375"), Decimal("0.6875"), 10),
             ("zero_geometric", Decimal("-1.5"), Decimal("0.625"), Decimal("1.40625"), 12),
             ("precision_ulp", Decimal(2) ** -shift, Decimal("-0.5"), Decimal("1.09375"), 8),
             ("precision_ulp", Decimal(2) ** (2 - shift), Decimal("-0.5"), Decimal("1.09375"), 10),
             ("precision_cross", Decimal(2) ** (12 - shift), Decimal("-0.5"),
              Decimal("1.09375"), 16),
             ("zero_long", Decimal("0.25"), Decimal("-0.875"), Decimal("0.71875"), 80),
             ("precision_cross", Decimal(2) ** (6 - shift), Decimal("0.75"),
              Decimal("0.84375"), 24))
    rows = []
    for regime, a, b, p, n in cases:
        terms, power = [], 1.0
        for _ in range(n):
            terms.append(typed(kind, float(p) + typed(kind, float(a) * power)))
            power = typed(kind, power * float(b))
        tol = 4*max(ea, er*float(p)) + 64*eps*max(float(p), 1)
        rows.append("	".join(map(str, (kind, f"epsilon_table:{regime}", a, b, p, n,
                                       format(p, ".17g"), shanks_value(terms),
                                       mpmath_value("epsilon_table", regime, (a, b, p), n),
                                       tol))))
    return rows


def transition_points(kind: str, ea: float, er: float, eps: float) -> list[str]:
    """Route O: mpmath quad references for the acceptance-transition matrix (kind trans_*)."""
    if mpmath is None:
        msg = "mpmath is required for the trans_* rows (route O)"
        raise SystemExit(msg)
    mp: Any = mpmath
    rows = []
    a, b = "0.40625", "1.78125"
    with mp.workdps(60):
        ma, mb = mp.mpf(a), mp.mpf(b)
        cases = {
            **{f"{routine}:peak": (lambda x: 1 / (mp.mpf(1) / 64 + (x - 1) ** 2), mb)
               for routine in ("romberg", "adaptive_simpson", "qag")},
            "qags:sqrt": (lambda x: 1 / mp.sqrt(x - ma), mb),
            "qagi:lorentz": (lambda x: 1 / (1 + (x - ma) ** 2), mp.inf)}
        for name, (f, upper) in cases.items():
            infinite = upper == mp.inf
            value = float(mp.quad(f, [ma, upper] if infinite else [ma, 1, upper]))
            tol = 4 * max(ea, er * abs(value)) + 64 * eps * max(abs(value), 1)
            hi = "inf" if infinite else b
            # The oracle is itself the route O mpmath value, so the mpmath column repeats it.
            rows.append("\t".join(map(str, (f"trans_{kind}", name, a, hi, 0, 0,
                                           format(value, ".17g"), "-",
                                           format(value, ".17g"), tol))))
    return rows


Num = Any  # an mpmath mpf; mpmath ships no type stubs
mp: Any = None
with suppress(ImportError):
    mp = importlib.import_module("mpmath").mp

GL_ORDERS = (*range(1, 21), 24, 32, 40, 48, 64, 96, 128)
GK_GAUSS = {15: 7, 21: 10, 31: 15, 41: 20, 51: 25, 61: 30}
ULP = {"f64": (2.0 ** -52, 2.0 ** -1022), "f32": (2.0 ** -23, 2.0 ** -126)}


def legendre(n: int, x: Num) -> tuple[Num, Num | None]:
    """Return P_n(x) and P_n'(x) by the three-term recurrence (no derivative at the ends)."""
    p0, p1 = mp.mpf(1), x
    if n == 0:
        return p0, mp.mpf(0)
    for k in range(2, n + 1):
        p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
    if abs(x) == 1:
        return p1, None
    return p1, n * (x * p1 - p0) / (x * x - 1)


@functools.cache
def gauss_rule(n: int) -> list[tuple[Num, Num]]:
    """Gauss-Legendre nodes at 90 digits by Newton on P_n; weights 2/((1-x^2)P'^2)."""
    rule = []
    with mp.workdps(90):
        for i in range(1, n + 1):
            x = mp.cos(mp.pi * (i - mp.mpf(1) / 4) / (n + mp.mpf(1) / 2))
            for _ in range(100):
                value, slope = legendre(n, x)
                step = value / slope
                x -= step
                if abs(step) < mp.mpf(10) ** (-mp.dps + 5):
                    break
            slope = legendre(n, x)[1]
            rule.append((x, 2 / ((1 - x * x) * slope * slope)))
    return sorted(rule)


def stieltjes_coefficients(n: int) -> list[tuple[int, Num]]:
    """Legendre coefficients c_j of E_{n+1} = P_{n+1} + sum c_j P_j, orthogonal to P_n P_k."""
    aux = gauss_rule(2 * n)  # exact for the degree 3n+1 products below
    js = [j for j in range(n) if (j - n - 1) % 2 == 0]
    ks = list(range(1, n + 1, 2))
    if not js:
        return []
    matrix, rhs = mp.matrix(len(ks), len(js)), mp.matrix(len(ks), 1)
    for r, k in enumerate(ks):
        for c, j in enumerate(js):
            matrix[r, c] = mp.fsum(w * legendre(n, x)[0] * legendre(j, x)[0]
                                   * legendre(k, x)[0] for x, w in aux)
        rhs[r] = -mp.fsum(w * legendre(n, x)[0] * legendre(n + 1, x)[0] * legendre(k, x)[0]
                          for x, w in aux)
    coef = mp.lu_solve(matrix, rhs)
    return [(j, coef[c]) for c, j in enumerate(js)]


def stieltjes(n: int, coef: list[tuple[int, Num]], x: Num) -> Num:
    """Evaluate the Stieltjes polynomial E_{n+1} at x."""
    return legendre(n + 1, x)[0] + mp.fsum(c * legendre(j, x)[0] for j, c in coef)


@functools.cache
def kronrod_rule(n: int) -> list[tuple[Num, Num]]:
    """Kronrod 2n+1 rule at 90 digits: roots of E_{n+1} between Gauss nodes, P_0..P_2n exact."""
    with mp.workdps(90):
        gauss = [x for x, _ in gauss_rule(n)]
        root = functools.partial(stieltjes, n, stieltjes_coefficients(n))
        edges = [mp.mpf(-1), *gauss, mp.mpf(1)]
        nodes = sorted(gauss + [mp.findroot(root, pair, solver="anderson")
                                for pair in itertools.pairwise(edges)])
        vander, moments = mp.matrix(2 * n + 1, 2 * n + 1), mp.matrix(2 * n + 1, 1)
        moments[0] = 2
        for k in range(2 * n + 1):
            for c, x in enumerate(nodes):
                vander[k, c] = legendre(k, x)[0]
        weights = mp.lu_solve(vander, moments)
    return [(x, weights[c]) for c, x in enumerate(nodes)]


def float_nodes(rule: list[tuple[Num, Num]], span: tuple[float, float],
                kind: str) -> tuple[list[tuple[Num, Num]], Num]:
    """Map rule nodes with the typed rule arithmetic centr -+ hlgth * x; keep exact weights."""
    a, b = span
    centr, hlgth = typed(kind, 0.5 * (a + b)), typed(kind, 0.5 * (b - a))
    out = []
    for t, w in rule:
        x = typed(kind, float(abs(t)))
        absc = typed(kind, hlgth * x)
        node = typed(kind, centr - absc if t < 0 else centr + absc) if x else centr
        out.append((w, mp.mpf(node)))
    return out, mp.mpf(hlgth)


def qk_abserr(diff: Num, asc: Num, resabs: Num, kind: str) -> Num:
    """QUADPACK qk error estimate from |(resk - resg) * hlgth|, resasc and resabs."""
    eps, uflow = ULP[kind]
    err = abs(diff)
    if asc > 0 and err > 0:
        err = asc * min(1, (200 * err / asc) ** mp.mpf(1.5))
    if resabs > uflow / (50 * eps):
        err = max(50 * eps * resabs, err)
    return err


def node_row(head: tuple[str, str, int], span: tuple[float, float, float],
             value: Num, tol: Num) -> str:
    """Format one node-sum row; the upstream column is unused.

    The oracle is itself the route O mpmath sum, so the mpmath column repeats it.
    """
    kind, name, n = head
    oracle = mp.nstr(value, 17, strip_zeros=False)
    return "\t".join(map(str, (kind, name, *span, n, oracle, "-", oracle,
                               format(float(tol), ".17g"))))


def kronrod_rows(kind: str, name: str, span: tuple[float, float, float],
                 f: Callable[[Num], Num]) -> list[str]:
    """Kronrod result, resabs, resasc and abserr from 60-digit sums at the float nodes."""
    rows = []
    for k, g in GK_GAUSS.items():
        krule = kronrod_rule(g)
        gauss = {mp.nstr(x, 40): w for x, w in gauss_rule(g)}
        pts, h = float_nodes(krule, span[:2], kind)
        fx = [(w, f(x), gauss.get(mp.nstr(t, 40)))
              for (t, _), (w, x) in zip(krule, pts, strict=True)]
        resk = mp.fsum(w * y for w, y, _ in fx)
        resg = mp.fsum(gw * y for _, y, gw in fx if gw is not None)
        resabs = abs(h) * mp.fsum(abs(w * y) for w, y, _ in fx)
        resasc = abs(h) * mp.fsum(abs(w * (y - resk / 2)) for w, y, _ in fx)
        tol = 2 ** (2 * (k + 4) - 1).bit_length() * ULP[kind][0]  # k*eps, k=pow2ceil(2(k+4))
        delta = tol * (resabs + resasc)
        diff = abs((resk - resg) * h)
        corners = [qk_abserr(d, s, resabs, kind) for d in (diff + delta, max(diff - delta, 0))
                   for s in (resasc + delta, max(resasc - delta, 0))]
        lo, hi = min(corners) * (1 - tol), max(corners) * (1 + tol)
        prefix = f"gauss_kronrod:nodesum:{name}"
        rows += [node_row((kind, f"{prefix}:result", k), span, h * resk, tol * resabs),
                 node_row((kind, f"{prefix}:resabs", k), span, resabs, tol * resabs),
                 node_row((kind, f"{prefix}:resasc", k), span, resasc, delta),
                 node_row((kind, f"{prefix}:abserr", k), span, (lo + hi) / 2, (hi - lo) / 2)]
    return rows


def node_sum_rows(kind: str) -> list[str]:
    """D2.1, D2.2: 60-digit weighted sums at the actual typed float nodes of each rule.

    Nodes and weights come from mpmath at 90 digits; each node is rounded to float64 (the
    table type) and then to the typed float, and mapped with the rule arithmetic
    centr -+ hlgth * x in that float. f is evaluated exactly at the float nodes.
    """
    rows = []
    for i in range(2):
        span = (0.3125 + i / 32, 1.6875 + i / 16, 0.4375 + i / 32)
        cubic = functools.partial(mp.polyval, [1, 0, 0, mp.mpf(span[2])])  # x^3 + p
        for name, f in (("poly", cubic), ("exp", mp.exp)):
            for n in GL_ORDERS:
                rule = gauss_rule(n)
                with mp.workdps(60):
                    pts, h = float_nodes(rule, span[:2], kind)
                    value = h * mp.fsum(w * f(x) for w, x in pts)
                    resabs = abs(h) * mp.fsum(abs(w * f(x)) for w, x in pts)
                    tol = 2 ** (2 * (n + 4) - 1).bit_length() * ULP[kind][0]
                    rows.append(node_row((kind, f"gauss_legendre:nodesum:{name}", n), span,
                                         value, tol * resabs))
            for g in GK_GAUSS.values():
                kronrod_rule(g)
            with mp.workdps(60):
                rows += kronrod_rows(kind, name, span, f)
    return rows


def pinned_hashes() -> dict[str, str]:
    """Read the sha256 of each pinned QUADPACK file from NOTICE (no hash is typed here)."""
    found = {}
    for line in (ROOT / "NOTICE").read_text().splitlines():
        match = re.fullmatch(r"\s+(dq\w+\.f)\s+([0-9a-f]{64})\s*", line)
        if match:
            found[match.group(1)] = match.group(2)
    return found


def check_upstream(upstream_src: Path) -> dict[str, Path]:
    """Return the path of each pinned file; stop on a missing file or a sha256 mismatch."""
    paths, wrong = {}, []
    for name, digest in sorted(pinned_hashes().items()):
        path = upstream_src / name
        if not path.is_file():
            wrong.append(f"{name}: missing")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            wrong.append(f"{name}: sha256 differs from NOTICE")
        else:
            paths[name] = path
    if wrong or not paths:
        sys.exit(f"pinned QUADPACK sources rejected: {wrong or 'no NOTICE hashes'}")
    return paths


DECL = re.compile(r"^\s+subroutine\s+(\w+)\s*\(", re.IGNORECASE | re.MULTILINE)
KRONROD_FILES = ("dqk15.f", "dqk21.f", "dqk31.f", "dqk41.f", "dqk51.f", "dqk61.f")


def source_rows(kind: str, paths: dict[str, Path], eps: float) -> list[str]:
    """D1.10, D1.11: subroutine declarations and node/weight DATA of the pinned files.

    source_decl:<name> rows: one per declared subroutine; the upstream column is the file.
    source_gk:<xgk|wgk|wg> rows: a is the 1-based DATA index, n the Kronrod points of the
    pair, oracle the decimal string of the DATA statement, in source order.
    """
    sys.path.insert(0, str(ROOT / "tools/oracle"))
    read_quadpack = importlib.import_module("rules").read_quadpack  # generator DATA parser
    rows = []
    for name, path in paths.items():
        text = path.read_text(encoding="ascii")
        rows.extend("\t".join(map(str, (kind, f"source_decl:{decl.lower()}", 0, 0, 0, 0,
                                        "-", name, "-", 0)))
                    for decl in DECL.findall(text))
    for name in KRONROD_FILES:
        data = read_quadpack(paths[name])
        points = 2 * len(data["xgk"]) - 1
        for array, values in data.items():
            for i, value in enumerate(values, start=1):
                tol = 4 * eps * max(abs(float(value)), 2 ** -60)
                rows.append("\t".join(map(str, (kind, f"source_gk:{array}", i, 0, value,
                                                points, value, name, "-", tol))))
    return rows


def generate(upstream_src: Path | None) -> str:
    """Write Decimal closed forms and report unavailable oracle packages honestly."""
    versions, forbidden = packages(upstream_src), fixture_bounds()
    paths = check_upstream(upstream_src) if upstream_src else None
    pinned = "netlib-quadpack-sha256-NOTICE" if paths else "none"
    date = dt.datetime.now(dt.UTC).date()
    rows = [(f"# generator: tools/sverif/fresh_points.py {date} "
             f"python {sys.version.split()[0]} mpmath {versions['mpmath']} "
             f"scipy {versions['scipy']} numpy {versions['numpy']} upstream {pinned}"),
            ("# precision: 60 decimal digits; Decimal closed forms; "
             "route X SciPy 1.16.3 quad/tanhsinh/trapezoid/simpson in upstream column; "
             "route O mpmath 60-digit quad or exact rule sum in mpmath column; "
             "nodesum rows: mpmath 90-digit GL/Kronrod nodes, 60-digit sums at float nodes; "
             "all epsilon_table rows: X mpmath.shanks on the same float terms"),
            "kind\troutine\ta\tb\tparameter\tn\toracle\tupstream\tmpmath\ttol"]
    selectors = {"gauss_legendre": [*range(1, 21), 24, 32, 40, 48, 64, 96, 128],
                 "gauss_kronrod": [15, 21, 31, 41, 51, 61], "qag": [15, 21, 31, 41, 51, 61]}
    with localcontext(prec=60):
        pi = 16 * atan(Decimal(1) / 5) - 4 * atan(Decimal(1) / 239)
        for kind in ("f64", "f32"):
            ea, er, eps = ((1e-12, 1e-10, 2**-52) if kind == "f64"
                           else (1e-5, 1e-4, 2**-23))
            for routine in ROUTINES:
                for i in range(3):
                    a, b, p, n, value = point(routine, i, pi)
                    if routine in FINITE:
                        assert (a, b) not in forbidden
                    tol = 4 * max(ea, er * abs(float(value))) + 64 * eps * max(abs(float(value)), 1)
                    if routine in {"trapezoid", "trapezoid_x", "simpson"}:
                        tol = 2 ** (2 * (n + 4) - 1).bit_length() * eps * abs(float(value))
                    elif routine in {"gauss_legendre", "gauss_kronrod"}:
                        # Replay rule allowance k*eps*resabs: k=pow2ceil(2*(points+4)).
                        tol = 16 * eps * abs(float(value))
                    if routine == "epsilon_table":
                        up = shanks_value([typed(kind, p + typed(kind, 0.75**j))
                                           for j in range(12)])
                    elif routine in ("trapezoid", "trapezoid_x", "simpson"):
                        up = scipy_value(routine, "linear", (a, b, p),
                                         [float(j+1) for j in range(n)],
                                         [j*p for j in range(n)])
                    else:
                        up = scipy_value(routine, "linear", (a, b, p))
                    rows.extend("\t".join(map(str, (kind, routine, a, b, p, selector,
                                                  format(value, ".17g"), up,
                                                  mpmath_value(routine, "linear", (a, b, p),
                                                               selector), tol)))
                                for selector in selectors.get(routine, [n]))
            rows.extend(extra_points(kind, ea, er, eps))
            rows.extend(transition_points(kind, ea, er, eps))
            rows.extend(node_sum_rows(kind))
            if paths:
                rows.extend(source_rows(kind, paths, eps))
    return "\n".join(rows) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    parser.add_argument("--require-oracles", action="store_true",
                        help="require pinned O/X packages before generating evidence")
    args = parser.parse_args()
    if args.require_oracles:
        found = packages(args.upstream_src)
        expected = {"mpmath": "1.3.0", "scipy": "1.16.3"}
        missing = {name: found[name] for name, version in expected.items()
                   if found[name] != version}
        if missing:
            parser.error(f"pinned oracle packages required: {missing}")
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text(generate(args.upstream_src))
