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
                                                       (float(a), float(b), float(p))), tol))))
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
                                                       [float(x) for x in xs]), tol))))
    p = Decimal("0.71875")
    tol = 4*max(ea, er*float(p)) + 64*eps
    rows.append("	".join(map(str, (kind, "epsilon_table:alternating", 0, 1, p, 12,
                                   format(p, ".17g"), "-", tol))))
    return rows


GL_ORDERS = (*range(1, 21), 24, 32, 40, 48, 64, 96, 128)
GK_GAUSS = {15: 7, 21: 10, 31: 15, 41: 20, 51: 25, 61: 30}


def legendre(mp, n: int, x):
    """Return P_n(x) and P_n'(x) by the three-term recurrence."""
    p0, p1 = mp.mpf(1), x
    if n == 0:
        return p0, mp.mpf(0)
    for k in range(2, n + 1):
        p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
    if abs(x) == 1:
        return p1, None  # derivative unused at the ends
    return p1, n * (x * p1 - p0) / (x * x - 1)


def gauss_rule(mp, n: int) -> list[tuple[object, object]]:
    """Gauss-Legendre nodes by Newton on P_n at the mpmath precision; weights 2/((1-x^2)P'^2)."""
    rule = []
    for i in range(1, n + 1):
        x = mp.cos(mp.pi * (i - mp.mpf(1) / 4) / (n + mp.mpf(1) / 2))
        for _ in range(100):
            value, slope = legendre(mp, n, x)
            step = value / slope
            x -= step
            if abs(step) < mp.mpf(10) ** (-mp.dps + 5):
                break
        slope = legendre(mp, n, x)[1]
        rule.append((x, 2 / ((1 - x * x) * slope * slope)))
    return rule


def kronrod_rule(mp, n: int) -> list[tuple[object, object]]:
    """Kronrod 2n+1 rule: roots of the Stieltjes polynomial E_{n+1} (Legendre basis) between
    the Gauss nodes, and weights from exactness for P_0 to P_2n."""
    gauss = gauss_rule(mp, n)
    aux = gauss_rule(mp, 2 * n)  # exact for the degree 3n+1 products below

    def p(k, x):
        return legendre(mp, k, x)[0]

    js = [j for j in range(n) if (j - n - 1) % 2 == 0]
    ks = [k for k in range(1, n + 1, 2)]
    matrix = mp.matrix(len(ks), len(js))
    rhs = mp.matrix(len(ks), 1)
    for r, k in enumerate(ks):
        for c, j in enumerate(js):
            matrix[r, c] = mp.fsum(w * p(n, x) * p(j, x) * p(k, x) for x, w in aux)
        rhs[r] = -mp.fsum(w * p(n, x) * p(n + 1, x) * p(k, x) for x, w in aux)
    coef = mp.lu_solve(matrix, rhs) if js else []

    def stieltjes(x):
        return p(n + 1, x) + mp.fsum(coef[c] * p(j, x) for c, j in enumerate(js))

    edges = [mp.mpf(-1), *sorted(x for x, _ in gauss), mp.mpf(1)]
    new = [mp.findroot(stieltjes, (lo, hi), solver="anderson")
           for lo, hi in zip(edges, edges[1:])]
    nodes = sorted([x for x, _ in gauss] + new)
    vander = mp.matrix(2 * n + 1, 2 * n + 1)
    moments = mp.matrix(2 * n + 1, 1)
    moments[0] = 2
    for k in range(2 * n + 1):
        for c, x in enumerate(nodes):
            vander[k, c] = p(k, x)
    weights = mp.lu_solve(vander, moments)
    return [(x, weights[c]) for c, x in enumerate(nodes)]


def node_sum_rows(kind: str) -> list[str]:
    """D2.1, D2.2: 60-digit weighted sums at the actual typed float nodes of each rule.

    Nodes and weights come from mpmath at 90 digits; each node is rounded to float64 (the
    table type) and then to the typed float, and mapped with the rule arithmetic
    centr -+ hlgth * x in that float. f is evaluated exactly at the float nodes.
    """
    import mpmath
    mp = mpmath.mp
    to32 = (lambda x: struct.unpack("f", struct.pack("f", x))[0])
    rnd = to32 if kind == "f32" else (lambda x: x)
    eps, uflow = ((2.0 ** -52, 2.0 ** -1022) if kind == "f64" else (2.0 ** -23, 2.0 ** -126))
    rows = []

    def nodes(rule, a, b):
        centr, hlgth = rnd(0.5 * (a + b)), rnd(0.5 * (b - a))
        out = []
        for t, w in rule:
            x = rnd(float(abs(t)))
            absc = rnd(hlgth * x)
            node = centr if x == 0 else rnd(centr - absc if t < 0 else centr + absc)
            out.append((t, w, mp.mpf(node)))
        return out, mp.mpf(hlgth)

    def allowance(points):
        return 2 ** (2 * (points + 4) - 1).bit_length() * eps

    def row(name, a, b, p, n, value, tol):
        return "\t".join(map(str, (kind, name, a, b, p, n, mp.nstr(value, 17, strip_zeros=False),
                                   "-", format(float(tol), ".17g"))))

    mp.dps = 90
    gl = {n: gauss_rule(mp, n) for n in GL_ORDERS}
    gk = {k: (gauss_rule(mp, g), kronrod_rule(mp, g)) for k, g in GK_GAUSS.items()}
    mp.dps = 60
    for i in range(2):
        a, b, p = 0.3125 + i / 32, 1.6875 + i / 16, 0.4375 + i / 32
        fs = {"poly": lambda x, p=p: x ** 3 + mp.mpf(p), "exp": mp.exp}
        for regime, f in fs.items():
            for n in GL_ORDERS:
                pts, h = nodes(gl[n], a, b)
                value = h * mp.fsum(w * f(x) for _, w, x in pts)
                resabs = abs(h) * mp.fsum(abs(w * f(x)) for _, w, x in pts)
                rows.append(row(f"gauss_legendre:nodesum:{regime}", a, b, p, n, value,
                                allowance(n) * resabs))
            for k, (grule, krule) in gk.items():
                pts, h = nodes(krule, a, b)
                gnodes = {mp.nstr(t, 40) for t, _ in grule}
                fx = [(w, f(x), mp.nstr(t, 40) in gnodes) for t, w, x in pts]
                resk = mp.fsum(w * y for w, y, _ in fx)
                resg = mp.fsum(gw * f(x) for (t, gw), (_, _, x) in
                               zip(sorted(grule), [q for q in pts
                                                   if mp.nstr(q[0], 40) in gnodes]))
                assert sum(g for _, _, g in fx) == len(grule)
                resabs = abs(h) * mp.fsum(abs(w * y) for w, y, _ in fx)
                resasc = abs(h) * mp.fsum(abs(w * (y - resk / 2)) for w, y, _ in fx)
                delta = allowance(k) * (resabs + resasc)

                def abserr(diff, asc):
                    err = abs(diff)
                    if asc > 0 and err > 0:
                        err = asc * min(1, (200 * err / asc) ** mp.mpf(1.5))
                    if resabs > uflow / (50 * eps):
                        err = max(50 * eps * resabs, err)
                    return err

                diff = abs((resk - resg) * h)
                corners = [abserr(d, s) for d in (diff + delta, max(diff - delta, 0))
                           for s in (resasc + delta, max(resasc - delta, 0))]
                lo, hi = min(corners), max(corners)
                hi *= 1 + allowance(k)
                lo *= 1 - allowance(k)
                name = f"gauss_kronrod:nodesum:{regime}"
                rows.append(row(f"{name}:result", a, b, p, k, h * resk, allowance(k) * resabs))
                rows.append(row(f"{name}:resabs", a, b, p, k, resabs, allowance(k) * resabs))
                rows.append(row(f"{name}:resasc", a, b, p, k, resasc, delta))
                rows.append(row(f"{name}:abserr", a, b, p, k, (lo + hi) / 2, (hi - lo) / 2))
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
             "nodesum rows: mpmath 90-digit GL/Kronrod nodes, 60-digit sums at float nodes"),
            "kind\troutine\ta\tb\tparameter\tn\toracle\tupstream\ttol"]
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
                                                  format(value, ".17g"), up, tol)))
                                for selector in selectors.get(routine, [n]))
            rows.extend(extra_points(kind, ea, er, eps))
            rows.extend(node_sum_rows(kind))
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
