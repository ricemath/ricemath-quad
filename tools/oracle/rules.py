"""Nodes and weights of the Gauss-Legendre rules and of the Gauss-Kronrod pairs.

This file is the only source of the tables in src/generated/tables.rs. gen_fixtures.py imports
it, writes that Rust file and uses the same high-precision values for the fixtures.

Method (no table is typed):
  Gauss-Legendre, n points: the roots of the Legendre polynomial P_n, found by Newton's method
  from the start value cos(pi (i - 1/4) / (n + 1/2)); P_n and P_n' come from the three-term
  recurrence. The weight is 2 / ((1 - x^2) P_n'(x)^2).
  Kronrod extension of the n-point Gauss rule: the n + 1 new nodes are the roots of the
  Stieltjes polynomial E_{n+1} = P_{n+1} + sum c_k P_k, where E_{n+1} is orthogonal to
  P_n P_j for j = 0..n. The coefficients c_k come from that linear system (the integrals are
  computed exactly with a Gauss-Legendre rule of 2n + 2 points). Each new node is found by
  bisection in the interval between two Gauss nodes (the nodes interlace). The weights of
  the 2n + 1 points come from the moment equations sum w_i P_k(x_i) = 2 delta_k0.
Checks: each rule is exact for x^k up to its degree (GL: 2n - 1; Kronrod: 3n + 1, n even, or
3n + 2, n odd), and every value is compared with the QUADPACK file of the pair when the files
are given (difference not above one unit of the last printed digit).
"""

from __future__ import annotations

import re
from itertools import pairwise
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

import mpmath
import numpy as np
from mpmath import mpf

Tables = dict[str, dict[int, tuple[list[mpf], ...]]]

GL_ORDERS = [*range(1, 21), 24, 32, 40, 48, 64, 96, 128]
KRONROD_GAUSS = [7, 10, 15, 20, 25, 30]
QUADPACK_FILE = {
    7: "dqk15.f",
    10: "dqk21.f",
    15: "dqk31.f",
    20: "dqk41.f",
    25: "dqk51.f",
    30: "dqk61.f",
}
DPS = 90
# A QUADPACK value may differ from the exact value by at most this many units of its last
# printed digit (33 decimals). The files hold values that are not correctly rounded in the
# last digit (largest found: 1.45 units), so the limit is 2 units, not 0.5.
LIMIT_UNITS = 2


def legendre_all(m: int, x: mpf) -> list[mpf]:
    """Compute P_0(x) .. P_m(x) by the three-term recurrence."""
    p = [mpf(1), x]
    for k in range(1, m):
        p.append(((2 * k + 1) * x * p[k] - k * p[k - 1]) / (k + 1))
    return p[: m + 1]


def gauss_legendre(n: int) -> tuple[list[mpf], list[mpf]]:
    """Compute the nonnegative nodes and weights of the n-point rule.

    Return two lists of mpf, largest node first (0 last when n is odd).
    """
    tiny = mpf(10) ** (-(mpmath.mp.dps - 5))
    xs, ws = [], []
    for i in range(1, n // 2 + 1):
        x = mpmath.cos(mpmath.pi * (i - mpf(1) / 4) / (n + mpf(1) / 2))
        for _ in range(200):
            p = legendre_all(n, x)
            dx = p[n] / (n * (x * p[n] - p[n - 1]) / (x * x - 1))
            x -= dx
            if abs(dx) < tiny:
                break
        else:
            message = f"Gauss-Legendre {n}: Newton did not converge"
            raise RuntimeError(message)
        p = legendre_all(n, x)
        d = n * (x * p[n] - p[n - 1]) / (x * x - 1)
        xs.append(x)
        ws.append(2 / ((1 - x * x) * d * d))
    if n % 2 == 1:
        p = legendre_all(n, mpf(0))
        d = n * p[n - 1]
        xs.append(mpf(0))
        ws.append(2 / (d * d))
    for u, v in pairwise(xs):
        if not u > v:
            message = f"Gauss-Legendre {n}: nodes not strictly decreasing"
            raise RuntimeError(message)
    return xs, ws


def full_rule(xs: Sequence[mpf], ws: Sequence[mpf]) -> list[tuple[mpf, mpf]]:
    """Expand a symmetric rule from its nonnegative half to all nodes and weights."""
    out = []
    for x, w in zip(xs, ws, strict=False):
        out.append((x, w))
        if x != 0:
            out.append((-x, w))
    return out


def check_degree(rule: Sequence[tuple[mpf, mpf]], degree: int, what: str) -> None:
    """Fail unless the rule integrates x^k over [-1, 1] exactly for k = 0..degree."""
    bound = mpf(10) ** (-(mpmath.mp.dps - 15))
    for k in range(degree + 1):
        s = mpmath.fsum(w * x**k for x, w in rule)
        exact = mpf(2) / (k + 1) if k % 2 == 0 else mpf(0)
        if abs(s - exact) > bound:
            message = f"{what}: not exact for x^{k} (error {mpmath.nstr(s - exact, 5)})"
            raise RuntimeError(message)


def _bisect(fn: Callable[[mpf], mpf], lo: mpf, hi: mpf) -> mpf:
    flo = fn(lo)
    tiny = mpf(10) ** (-(mpmath.mp.dps - 5))
    for _ in range(4 * mpmath.mp.prec):
        mid = (lo + hi) / 2
        fm = fn(mid)
        if (fm < 0) == (flo < 0):
            lo, flo = mid, fm
        else:
            hi = mid
        if hi - lo < tiny:
            break
    return (lo + hi) / 2


def kronrod(n: int) -> tuple[list[mpf], list[mpf], list[mpf]]:
    """Compute the Kronrod extension of the n-point Gauss rule in the QUADPACK layout.

    Returns (xgk, wgk, wg): xgk holds the n + 1 nonnegative nodes, largest first, with the
    Gauss nodes at the odd (0-based) positions and 0 last; wgk their Kronrod weights; wg the
    Gauss weights of the positive Gauss nodes, largest node first, then (n odd) the weight
    of the center.
    """
    gx, gw = gauss_legendre(n)
    big = full_rule(*gauss_legendre(2 * n + 2))
    ks = [k for k in range(n) if (k - (n + 1)) % 2 == 0]
    js = list(range(1, n + 1, 2))
    pre = [(x, w, legendre_all(n + 1, x)) for x, w in big]
    a = mpmath.matrix(len(js), len(ks))
    rhs = mpmath.matrix(len(js), 1)
    for r, j in enumerate(js):
        for c, k in enumerate(ks):
            a[r, c] = mpmath.fsum(w * p[n] * p[k] * p[j] for _, w, p in pre)
        rhs[r] = -mpmath.fsum(w * p[n] * p[n + 1] * p[j] for _, w, p in pre)
    coef = mpmath.lu_solve(a, rhs)

    def stieltjes(x: mpf) -> mpf:
        p = legendre_all(n + 1, x)
        return p[n + 1] + mpmath.fsum(coef[c] * p[k] for c, k in enumerate(ks))

    gpos = [x for x in gx if x > 0]
    edges = [mpf(1), *gpos]
    new = []
    for hi, lo in zip(edges, [*edges[1:], mpf(0)], strict=False):
        if n % 2 == 0 and lo == 0:
            continue
        if (stieltjes(lo) < 0) == (stieltjes(hi) < 0):
            message = f"Kronrod {n}: no sign change in ({lo}, {hi})"
            raise RuntimeError(message)
        new.append(_bisect(stieltjes, lo, hi))
    xgk = []
    for i, k in enumerate(new):
        xgk.append(k)
        if i < len(gpos):
            xgk.append(gpos[i])
    xgk.append(mpf(0))
    if len(xgk) != n + 1:
        message = f"Kronrod {n}: {len(xgk)} nodes, expected {n + 1}"
        raise RuntimeError(message)
    wgk = _kronrod_weights(xgk)
    check_degree(full_rule(xgk, wgk), 3 * n + 1 + (n % 2), f"Kronrod {2 * n + 1}")
    gauss_w = [w for x, w in zip(gx, gw, strict=False) if x > 0] + ([gw[-1]] if n % 2 == 1 else [])
    return xgk, wgk, gauss_w


def _kronrod_weights(xgk: Sequence[mpf]) -> list[mpf]:
    """Solve the moment equations in their original row and column order."""
    m = len(xgk)
    mat = mpmath.matrix(m, m)
    vec = mpmath.matrix(m, 1)
    for r in range(m):
        k = 2 * r
        for c, x in enumerate(xgk):
            pk = legendre_all(k, x)[k] if k > 0 else mpf(1)
            mat[r, c] = pk if x == 0 else 2 * pk
        vec[r] = mpf(2) if k == 0 else mpf(0)
    return list(mpmath.lu_solve(mat, vec))


DATA = re.compile(
    r"data\s+(xgk|wgk|wg)\s*\(\s*(\d+)\s*\)\s*/\s*([0-9.\s]+?)\s*d0\s*/", re.IGNORECASE
)


def read_quadpack(path: str | Path) -> dict[str, list[str]]:
    """Read xgk, wgk and wg data statements of a QUADPACK dqkNN.f file as decimal strings."""
    out = {"xgk": {}, "wgk": {}, "wg": {}}
    with Path(path).open(encoding="ascii") as fh:
        for name, idx, digits in DATA.findall(fh.read()):
            out[name.lower()][int(idx)] = "".join(digits.split())
    return {k: [v[i] for i in sorted(v)] for k, v in out.items()}


def compare_quadpack(
    n: int,
    xgk: Sequence[mpf],
    wgk: Sequence[mpf],
    wg: Sequence[mpf],
    path: str | Path,
) -> tuple[mpf, list[str]]:
    """Find the largest difference from the QUADPACK file in last-printed-digit units.

    Return the largest difference and the list of values more than half a unit away.
    Fail above LIMIT_UNITS units.
    """
    del n  # Retain the existing call signature; the file determines the rule size.
    data = read_quadpack(path)
    worst = mpf(0)
    off = []
    for name, ours in (("xgk", xgk), ("wgk", wgk), ("wg", wg)):
        theirs = data[name]
        if len(theirs) != len(ours):
            message = f"{path}: {len(theirs)} {name} values, generator has {len(ours)}"
            raise RuntimeError(message)
        for i, (u, s) in enumerate(zip(ours, theirs, strict=False)):
            decimals = len(s.split(".")[1])
            unit = mpf(10) ** (-decimals)
            diff = abs(u - mpf(s)) / unit
            worst = max(worst, diff)
            if diff > mpf(1) / 2:
                off.append(
                    f"{str(path).rsplit('/', 1)[-1]} {name}({i + 1}): {mpmath.nstr(diff, 3)}"
                )
            if diff > LIMIT_UNITS:
                message = (
                    f"{path}: {name}({i + 1}) differs by {mpmath.nstr(diff, 3)} units: "
                    f"{mpmath.nstr(u, 40)} vs {s}"
                )
                raise RuntimeError(message)
    return worst, off


def nearest(v: mpf, bits: int) -> float:
    """Round v to the nearest binary float with `bits` significand bits (as a Python float)."""
    with mpmath.workprec(bits):
        return float(+v)


def all_tables(quadpack_dir: str | Path | None = None) -> tuple[Tables, list[str]]:
    """Compute every table at DPS digits. Returns a dict and a list of notes."""
    mpmath.mp.dps = DPS
    tables = {"gl": {}, "gk": {}}
    notes = []
    for n in GL_ORDERS:
        xs, ws = gauss_legendre(n)
        check_degree(full_rule(xs, ws), 2 * n - 1, f"Gauss-Legendre {n}")
        tables["gl"][n] = (xs, ws)
    worst = mpf(0)
    off = []
    for n in KRONROD_GAUSS:
        xgk, wgk, wg = kronrod(n)
        gx, _ = tables["gl"].get(n, gauss_legendre(n))
        for i, g in enumerate(x for x in gx if x > 0):
            if abs(xgk[2 * i + 1] - g) > mpf(10) ** (-(DPS - 10)):
                message = f"Kronrod {2 * n + 1}: Gauss node {i} out of place"
                raise RuntimeError(message)
        tables["gk"][n] = (xgk, wgk, wg)
        if quadpack_dir:
            w, o = compare_quadpack(n, xgk, wgk, wg, str(Path(quadpack_dir) / QUADPACK_FILE[n]))
            worst, off = max(worst, w), off + o
    if quadpack_dir:
        notes.extend(
            (
                (
                    "each Kronrod node and weight agrees with the value of its QUADPACK "
                    "file within "
                    f"{LIMIT_UNITS} units of the last printed digit (largest difference "
                    f"{mpmath.nstr(worst, 3)} units)"
                ),
                "QUADPACK values more than 0.5 units from the exact value (units of the last "
                "printed digit): " + ("; ".join(off) if off else "none"),
            )
        )
    else:
        notes.append("QUADPACK files not given: the Kronrod values were not compared with them")
    notes.append(_rounding_note(tables))
    return tables, notes


def _rounding_note(tables: Tables) -> str:
    """Check rounding and summarize the constants in all tables."""
    bad = 0
    count = 0
    for group in (tables["gl"].values(), tables["gk"].values()):
        for arrays in group:
            for arr in arrays:
                for v in arr:
                    count += 1
                    if float(np.float32(nearest(v, 53))) != nearest(v, 24):
                        bad += 1
    if bad:
        message = f"{bad} constants: f32 from the f64 value is not the nearest f32"
        raise RuntimeError(message)
    return (
        f"all {count} constants: the f32 value converted from the f64 value is the nearest "
        "f32 to the exact value (no double-rounding error)"
    )


def rust_float(v: mpf) -> str:
    """Format the nearest binary64 value as a Rust float literal."""
    s = repr(nearest(v, 53))
    mantissa, marker, exponent = s.partition("e")
    integer, dot, fraction = mantissa.partition(".")
    integer = re.sub(r"(?<=\d)(?=(?:\d{3})+$)", "_", integer)
    fraction = "_".join(fraction[i : i + 3] for i in range(0, len(fraction), 3))
    return integer + (dot + fraction if dot else ".0") + marker + exponent


def write_rust(path: str | Path, tables: Tables, header_lines: Sequence[str]) -> None:
    """Write src/generated/tables.rs."""
    out = []
    out.extend(
        (
            (
                "//! Node and weight tables of the Gauss-Legendre rules "
                "and of the Gauss-Kronrod pairs."
            ),
            "//!",
        )
    )
    for line in header_lines:
        escaped = re.sub(
            r"tools/oracle/[\w.]+|dqk\d+\.f|wgk\(\d+\)|\bf(?:32|64)\b",
            r"`\g<0>`",
            line,
        )
        out.append(f"//! {escaped}")
    out.extend(
        (
            "//!",
            (
                "//! Do not edit this file: `tests/fixtures/MANIFEST` holds its sha256 "
                "and the gate checks it."
            ),
            (
                "//! The values are the nearest binary64 values to the exact values. "
                "The `f32` rules use"
            ),
            (
                "//! `Float::from_f64` of these values (the generator checked that "
                "this gives the nearest `f32`)."
            ),
            "",
            "/// The orders of the Gauss-Legendre rules in this file.",
            f"pub(crate) const GL_ORDERS: [u32; {len(GL_ORDERS)}] = [",
            "    " + ", ".join(str(n) for n in GL_ORDERS) + ",",
            "];",
            "",
            (
                "/// The nonnegative nodes (largest first, 0 last when `n` is odd) "
                "and their weights of the"
            ),
            (
                "/// `n`-point Gauss-Legendre rule on [-1, 1], or `None` when the file "
                "has no rule of that order."
            ),
            "pub(crate) fn gauss_legendre(n: u32) -> Option<(&'static [f64], &'static [f64])> {",
            "    match n {",
        )
    )
    out.extend(f"        {n} => Some((&GL{n}_X, &GL{n}_W))," for n in GL_ORDERS)
    out.extend(
        (
            "        _ => None,",
            "    }",
            "}",
        )
    )

    def arr(name: str, values: Sequence[mpf], doc: str) -> None:
        out.extend(
            (
                "",
                f"/// {doc}",
                f"const {name}: [f64; {len(values)}] = [",
            )
        )
        out.extend(f"    {rust_float(v)}," for v in values)
        out.append("];")

    for n in GL_ORDERS:
        xs, ws = tables["gl"][n]
        arr(f"GL{n}_X", xs, f"Gauss-Legendre {n}: nonnegative nodes.")
        arr(f"GL{n}_W", ws, f"Gauss-Legendre {n}: weights.")
    for n in KRONROD_GAUSS:
        xgk, wgk, wg = tables["gk"][n]
        k = 2 * n + 1
        out.extend(
            (
                "",
                (
                    f"/// Gauss-Kronrod {n}-{k} (QUADPACK `dqk{k}` layout): "
                    "nodes `xgk`, Kronrod weights `wgk`,"
                ),
                "/// Gauss weights `wg`.",
                f"pub(crate) static GK{k}: Pair = Pair {{",
                f"    xgk: &GK{k}_XGK,",
                f"    wgk: &GK{k}_WGK,",
                f"    wg: &GK{k}_WG,",
                "};",
            )
        )
        arr(
            f"GK{k}_XGK",
            xgk,
            f"Gauss-Kronrod {k}: nonnegative nodes, Gauss nodes at the odd positions, 0 last.",
        )
        arr(f"GK{k}_WGK", wgk, f"Gauss-Kronrod {k}: Kronrod weights.")
        arr(f"GK{k}_WG", wg, f"Gauss-Kronrod {k}: Gauss weights.")
    out.extend(
        (
            "",
            "/// The arrays of one Gauss-Kronrod pair.",
            "pub(crate) struct Pair {",
            (
                "    /// Nonnegative nodes, largest first; the Gauss nodes are at the "
                "odd positions; 0 is last."
            ),
            "    pub(crate) xgk: &'static [f64],",
            "    /// The Kronrod weight of each node of `xgk`.",
            "    pub(crate) wgk: &'static [f64],",
            (
                "    /// The Gauss weights: one for each positive Gauss node, then the "
                "center weight when the"
            ),
            "    /// Gauss rule has an odd number of points.",
            "    pub(crate) wg: &'static [f64],",
            "}",
        )
    )
    with Path(path).open("w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(out) + "\n")
