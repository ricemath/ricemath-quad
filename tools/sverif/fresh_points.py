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
        with suppress(ImportError):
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


def generate(upstream_src: Path | None) -> str:
    """Write Decimal closed forms and report unavailable oracle packages honestly."""
    versions, forbidden = packages(upstream_src), fixture_bounds()
    date = dt.datetime.now(dt.UTC).date()
    rows = [(f"# generator: tools/sverif/fresh_points.py {date} "
             f"mpmath {versions['mpmath']} upstream none"),
            "# precision: 60 decimal digits; Decimal closed forms; route X SKIPPED",
            "kind\troutine\ta\tb\tparameter\tn\toracle\tupstream\ttol"]
    selectors = {"gauss_legendre": [*range(1, 21), 24, 32, 40, 48, 64, 96, 128],
                 "gauss_kronrod": [15, 21, 31, 41, 51, 61], "qag": [15, 21, 31, 41, 51, 61]}
    with localcontext() as context:
        context.prec = 60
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
                    rows.extend("\t".join(map(str, (kind, routine, a, b, p, selector,
                                                  format(value, ".17g"), "-", tol)))
                                for selector in selectors.get(routine, [n]))
    return "\n".join(rows) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    args = parser.parse_args()
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text(generate(args.upstream_src))
