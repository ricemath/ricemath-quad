"""Generate reference rows for the cubature functions (src/cubature.rs).

Only mpmath (60 digits) and the standard library are needed. The fully symmetric degree 7
rule on [-1, 1]^n has the points: centre, +-a^(1/2) e_i, +-b^(1/2) e_i, +-b^(1/2) (e_i +- e_j)
and the 2^n vertices +-c^(1/2) (1, ..., 1). Its squared radii a, b, c and its weights follow
from the moment equations of the monomials 1, x^2, x^4, x^2 y^2, x^6, x^4 y^2, x^2 y^2 z^2;
this script solves them (mpmath findroot), turns the roots into exact fractions, and checks
every moment equation in exact rational arithmetic for n = 2 to 8. The embedded degree 5 rule
uses the same points without the vertices (moments 1, x^2, x^4, x^2 y^2). No crate code is used.
Usage: python3 -I tools/oracle/gen_cubature.py (writes tests/fixtures/cubature.tsv and its
lines of tests/fixtures/MANIFEST).
"""

import hashlib
import pathlib
import platform
from fractions import Fraction as Fr
from math import factorial
from typing import Any

import mpmath as mp

DIMS = range(2, 9)
Mpf = Any  # mp.mpf is a factory, not a type, for type checkers


def moment(*exps: int) -> Fr:
    """Mean of prod x_i^e over [-1, 1]^n (exponents of the first coordinates)."""
    out = Fr(1)
    for e in exps:
        out *= Fr(0) if e % 2 else Fr(1, e + 1)
    return out


def residuals(
    n: int, a: Mpf, b: Mpf, c: Mpf
) -> tuple[Mpf, Mpf, Mpf, Mpf, Mpf]:
    """Return (b-dependent pieces) weights w2, w3, w4, v5 and the x^6 residual."""
    one = 1 / (27 * c**3)  # v5 = 2^n w5 from x^2 y^2 z^2
    w4 = (mp.mpf(1) / 9 - 1 / (27 * c)) / (4 * b**2)
    r2 = mp.mpf(1) / 3 - 4 * (n - 1) * b * w4 - c * one
    r4 = mp.mpf(1) / 5 - 4 * (n - 1) * b**2 * w4 - c**2 * one
    r6 = mp.mpf(1) / 7 - 4 * (n - 1) * b**3 * w4 - c**3 * one
    det = a * b * (b - a)
    u2 = (r2 * b**2 - b * r4) / det
    u3 = (a * r4 - a**2 * r2) / det
    return u2, u3, w4, one, u2 * a**3 + u3 * b**3 - r6


def solve_radii() -> tuple[Fr, Fr, Fr]:
    """Solve the moment equations for the squared radii a, b, c.

    The equations leave one parameter free: c, the squared vertex radius (the equations of
    x^4 y^2 and x^2 y^2 give b and the weight of the (e_i +- e_j) points from c, and the x^6
    equation then gives a; the n-dependent parts cancel). This row fixes c = 9/19, a design
    choice that is not derived: it gives b = 9/10 and positive weights for n = 2 to 8. The
    script solves for a (mpmath findroot) and checks the rational form exactly.
    """
    c = mp.mpf(9) / 19
    b = (mp.mpf(4) / 135) / (mp.mpf(1) / 9 - 1 / (27 * c))
    a = mp.findroot(lambda t: residuals(3, t, b, c)[4], mp.mpf("0.13"))
    return tuple(Fr(mp.nstr(v, 40)).limit_denominator(10**6) for v in (a, b, c))  # type: ignore[return-value]


def exact_weights(n: int, a: Fr, b: Fr, c: Fr) -> tuple[list[Fr], list[Fr]]:
    """Exact weights (degree 7: w1..w5, degree 5: v1..v4) from the radii, in Fractions."""
    v5 = 1 / (27 * c**3)
    w4 = (Fr(1, 9) - 1 / (27 * c)) / (4 * b**2)
    r2 = Fr(1, 3) - 4 * (n - 1) * b * w4 - c * v5
    r4 = Fr(1, 5) - 4 * (n - 1) * b**2 * w4 - c**2 * v5
    det = a * b * (b - a)
    u2 = (r2 * b**2 - b * r4) / det
    u3 = (a * r4 - a**2 * r2) / det
    w2, w3, w5 = u2 / 2, u3 / 2, v5 / 2**n
    w1 = 1 - 2 * n * (w2 + w3) - 2 * n * (n - 1) * w4 - 2**n * w5
    p4 = 1 / (36 * b**2)
    s2 = Fr(1, 3) - 4 * (n - 1) * b * p4
    s4 = Fr(1, 5) - 4 * (n - 1) * b**2 * p4
    q2 = (s2 * b**2 - b * s4) / det
    q3 = (a * s4 - a**2 * s2) / det
    v2, v3 = q2 / 2, q3 / 2
    v1 = 1 - 2 * n * (v2 + v3) - 2 * n * (n - 1) * p4
    return [w1, w2, w3, w4, w5], [v1, v2, v3, p4]


def check_rule(n: int, radii: tuple[Fr, Fr, Fr], w: list[Fr], v: list[Fr]) -> None:
    """Check the moment equations of both rules exactly (n >= 3 for x^2 y^2 z^2)."""
    a, b, c = radii
    pts = [(Fr(0), 1, 0)]  # placeholder, replaced below
    del pts

    def sums(weights: list[Fr], exps: tuple, *, with_vertices: bool) -> Fr:
        # exps: tuple of even exponents on the first coordinates
        total = Fr(0)
        radii = [(a, 2 * 1), (b, 2 * 1)]  # axis points: count 2 per axis
        for (r2, _), wt in zip(radii, weights[1:3], strict=True):
            total += wt * _axis_sum(n, r2, exps)
        total += weights[0] * (1 if not any(exps) else 0)
        total += weights[3] * _pair_sum(n, b, exps)
        if with_vertices:
            total += weights[4] * 2**n * c ** (sum(exps) // 2)
        return total

    for exps in ((), (2,), (4,), (2, 2), (6,), (4, 2), (2, 2, 2)):
        if len(exps) > n:
            continue
        want = moment(*exps)
        if exps and sum(exps) <= 6 and not (len(exps) == 3 and False):
            assert sums(w, exps, with_vertices=True) == want, (n, exps, "deg7")
        if sum(exps) <= 4:
            assert sums([*v, Fr(0)], exps, with_vertices=False) == want, (n, exps, "deg5")


def _axis_sum(n: int, r2: Fr, exps: tuple) -> Fr:
    if not exps:
        return Fr(2 * n)
    if len(exps) == 1:
        return 2 * r2 ** (exps[0] // 2)
    return Fr(0)


def _pair_sum(n: int, r2: Fr, exps: tuple) -> Fr:
    if not exps:
        return Fr(2 * n * (n - 1))
    if len(exps) == 1:
        return Fr(4 * (n - 1)) * r2 ** (exps[0] // 2)
    if len(exps) == 2:
        return Fr(4) * r2 ** (sum(exps) // 2)
    return Fr(0)


def dec(x: Fr | Mpf) -> str:
    """Format an exact fraction or an mpmath number with 30 digits."""
    return str(mp.nstr(mp.mpf(x.numerator) / x.denominator if isinstance(x, Fr) else x, 30))


def rule_rows() -> list[tuple]:
    """Return the rows of the rule radii and the weights for each dimension."""
    a, b, c = solve_radii()
    rows = [("radius_a", 0, mp.mpf(a.numerator) / a.denominator, str(a)),
            ("radius_b", 0, mp.mpf(b.numerator) / b.denominator, str(b)),
            ("radius_c", 0, mp.mpf(c.numerator) / c.denominator, str(c))]
    for n in DIMS:
        w, v = exact_weights(n, a, b, c)
        check_rule(n, (a, b, c), w, v)
        for i, x in enumerate(w, 1):
            rows.append((f"w7_{i}", n, x, ""))
        for i, x in enumerate(v, 1):
            rows.append((f"w5_{i}", n, x, ""))
    return rows


def box_rows() -> list[tuple]:
    """Return the rows of the box integrals (closed forms)."""
    rows = []
    for n in (2, 3, 5):
        rows.extend((("exp_sum", n, (mp.e - 1) ** n, ""),
                     ("peak", n, (mp.sqrt(mp.pi) / 5 * mp.erf(mp.mpf("2.5"))) ** n, "")))
        rows.append(("corner", n, mp.mpf(2) ** n, ""))
    monos = ((7, 0), (3, 4), (2, 5), (1, 1), (6, 0), (4, 2), (0, 0, 7), (2, 2, 2), (3, 2, 2),
             (5, 1, 1))
    for exps in monos:
        want = mp.mpf(1)
        for e in exps:
            want /= e + 1
        rows.append(("mono_" + "_".join(map(str, exps)), len(exps), want, ""))
    return rows


def nested_rows() -> list[tuple]:
    """Return the rows of the nested integrals (mpmath quad)."""
    r2 = mp.quad(lambda x: mp.quad(lambda y: mp.exp(-x * y), [x * x, x]), [0, 1])
    r3 = mp.quad(lambda x: mp.quad(lambda y: mp.quad(lambda z: x + y * z, [0, y]), [0, x]), [0, 1])
    return [("nested2", 2, r2, ""), ("nested3", 3, r3, "")]


def simplex_rows() -> list[tuple]:
    """Return the rows of the triangle and tetrahedron integrals."""
    rows = []
    # triangle (0,0), (2,0), (1,3): p = v0 + u (v1 - v0) + v (v2 - v0), |det| = 6
    def tri(u: Mpf, v: Mpf) -> Mpf:
        x, y = 2 * u + v, 3 * v
        return mp.exp(mp.mpf("0.3") * x - mp.mpf("0.2") * y) * 6

    rows.extend((
        ("tri_exp", 2, mp.quad(lambda u: mp.quad(lambda v: tri(u, v), [0, 1 - u]), [0, 1]), ""),
        ("tet_exp", 3, mp.quad(lambda u: mp.quad(lambda v: mp.quad(
            lambda w: mp.exp(u + v + w), [0, 1 - u - v]), [0, 1 - u]), [0, 1]), ""),
    ))
    rows.extend(
        (f"trimono_{i}_{j}", 2, mp.mpf(factorial(i) * factorial(j)) / factorial(i + j + 2), "")
        for i in range(5)
        for j in range(5 - i)
    )
    rows.extend(
        (
            f"tetmono_{i}_{j}_{k}",
            3,
            mp.mpf(factorial(i) * factorial(j) * factorial(k)) / factorial(i + j + k + 3),
            "",
        )
        for i in range(4)
        for j in range(4 - i)
        for k in range(4 - i - j)
    )
    return rows


def main() -> None:
    """Write the fixture file and update the MANIFEST lines."""
    with mp.workdps(60):
        rows = rule_rows() + box_rows()
        with mp.workdps(22):  # nested mpmath.quad at 22 digits: enough for 1e-15 tests
            rows += nested_rows() + simplex_rows()
        out = [
            (f"# generator: tools/oracle/gen_cubature.py 1.0; python {platform.python_version()}; "
             f"mpmath {mp.__version__}; 60 digits"),
            ("# o: exact rational solution of the moment equations (rule rows), closed forms "
             "(box), mpmath.quad nested (nested, simplex)"),
            "key\tn\to\tnote",
        ]
        for key, n, v, note in rows:
            out.append("\t".join([key, str(n), dec(v), note]))
    root = pathlib.Path(__file__).resolve().parent.parent.parent
    fixture = root / "tests" / "fixtures" / "cubature.tsv"
    fixture.write_text("\n".join(out) + "\n", encoding="utf-8")
    entries = {
        "tests/fixtures/cubature.tsv": (fixture, len(rows)),
        "tools/oracle/gen_cubature.py": (pathlib.Path(__file__), 0),
    }
    manifest = root / "tests" / "fixtures" / "MANIFEST"
    kept = [ln for ln in manifest.read_text(encoding="utf-8").splitlines()
            if ln.startswith("#") or ln.split()[-1] not in entries]
    for rel, (path, cnt) in entries.items():
        kept.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {cnt}  {rel}")
    manifest.write_text("\n".join(kept) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
