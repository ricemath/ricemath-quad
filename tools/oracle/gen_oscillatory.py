"""Generate reference rows for the oscillating-integral rules (ooura_*, filon_*).

Only mpmath is needed (60 digits). The values are closed forms, or an integral of a
polynomial times a sine or cosine by exact repeated integration by parts; none of the
crate code is used. Usage: python3 -I tools/oracle/gen_oscillatory.py (writes
tests/fixtures/oscillatory.tsv and its lines of tests/fixtures/MANIFEST).
"""

import hashlib
import pathlib
import platform
from typing import Any

import mpmath as mp

HALF_LINE_WS = ["1e-3", "1e-2", "0.1", "1", "10", "100", "1000", "1e4"]
COS_WS = ["1e-3", "1e-2", "0.1", "1", "5", "10", "30"]
FINITE_WS = ["0", "1e-3", "0.1", "1", "10", "100", "1000"]
POLYS = (("poly_x", [0, 1], "0", "1"), ("poly_quartic", [1, -2, 3, 0, 0.5], "-1", "2"))
Num = Any
Row = tuple[str, str, str, str, str, Num]


def poly_exact(coef: list, w: Num, a: Num, b: Num, *, cosine: bool) -> Num:
    """Integral over [a, b] of p(x) sin(wx) or cos(wx), p given by coefficients c0..cn."""
    if w == 0:
        values = [mp.quad(lambda x: mp.polyval(coef[::-1], x), [a, b])]
        return values[0] if cosine else mp.mpf(0)
    derivs, cur = [], coef.copy()
    while cur:
        derivs.append(cur)
        cur = [k * cur[k] for k in range(1, len(cur))]

    def anti(x: Num) -> Num:
        """Return the antiderivative of p(x) e^{iwx}: e^{iwx} sum (-1)^j p^(j)(x) / (iw)^(j+1)."""
        total = mp.mpc(0)
        for j, d in enumerate(derivs):
            total += (-1) ** j * mp.polyval(d[::-1], x) / (1j * w) ** (j + 1)
        return mp.e ** (1j * w * x) * total

    z = anti(b) - anti(a)
    return z.real if cosine else z.imag


def finite_exp(w: Num, a: Num, b: Num, *, cosine: bool) -> Num:
    """Integral of exp(x) sin(wx) or cos(wx) over [a, b]."""
    s = 1 + 1j * w
    z = (mp.e ** (s * b) - mp.e ** (s * a)) / s
    return z.real if cosine else z.imag


def finite_rational(w: Num, a: Num, b: Num, *, cosine: bool) -> Num:
    """Integral of 1/(1+x^2) sin(wx) or cos(wx) over [a, b], by mpmath.quad on pieces."""
    pieces = max(2, int(abs(w) * (b - a) / 3) + 2)
    pts = [a + (b - a) * mp.mpf(k) / pieces for k in range(pieces + 1)]
    trig = mp.cos if cosine else mp.sin
    return mp.quad(lambda x: trig(w * x) / (1 + x * x), pts)


def half_line_rows() -> list[Row]:
    """Return the closed forms of the integrals from 0 to infinity."""
    rows: list[Row] = []
    for ws in HALF_LINE_WS:
        w = mp.mpf(ws)
        rows.extend(
            (
                ("inv_x", "sin", ws, "0", "inf", mp.pi / 2),
                ("inv_sqrt_x", "sin", ws, "0", "inf", mp.sqrt(mp.pi / (2 * w))),
            )
        )
    rows += [
        ("rational", "cos", ws, "0", "inf", mp.pi / 2 * mp.e ** (-mp.mpf(ws))) for ws in COS_WS
    ]
    return rows


def finite_rows() -> list[Row]:
    """Return the integrals over finite ranges."""
    rows: list[Row] = []
    for ws in FINITE_WS:
        w = mp.mpf(ws)
        for kind in ("sin", "cos"):
            cosine = kind == "cos"
            if w == 0 and not cosine:
                continue
            for name, coef, a, b in POLYS:
                v = poly_exact([mp.mpf(c) for c in coef], w, mp.mpf(a), mp.mpf(b), cosine=cosine)
                rows.append((name, kind, ws, a, b, v))
            v = finite_exp(w, mp.mpf(0), mp.mpf(2), cosine=cosine)
            rows.append(("exp", kind, ws, "0", "2", v))
            if float(w) <= 100:
                v = finite_rational(w, mp.mpf(0), mp.mpf(4), cosine=cosine)
                rows.append(("rational", kind, ws, "0", "4", v))
    return rows


def main() -> None:
    """Write the fixture file and its MANIFEST lines."""
    out = [
        (
            f"# generator: tools/oracle/gen_oscillatory.py 1.0; "
            f"python {platform.python_version()}; "
            f"mpmath {mp.__version__}; 60 digits"
        ),
        (
            "# o: closed form (half line) or exact repeated integration by parts (polynomials); "
            "mpmath.quad on pieces for 1/(1+x^2)"
        ),
        "family\tkind\tw\ta\tb\to",
    ]
    with mp.workdps(60):
        rows = half_line_rows() + finite_rows()
    for fam, kind, ws, a, b, v in rows:
        out.append("\t".join([fam, kind, ws, a, b, str(mp.nstr(v, 25))]))
    root = pathlib.Path(__file__).resolve().parent.parent.parent
    fixture = root / "tests" / "fixtures" / "oscillatory.tsv"
    fixture.write_text("\n".join(out) + "\n", encoding="utf-8")
    entries = {
        "tests/fixtures/oscillatory.tsv": (fixture, len(rows)),
        "tools/oracle/gen_oscillatory.py": (pathlib.Path(__file__), 0),
    }
    manifest = root / "tests" / "fixtures" / "MANIFEST"
    kept = [
        ln
        for ln in manifest.read_text(encoding="utf-8").splitlines()
        if ln.startswith("#") or ln.split()[-1] not in entries
    ]
    for rel, (path, n) in entries.items():
        kept.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {n}  {rel}")
    manifest.write_text("\n".join(kept) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
