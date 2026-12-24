"""Generate reference rows for the oscillating-integral rules (ooura_*, filon_*).

Only mpmath is needed (60 digits). The values are closed forms, or an integral of a
polynomial times a sine or cosine by exact repeated integration by parts; none of the
crate code is used. Usage: python3 -I tools/oracle/gen_oscillatory.py (writes tests/fixtures/oscillatory.tsv and
its lines of tests/fixtures/MANIFEST)
"""

import hashlib
import pathlib
import platform

import mpmath as mp

mp.mp.dps = 60

HALF_LINE_WS = ["1e-3", "1e-2", "0.1", "1", "10", "100", "1000", "1e4"]
COS_WS = ["1e-3", "1e-2", "0.1", "1", "5", "10", "30"]
FINITE_WS = ["0", "1e-3", "0.1", "1", "10", "100", "1000"]


def poly_exact(coef, w, a, b, cosine):
    """Integral over [a, b] of p(x) sin(wx) or cos(wx), p given by coefficients c0..cn."""
    derivs, cur = [], list(coef)
    while cur:
        derivs.append(cur)
        cur = [k * cur[k] for k in range(1, len(cur))]

    def anti(x):
        # integral of p(x) e^{iwx} = e^{iwx} sum_j (-1)^j p^(j)(x) / (iw)^(j+1)
        total = mp.mpc(0)
        for j, d in enumerate(derivs):
            total += (-1) ** j * mp.polyval(d[::-1], x) / (1j * w) ** (j + 1)
        return mp.e ** (1j * w * x) * total

    z = anti(b) - anti(a)
    return z.real if cosine else z.imag


def finite_exp(w, a, b, cosine):
    """Integral of exp(x) sin(wx) or cos(wx) over [a, b]."""
    s = 1 + 1j * w
    z = (mp.e ** (s * b) - mp.e ** (s * a)) / s
    return z.real if cosine else z.imag


def finite_rational(w, a, b, cosine):
    """Integral of 1/(1+x^2) sin(wx) or cos(wx) over [a, b], by mpmath.quad on pieces."""
    pieces = max(2, int(abs(w) * (b - a) / 3) + 2)
    pts = [a + (b - a) * mp.mpf(k) / pieces for k in range(pieces + 1)]
    trig = mp.cos if cosine else mp.sin
    return mp.quad(lambda x: trig(w * x) / (1 + x * x), pts)


def main():
    out = [
        f"# generator: tools/oracle/gen_oscillatory.py 1.0; python {platform.python_version()}; "
        f"mpmath {mp.__version__}; 60 digits",
        "# o: closed form (half line) or exact repeated integration by parts (polynomials); "
        "mpmath.quad on pieces for 1/(1+x^2)",
        "family\tkind\tw\ta\tb\to",
    ]
    rows = []
    for ws in HALF_LINE_WS:
        w = mp.mpf(ws)
        rows.append(("inv_x", "sin", ws, "0", "inf", mp.pi / 2))
        rows.append(("inv_sqrt_x", "sin", ws, "0", "inf", mp.sqrt(mp.pi / (2 * w))))
    for ws in COS_WS:
        w = mp.mpf(ws)
        rows.append(("rational", "cos", ws, "0", "inf", mp.pi / 2 * mp.e ** (-w)))
    for ws in FINITE_WS:
        w = mp.mpf(ws)
        for kind in ("sin", "cos"):
            cosine = kind == "cos"
            for name, coef, a, b in (("poly_x", [0, 1], "0", "1"),
                                     ("poly_quartic", [1, -2, 3, 0, 0.5], "-1", "2")):
                if w == 0 and not cosine:
                    continue
                if w == 0:
                    v = mp.quad(lambda x: mp.polyval([mp.mpf(c) for c in coef[::-1]], x),
                                [mp.mpf(a), mp.mpf(b)])
                else:
                    v = poly_exact([mp.mpf(c) for c in coef], w, mp.mpf(a), mp.mpf(b), cosine)
                rows.append((name, kind, ws, a, b, v))
            if w == 0 and not cosine:
                continue
            rows.append(("exp", kind, ws, "0", "2", finite_exp(w, mp.mpf(0), mp.mpf(2), cosine)))
            if float(w) <= 100:
                rows.append(("rational", kind, ws, "0", "4",
                             finite_rational(w, mp.mpf(0), mp.mpf(4), cosine)))
    for fam, kind, ws, a, b, v in rows:
        out.append("\t".join([fam, kind, ws, a, b, mp.nstr(v, 25)]))
    root = pathlib.Path(__file__).resolve().parent.parent.parent
    fixture = root / "tests" / "fixtures" / "oscillatory.tsv"
    fixture.write_text("\n".join(out) + "\n", encoding="utf-8")
    entries = {
        "tests/fixtures/oscillatory.tsv": (fixture, len(rows)),
        "tools/oracle/gen_oscillatory.py": (pathlib.Path(__file__), 0),
    }
    manifest = root / "tests" / "fixtures" / "MANIFEST"
    kept = [ln for ln in manifest.read_text(encoding="utf-8").splitlines()
            if ln.startswith("#") or ln.split()[-1] not in entries]
    for rel, (path, n) in entries.items():
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        kept.append(f"{digest}  {n}  {rel}")
    manifest.write_text("\n".join(kept) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
