"""Generate independent closed-form and scipy break-point reference rows."""

import argparse
import platform
from functools import partial
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy
from scipy.integrate import quad


def evaluate(kind: str, c: mp.mpf, p: mp.mpf, x: mp.mpf) -> mp.mpf:
    """Evaluate the independent high-precision test integrand."""
    if kind == "power":
        return abs(x - c) ** p
    if kind == "log":
        return mp.log(abs(x - c))
    if kind == "jump":
        return mp.mpf(1 if x < c else 3)
    return x * x


def generate(dtype: type[np.float64] | type[np.float32], date: str) -> str:
    """Cross-check closed forms at 60 digits and emit one precision's rows."""
    mp.mp.dps = 60
    ea, er = (1e-12, 1e-10) if dtype == np.float64 else (1e-5, 1e-4)
    lines = [
        (
            f"# generator: tools/oracle/gen_qagp.py 1.0; python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
            f"date {date}; 60 digits"
        ),
        "# O: closed forms checked by mpmath.quad over pieces; X: scipy quad(points, limit=50)",
        "# tol: 4 * max(epsabs, epsrel * |o|) + 64 * eps * max(l1, nf); l1=|o|, nf=1",
        "# expect: converged requires status and O/X tolerance; other rows name input errors",
        "routine\tkind\tc\tp\tpoints\to\tx\ttol\tepsabs\tepsrel\tmax_evals\texpect",
    ]
    cases = [
        ("power", c, p)
        for c, p in [
            (0.25, -0.5),
            (0.5, -0.5),
            (0.75, -0.5),
            (0.25, 0.5),
            (0.75, 0.5),
            (0.25, 1),
        ]
    ] + [("log", 0.25, 0), ("log", 0.5, 0), ("jump", 0.25, 0), ("smooth", 0.5, 0)]
    for kind, centre, power in cases:
        c, p = mp.mpf(centre), mp.mpf(power)
        if kind == "power":
            exact = (c ** (p + 1) + (1 - c) ** (p + 1)) / (p + 1)
        elif kind == "log":
            exact = c * mp.log(c) + (1 - c) * mp.log(1 - c) - 1
        elif kind == "jump":
            exact = 3 - 2 * c
        else:
            exact = mp.mpf(1) / 3
        f = partial(evaluate, kind, c, p)
        check = mp.quad(f, [0, c, 1])
        assert abs(check - exact) < mp.mpf("1e-28")
        reference = quad(
            lambda x, f=f: float(f(mp.mpf(x))),
            0,
            1,
            points=[float(c)],
            epsabs=ea,
            epsrel=er,
            limit=50,
            full_output=1,
        )
        assert len(reference) == 3
        tol = 4 * max(ea, er * abs(float(exact))) + 64 * np.finfo(dtype).eps * max(
            abs(float(exact)), 1
        )
        fields = [
            "qagp",
            kind,
            centre,
            power,
            centre,
            float(exact),
            reference[0],
            tol,
            ea,
            er,
            2079,
            "converged",
        ]
        lines.append("\t".join(map(str, fields)))
    for kind, points, expect in [
        ("power", "0.25,0.25", "points"),
        ("power", "nan", "points"),
        ("nonfinite", "0.25", "nonfinite"),
    ]:
        lines.append(
            f"qagp\t{kind}\t0.25\t1\t{points}\t0\t0\t0\t{ea}\t{er}\t2079\t{expect}"
        )
    return "\n".join(lines) + "\n"


def main() -> None:
    """Write reproducible fixtures for both float types."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    for dtype, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        (root / f"tests/data/qagp{suffix}.tsv").write_text(generate(dtype, args.date))


if __name__ == "__main__":
    main()
