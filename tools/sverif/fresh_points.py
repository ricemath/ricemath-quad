"""Generate independent typed verification inputs; never use crate outputs."""
from __future__ import annotations

import argparse
import csv
import datetime as dt
import importlib
import math
import struct
import sys
from contextlib import suppress
from decimal import Decimal, localcontext
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from mpmath.ctx_mp_python import _mpf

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
    for name in ("mpmath", "scipy", "gen_fixtures", "gen_qagp", "problems", "rules"):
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
    f = {"exp": math.exp, "cusp": lambda x: abs(x - p),
         "jump": lambda x: 1.0 if x < p else 3.0,
         "sqrt": lambda x: 1.0 / math.sqrt(x - a)}.get(regime, lambda x: x + p)
    pts = [p] if regime in ("cusp", "jump") else None
    return format(float(integrate.quad(f, a, b, points=pts, limit=200)[0]), ".17g")


try:
    import mpmath
except ImportError:
    mpmath = None


def rule_sum(routine: str, xs: list, ys: list) -> _mpf:
    """Exact sampled-rule value in mpmath arithmetic (trapezoid, or composite Simpson)."""
    n = len(ys)
    if routine != "simpson" or n == 2:
        return mpmath.fsum((xs[i+1]-xs[i])*(ys[i]+ys[i+1])/2 for i in range(n-1))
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
    with mpmath.workdps(60):
        a, b, p = (mpmath.mpf(x if isinstance(x, float) else str(x)) for x in span)
        if routine == "epsilon_table":
            value = p
        elif routine in ("trapezoid", "trapezoid_x", "simpson"):
            if samples is None:
                ys = [mpmath.mpf(i + 1) for i in range(n)]
                xs = [i * p for i in range(n)]
            else:
                xs, ys = ([mpmath.mpf(str(v)) for v in s] for s in samples)
            value = rule_sum(routine, xs, ys)
        elif routine in ("qagi", "exp_sinh"):
            bound = a if mpmath.isfinite(a) else b
            value = mpmath.quad(lambda x: 1 / (1 + abs(x - bound))**2, [a, b])
        elif routine == "sinh_sinh":
            value = mpmath.quad(lambda x: 1 / (1 + (x - p)**2), [-mpmath.inf, mpmath.inf])
        else:
            f = {"exp": mpmath.exp, "cusp": lambda x: abs(x - p),
                 "jump": lambda x: 1 if x < p else 3,
                 "sqrt": lambda x: 1 / mpmath.sqrt(x - a)}.get(regime, lambda x: x + p)
            value = mpmath.quad(f, [a, p, b] if regime in ("cusp", "jump") else [a, b])
        return format(Decimal(mpmath.nstr(value, 40)), ".17g")


def extra_points(kind: str, ea: float, er: float, eps: float) -> list[str]:
    """Use elementary antiderivatives and exact sums on fresh typed dyadic data."""
    rows = []
    for routine in FINITE:
        if routine in {"gauss_legendre", "gauss_kronrod"}:
            continue  # Integral values cannot replace actual-node rule oracles.
        regimes = ("exp", "cusp") if routine != "qagp" else ("exp", "cusp", "jump")
        if routine in {"qags", "qagp", "tanh_sinh"}:
            regimes += ("sqrt",)
        for regime in regimes:
            a, b, p = Decimal("0.21875"), Decimal("1.59375"), Decimal("0.6875")
            value = {"exp": b.exp() - a.exp(),
                     "cusp": ((p-a)**2 + (b-p)**2) / 2,
                     "jump": (p-a) + 3*(b-p),
                     "sqrt": 2*(b-a).sqrt()}[regime]
            tol = 4*max(ea, er*abs(float(value))) + 64*eps*max(abs(float(value)), 1)
            rows.append("	".join(map(str, (kind, f"{routine}:{regime}", a, b, p, 21,
                                           format(value, ".17g"),
                                           scipy_value(routine, regime,
                                                       (float(a), float(b), float(p))),
                                           mpmath_value(routine, regime, (a, b, p), 21),
                                           tol))))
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
                                   format(p, ".17g"), "-",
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


def generate(upstream_src: Path | None) -> str:
    """Write Decimal closed forms and report unavailable oracle packages honestly."""
    versions, forbidden = packages(upstream_src), fixture_bounds()
    date = dt.datetime.now(dt.UTC).date()
    rows = [(f"# generator: tools/sverif/fresh_points.py {date} "
             f"python {sys.version.split()[0]} mpmath {versions['mpmath']} "
             f"scipy {versions['scipy']} upstream none"),
            ("# precision: 60 decimal digits; Decimal closed forms; "
             "route X SciPy 1.16.3 quad/trapezoid/simpson in upstream column; "
             "route O mpmath 60-digit quad or exact rule sum in mpmath column; "
             "epsilon_table zero_/precision_ rows: X mpmath.shanks on the same float terms"),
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
                    up = ("-" if routine in ("trapezoid", "trapezoid_x", "simpson", "qagi",
                                             "exp_sinh", "sinh_sinh", "epsilon_table")
                          else scipy_value(routine, "linear", (a, b, p)))
                    rows.extend("\t".join(map(str, (kind, routine, a, b, p, selector,
                                                  format(value, ".17g"), up,
                                                  mpmath_value(routine, "linear", (a, b, p),
                                                               selector), tol)))
                                for selector in selectors.get(routine, [n]))
            rows.extend(extra_points(kind, ea, er, eps))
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
