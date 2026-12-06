"""Generate independent typed verification inputs; never use crate outputs."""
from __future__ import annotations

import argparse
import csv
import datetime
import importlib
import math
import struct
import sys
from decimal import Decimal, localcontext
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def generate(upstream_src: Path | None) -> str:
    """Use the permitted oracle when installed, otherwise exact decimal formulas."""
    sys.path.insert(0, str(ROOT / "tools/oracle"))
    versions = {}
    for name in ("mpmath", "gen_fixtures", "gen_qagp", "problems", "rules"):
        try:
            module = importlib.import_module(name)
            versions[name] = getattr(module, "__version__", "repository")
        except ImportError:
            versions[name] = "unavailable"
    upstream = "none"
    if upstream_src:
        sys.path.insert(0, str(upstream_src))
        try:
            upstream = importlib.import_module("scipy").__version__
        except ImportError:
            pass
    # Compare typed numerical inputs, not the textual spelling of a fixture row.
    forbidden = set()
    for path in (ROOT / "tests/fixtures").glob("*.tsv"):
        lines = (x for x in path.read_text().splitlines() if not x.startswith("#"))
        for row in csv.DictReader(lines, delimiter="\t"):
            if "a" in row and "b" in row:
                forbidden.add((float(row["a"]), float(row["b"])))
    rows = [f"# generator: tools/sverif/fresh_points.py {datetime.date.today()} "
            f"mpmath {versions['mpmath']} upstream {upstream}",
            "# precision: 60 decimal digits; fallback Decimal closed forms; X unavailable",
            "kind\troutine\ta\tb\tparameter\tn\toracle\tupstream\ttol"]
    finite = ("gauss_legendre", "gauss_kronrod", "qag", "qags", "qagp",
              "tanh_sinh", "romberg", "adaptive_simpson")
    routines = (*finite, "qagi", "exp_sinh", "sinh_sinh", "trapezoid",
                "trapezoid_x", "simpson", "epsilon_table")
    with localcontext() as context:
        context.prec = 60
        def atan(z: Decimal) -> Decimal:
            term, total, k = z, z, 1
            while abs(term) > Decimal("1e-65"):
                term *= -z * z
                total += term / (2 * k + 1)
                k += 1
            return total
        pi = 16 * atan(Decimal(1) / 5) - 4 * atan(Decimal(1) / 239)
        for kind in ("f64", "f32"):
            def typed(x: float) -> float:
                return x if kind == "f64" else struct.unpack("f", struct.pack("f", x))[0]
            ea, er, eps = ((1e-12, 1e-10, 2**-52) if kind == "f64"
                           else (1e-5, 1e-4, 2**-23))
            for routine in routines:
                for i in range(3):
                    a, b, p, n = typed(0.3125 + i / 32), typed(1.6875 + i / 16), typed(0.4375 + i / 32), i + 2
                    if routine == "gauss_legendre":
                        selectors = [*range(1, 21), 24, 32, 40, 48, 64, 96, 128]
                    elif routine in ("gauss_kronrod", "qag"):
                        selectors = [15, 21, 31, 41, 51, 61]
                    else:
                        selectors = [n]
                    if routine in ("qagi", "exp_sinh"):
                        a, b = (a, math.inf) if i != 1 else (-math.inf, -a)
                        value = Decimal(1)
                    elif routine == "sinh_sinh":
                        a, b, value = -math.inf, math.inf, pi
                    elif routine == "epsilon_table":
                        value = Decimal.from_float(p)
                    elif routine in ("trapezoid", "trapezoid_x", "simpson"):
                        # Linear dyadic samples: all three rules integrate exactly.
                        value = Decimal(n - 1) * Decimal.from_float(p) * (n + 1) / 2
                    else:
                        A, B, P = map(Decimal.from_float, (a, b, p))
                        value = (B * B - A * A) / 2 + P * (B - A)
                        assert (a, b) not in forbidden
                    tol = 4 * max(ea, er * abs(float(value))) + 64 * eps * max(abs(float(value)), 1)
                    if routine == "gauss_legendre" or routine == "gauss_kronrod":
                        tol = 128 * eps * abs(float(value))
                    for selector in selectors:
                        rows.append("\t".join(map(str, (kind, routine, a, b, p, selector,
                                                      format(value, ".17g"), "-", tol))))
    return "\n".join(rows) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    args = parser.parse_args()
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text(generate(args.upstream_src))
