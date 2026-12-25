"""Generate principal-value reference rows with mpmath at 60 digits (no code of the crate)."""

import argparse
import hashlib
import platform
from collections.abc import Callable
from pathlib import Path
from typing import Any, TypeAlias

import mpmath as mp

EA, ER = "1e-11", "1e-11"
Mpf: TypeAlias = Any
mpf = mp.mpf


def exact(kind: str, n: int, a: Mpf, b: Mpf, c: Mpf) -> Mpf:
    """Return the closed form of the principal value of f(x)/(x - c) on [a, b]."""
    if kind == "const":
        return mp.log(abs((b - c) / (c - a)))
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


def integrand(kind: str, n: int) -> Callable[[Mpf], Mpf]:
    """Return f of the family without the factor 1/(x - c)."""
    return {"const": lambda _x: mpf(1), "pow": lambda x: x**n, "exp": mp.exp}[kind]


def cases() -> list[tuple[str, int, str, str, str]]:
    """Return the (kind, n, a, b, c) of the finite-range rows."""
    rows = [("const", 0, "0", "1", c) for c in ("0.5", "0.1", "0.9", "0.37", "0.01")]
    rows += [("pow", n, "0", "1", c) for n in (1, 2, 3, 5, 8) for c in ("0.5", "0.2")]
    rows += [
        ("exp", 0, a, b, c)
        for a, b, c in (
            ("0", "1", "0.5"), ("-1", "2", "0.3"), ("0", "1", "0.05"),
            ("-2", "1", "-0.5"), ("0", "3", "2.9"), ("0", "1", "0.999"),
            ("0", "1", "1e-6"), ("0", "1", "1e-9"), ("0", "1", "0.999999"),
            ("-1", "1", "0"), ("0", "1", "-0.5"), ("0", "1", "1.5"),
            ("0", "2", "1e-3"), ("0", "1", "0.7"), ("1", "5", "1.5"), ("1", "5", "4.5"),
        )
    ]
    return rows


def double(text: str) -> Mpf:
    """Return the double that the crate receives for the decimal text."""
    return mpf(float(mpf(text)))


def lorentz_pv(c: Mpf) -> Mpf:
    """Return mpmath.quad of the whole-line difference quotient of 1/(1+x^2)."""
    pts = [0, 1, abs(c) + 1, 3 * abs(c) + 3, mp.inf]
    return mp.quad(lambda t: (1 / (1 + (c + t) ** 2) - 1 / (1 + (c - t) ** 2)) / t, pts)


def check_split(case: tuple[str, int, Mpf, Mpf, Mpf], o: Mpf) -> None:
    """Assert that the symmetric part plus the outer part equal the closed form."""
    kind, n, a, b, c = case
    f = integrand(kind, n)
    d = min(c - a, b - c)
    sym = mp.quad(lambda t: (f(c + t) - f(c - t)) / t, [0, d])
    pieces = [(a, c - d)] if c - d > a else []
    pieces += [(c + d, b)] if c + d < b else []
    outer = mpf(0)
    for p, q in pieces:
        outer += mp.quad(lambda x: f(x) / (x - c), [p, q])
    assert abs(sym + outer - o) < mpf("1e-25"), (kind, n, a, b, c)


def row(*fields: object) -> str:
    """Return the tab-separated line of the fields."""
    return "\t".join(map(str, fields))


@mp.workdps(60)
def generate(date: str) -> str:
    """Return the text of the fixture file."""
    lines = [
        (
            "# generator: tools/oracle/gen_principal_value.py 1.0;"
            f" python {platform.python_version()}; mpmath {mp.__version__};"
            f" date {date}; 60 digits"
        ),
        (
            "# o: closed form (log, polynomial division, Ei), checked against mpmath.quad of the"
            " symmetric difference quotient plus the outer part"
        ),
        "# whole line: PV of 1/(1+x^2) is -pi c/(1+c^2), checked by mpmath.quad",
        row("routine", "kind", "n", "a", "b", "c", "o", "epsabs", "epsrel", "expect"),
    ]
    for kind, n, a, b, c in cases():
        a_, b_, c_ = double(a), double(b), double(c)
        o = exact(kind, n, a_, b_, c_)
        if a_ < c_ < b_:
            check_split((kind, n, a_, b_, c_), o)
        lines.append(row("cpv", kind, n, a, b, c, mp.nstr(o, 20), EA, ER, "converged"))
    for c in ("0", "0.5", "-2", "3.25", "10"):
        c_ = double(c)
        o = -mp.pi * c_ / (1 + c_**2)
        assert abs(lorentz_pv(c_) - o) < mpf("1e-25"), c
        lines.append(row("cpv_inf", "lorentz", 0, "0", "0", c, mp.nstr(o, 20), EA, ER, "converged"))
    lines += [
        row("cpv", "const", 0, a, b, c, 0, EA, ER, "invalid")
        for a, b, c in (("0", "1", "0"), ("0", "1", "1"), ("1", "0", "0.5"), ("0", "1", "nan"))
    ]
    lines.append(row("cpv_inf", "lorentz", 0, "0", "0", "inf", 0, EA, ER, "invalid"))
    return "\n".join(lines) + "\n"


def main() -> None:
    """Write the fixture file and update the MANIFEST lines."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    fixture = root / "tests/fixtures/principal_value.tsv"
    text: str = str(generate(args.date))
    fixture.write_text(text)
    rows = len([ln for ln in text.splitlines() if not ln.startswith("#")]) - 1
    entries = {
        "tests/fixtures/principal_value.tsv": (fixture, rows),
        "tools/oracle/gen_principal_value.py": (Path(__file__), 0),
    }
    manifest = root / "tests/fixtures/MANIFEST"
    kept = [
        ln
        for ln in manifest.read_text().splitlines()
        if ln.startswith("#") or ln.split()[-1] not in entries
    ]
    kept += [
        f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {cnt}  {rel}"
        for rel, (path, cnt) in entries.items()
    ]
    manifest.write_text("\n".join(kept) + "\n")


if __name__ == "__main__":
    main()
