"""Generate principal-value reference rows with mpmath at 60 digits (no code of the crate)."""

import argparse
import hashlib
import platform
from pathlib import Path

import mpmath as mp

EA, ER = "1e-11", "1e-11"


def exact(kind: str, n: int, a, b, c):
    """Closed form of the principal value of f(x)/(x - c) on [a, b]."""
    if kind == "const":
        return mp.log(abs((b - c) / (c - a))) if a < c < b else mp.log((b - c) / (a - c))
    if kind == "pow":
        # x^n = (x^n - c^n) + c^n: the first quotient is a polynomial.
        poly = sum(
            c ** (n - 1 - k) * (b ** (k + 1) - a ** (k + 1)) / (k + 1) for k in range(n)
        )
        return poly + c**n * exact("const", 0, a, b, c)
    if kind == "exp":
        # e^x/(x-c): u = x - c gives e^c (Ei(b - c) - Ei(a - c)).
        return mp.exp(c) * (mp.ei(b - c) - mp.ei(a - c))
    raise ValueError(kind)


def integrand(kind: str, n: int):
    return {"const": lambda x: 1, "pow": lambda x: x**n, "exp": mp.exp}[kind]


@mp.workdps(60)
def generate(date: str) -> str:
    lines = [
        f"# generator: tools/oracle/gen_principal_value.py 1.0; python {platform.python_version()}; "
        f"mpmath {mp.__version__}; date {date}; 60 digits",
        "# o: closed form (log, polynomial division, Ei), checked against mpmath.quad of the "
        "symmetric difference quotient plus the outer part",
        "# whole: PV on the whole line of 1/(1+x^2): -pi c/(1+c^2), checked by mpmath.quad",
        "routine\tkind\tn\ta\tb\tc\to\tepsabs\tepsrel\texpect",
    ]
    cases = []
    for c in ("0.5", "0.1", "0.9", "0.37", "0.01"):
        cases.append(("const", 0, "0", "1", c))
    for n in (1, 2, 3, 5, 8):
        for c in ("0.5", "0.2"):
            cases.append(("pow", n, "0", "1", c))
    for a, b, c in (("0", "1", "0.5"), ("-1", "2", "0.3"), ("0", "1", "0.05"),
                    ("-2", "1", "-0.5"), ("0", "3", "2.9"), ("0", "1", "0.999")):
        cases.append(("exp", 0, a, b, c))
    for a, b, c in (("0", "1", "1e-6"), ("0", "1", "1e-9"), ("0", "1", "0.999999"),
                    ("-1", "1", "0"), ("0", "1", "-0.5"), ("0", "1", "1.5"),
                    ("0", "2", "1e-3"), ("0", "1", "0.7"), ("1", "5", "1.5"),
                    ("1", "5", "4.5")):
        cases.append(("exp", 0, a, b, c))
    for kind, n, a, b, c in cases:
        a_, b_, c_ = (mp.mpf(float(mp.mpf(s))) for s in (a, b, c))  # the double the crate receives
        o = exact(kind, n, a_, b_, c_)
        if a_ < c_ < b_:
            f = integrand(kind, n)
            d = min(c_ - a_, b_ - c_)
            sym = mp.quad(lambda t: (f(c_ + t) - f(c_ - t)) / t, [0, d])
            rest = [(a_, c_ - d)] if c_ - d > a_ else []
            rest += [(c_ + d, b_)] if c_ + d < b_ else []
            outer = sum(mp.quad(lambda x: f(x) / (x - c_), [p, q]) for p, q in rest)
            assert abs(sym + outer - o) < mp.mpf("1e-25"), (kind, n, a, b, c)
        lines.append("\t".join(map(str, ("cpv", kind, n, a, b, c, mp.nstr(o, 20), EA, ER, "converged"))))
    for c in ("0", "0.5", "-2", "3.25", "10"):
        c_ = mp.mpf(float(mp.mpf(c)))
        o = -mp.pi * c_ / (1 + c_**2)
        t = mp.quad(lambda t: (1 / (1 + (c_ + t) ** 2) - 1 / (1 + (c_ - t) ** 2)) / t, [0, 1, abs(c_) + 1, 3 * abs(c_) + 3, mp.inf])
        assert abs(t - o) < mp.mpf("1e-25"), c
        lines.append("\t".join(map(str, ("cpv_inf", "lorentz", 0, "0", "0", c, mp.nstr(o, 20), EA, ER, "converged"))))
    for a, b, c in (("0", "1", "0"), ("0", "1", "1"), ("1", "0", "0.5"), ("0", "1", "nan")):
        lines.append("\t".join(map(str, ("cpv", "const", 0, a, b, c, 0, EA, ER, "invalid"))))
    lines.append("\t".join(map(str, ("cpv_inf", "lorentz", 0, "0", "0", "inf", 0, EA, ER, "invalid"))))
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    fixture = root / "tests/fixtures/principal_value.tsv"
    text = generate(args.date)
    fixture.write_text(text)
    rows = len([ln for ln in text.splitlines() if not ln.startswith("#")]) - 1
    entries = {
        "tests/fixtures/principal_value.tsv": (fixture, rows),
        "tools/oracle/gen_principal_value.py": (Path(__file__), 0),
    }
    manifest = root / "tests/fixtures/MANIFEST"
    kept = [ln for ln in manifest.read_text().splitlines()
            if ln.startswith("#") or ln.split()[-1] not in entries]
    for rel, (path, cnt) in entries.items():
        kept.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {cnt}  {rel}")
    manifest.write_text("\n".join(kept) + "\n")
