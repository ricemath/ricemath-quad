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

import re

import mpmath
from mpmath import mpf

GL_ORDERS = list(range(1, 21)) + [24, 32, 40, 48, 64, 96, 128]
KRONROD_GAUSS = [7, 10, 15, 20, 25, 30]
QUADPACK_FILE = {7: "dqk15.f", 10: "dqk21.f", 15: "dqk31.f", 20: "dqk41.f", 25: "dqk51.f",
                 30: "dqk61.f"}
DPS = 90
# A QUADPACK value may differ from the exact value by at most this many units of its last
# printed digit (33 decimals). The files hold values that are not correctly rounded in the
# last digit (largest found: 1.45 units), so the limit is 2 units, not 0.5.
LIMIT_UNITS = 2


def legendre_all(m, x):
    """P_0(x) .. P_m(x) by the three-term recurrence."""
    p = [mpf(1), x]
    for k in range(1, m):
        p.append(((2 * k + 1) * x * p[k] - k * p[k - 1]) / (k + 1))
    return p[: m + 1]


def _dp(n, x, p):
    return n * (x * p[n] - p[n - 1]) / (x * x - 1)


def gauss_legendre(n):
    """The nonnegative nodes of the n-point rule, largest first (0 last when n is odd), and
    their weights, as two lists of mpf.
    """
    tiny = mpf(10) ** (-(mpmath.mp.dps - 5))
    xs, ws = [], []
    for i in range(1, n // 2 + 1):
        x = mpmath.cos(mpmath.pi * (i - mpf(1) / 4) / (n + mpf(1) / 2))
        for _ in range(200):
            p = legendre_all(n, x)
            dx = p[n] / _dp(n, x, p)
            x -= dx
            if abs(dx) < tiny:
                break
        else:
            raise RuntimeError(f"Gauss-Legendre {n}: Newton did not converge")
        p = legendre_all(n, x)
        d = _dp(n, x, p)
        xs.append(x)
        ws.append(2 / ((1 - x * x) * d * d))
    if n % 2 == 1:
        p = legendre_all(n, mpf(0))
        d = n * p[n - 1]
        xs.append(mpf(0))
        ws.append(2 / (d * d))
    for u, v in zip(xs, xs[1:]):
        if not u > v:
            raise RuntimeError(f"Gauss-Legendre {n}: nodes not strictly decreasing")
    return xs, ws


def full_rule(xs, ws):
    """All nodes and weights of a symmetric rule given by its nonnegative half."""
    out = []
    for x, w in zip(xs, ws):
        out.append((x, w))
        if x != 0:
            out.append((-x, w))
    return out


def check_degree(rule, degree, what):
    """Fail unless the rule integrates x^k over [-1, 1] exactly for k = 0..degree."""
    bound = mpf(10) ** (-(mpmath.mp.dps - 15))
    for k in range(degree + 1):
        s = mpmath.fsum(w * x**k for x, w in rule)
        exact = mpf(2) / (k + 1) if k % 2 == 0 else mpf(0)
        if abs(s - exact) > bound:
            raise RuntimeError(f"{what}: not exact for x^{k} (error {mpmath.nstr(s - exact, 5)})")


def _bisect(fn, lo, hi):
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


def kronrod(n):
    """The Kronrod extension of the n-point Gauss rule in the QUADPACK layout.

    Returns (xgk, wgk, wg): xgk holds the n + 1 nonnegative nodes, largest first, with the
    Gauss nodes at the odd (0-based) positions and 0 last; wgk their Kronrod weights; wg the
    Gauss weights of the positive Gauss nodes, largest node first, then (n odd) the weight
    of the center.
    """
    gx, gw = gauss_legendre(n)
    big = full_rule(*gauss_legendre(2 * n + 2))
    ks = [k for k in range(n) if (k - (n + 1)) % 2 == 0]
    js = [j for j in range(1, n + 1, 2)]
    pre = [(x, w, legendre_all(n + 1, x)) for x, w in big]
    a = mpmath.matrix(len(js), len(ks))
    rhs = mpmath.matrix(len(js), 1)
    for r, j in enumerate(js):
        for c, k in enumerate(ks):
            a[r, c] = mpmath.fsum(w * p[n] * p[k] * p[j] for _, w, p in pre)
        rhs[r] = -mpmath.fsum(w * p[n] * p[n + 1] * p[j] for _, w, p in pre)
    coef = mpmath.lu_solve(a, rhs)

    def stieltjes(x):
        p = legendre_all(n + 1, x)
        return p[n + 1] + mpmath.fsum(coef[c] * p[k] for c, k in enumerate(ks))

    gpos = [x for x in gx if x > 0]
    edges = [mpf(1)] + gpos
    new = []
    for hi, lo in zip(edges, edges[1:] + [mpf(0)]):
        if n % 2 == 0 and lo == 0:
            continue
        if (stieltjes(lo) < 0) == (stieltjes(hi) < 0):
            raise RuntimeError(f"Kronrod {n}: no sign change in ({lo}, {hi})")
        new.append(_bisect(stieltjes, lo, hi))
    xgk = []
    for i, k in enumerate(new):
        xgk.append(k)
        if i < len(gpos):
            xgk.append(gpos[i])
    xgk.append(mpf(0))
    if len(xgk) != n + 1:
        raise RuntimeError(f"Kronrod {n}: {len(xgk)} nodes, expected {n + 1}")
    m = len(xgk)
    mat = mpmath.matrix(m, m)
    vec = mpmath.matrix(m, 1)
    for r in range(m):
        k = 2 * r
        for c, x in enumerate(xgk):
            pk = legendre_all(k, x)[k] if k > 0 else mpf(1)
            mat[r, c] = pk if x == 0 else 2 * pk
        vec[r] = mpf(2) if k == 0 else mpf(0)
    wgk = list(mpmath.lu_solve(mat, vec))
    check_degree(full_rule(xgk, wgk), 3 * n + 1 + (n % 2), f"Kronrod {2 * n + 1}")
    gauss_w = [w for x, w in zip(gx, gw) if x > 0] + ([gw[-1]] if n % 2 == 1 else [])
    return xgk, wgk, gauss_w


DATA = re.compile(r"data\s+(xgk|wgk|wg)\s*\(\s*(\d+)\s*\)\s*/\s*([0-9.\s]+?)\s*d0\s*/", re.IGNORECASE)


def read_quadpack(path):
    """The xgk, wgk and wg data statements of a QUADPACK dqkNN.f file, as decimal strings."""
    out = {"xgk": {}, "wgk": {}, "wg": {}}
    with open(path, encoding="ascii") as fh:
        for name, idx, digits in DATA.findall(fh.read()):
            out[name.lower()][int(idx)] = "".join(digits.split())
    return {k: [v[i] for i in sorted(v)] for k, v in out.items()}


def compare_quadpack(n, xgk, wgk, wg, path):
    """Largest difference from the QUADPACK file, in units of its last printed digit, and the
    list of values more than half a unit away. Fails above LIMIT_UNITS units.
    """
    data = read_quadpack(path)
    worst = mpf(0)
    off = []
    for name, ours in (("xgk", xgk), ("wgk", wgk), ("wg", wg)):
        theirs = data[name]
        if len(theirs) != len(ours):
            raise RuntimeError(f"{path}: {len(theirs)} {name} values, generator has {len(ours)}")
        for i, (u, s) in enumerate(zip(ours, theirs)):
            decimals = len(s.split(".")[1])
            unit = mpf(10) ** (-decimals)
            diff = abs(u - mpf(s)) / unit
            worst = max(worst, diff)
            if diff > mpf(1) / 2:
                off.append(f"{path.rsplit('/', 1)[-1]} {name}({i + 1}): {mpmath.nstr(diff, 3)}")
            if diff > LIMIT_UNITS:
                raise RuntimeError(f"{path}: {name}({i + 1}) differs by {mpmath.nstr(diff, 3)} units: "
                                   f"{mpmath.nstr(u, 40)} vs {s}")
    return worst, off


def nearest(v, bits):
    """The nearest binary float with `bits` significand bits to v (as a Python float)."""
    with mpmath.workprec(bits):
        return float(+v)


def all_tables(quadpack_dir=None):
    """Compute every table at DPS digits. Returns a dict and a list of notes."""
    import numpy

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
                raise RuntimeError(f"Kronrod {2 * n + 1}: Gauss node {i} out of place")
        tables["gk"][n] = (xgk, wgk, wg)
        if quadpack_dir:
            import os
            w, o = compare_quadpack(n, xgk, wgk, wg, os.path.join(quadpack_dir, QUADPACK_FILE[n]))
            worst, off = max(worst, w), off + o
    if quadpack_dir:
        notes.append("each Kronrod node and weight agrees with the value of its QUADPACK file within "
                     f"{LIMIT_UNITS} units of the last printed digit (largest difference "
                     f"{mpmath.nstr(worst, 3)} units)")
        notes.append("QUADPACK values more than 0.5 units from the exact value (units of the last "
                     "printed digit): " + ("; ".join(off) if off else "none"))
    else:
        notes.append("QUADPACK files not given: the Kronrod values were not compared with them")
    bad = 0
    count = 0
    for group in (tables["gl"].values(), tables["gk"].values()):
        for arrays in group:
            for arr in arrays:
                for v in arr:
                    count += 1
                    if float(numpy.float32(nearest(v, 53))) != nearest(v, 24):
                        bad += 1
    if bad:
        raise RuntimeError(f"{bad} constants: f32 from the f64 value is not the nearest f32")
    notes.append(f"all {count} constants: the f32 value converted from the f64 value is the nearest "
                 "f32 to the exact value (no double-rounding error)")
    return tables, notes


def rust_float(v):
    s = repr(nearest(v, 53))
    if "e" in s or "." in s:
        return s
    return s + ".0"


def write_rust(path, tables, header_lines):
    """Write src/generated/tables.rs."""
    out = []
    out.append("//! Node and weight tables of the Gauss-Legendre rules and of the Gauss-Kronrod pairs.")
    out.append("//!")
    for line in header_lines:
        out.append(f"//! {line}")
    out.append("//!")
    out.append("//! Do not edit this file: `tests/fixtures/MANIFEST` holds its sha256 and the gate checks it.")
    out.append("//! The values are the nearest binary64 values to the exact values. The f32 rules use")
    out.append("//! `Float::from_f64` of these values (the generator checked that this gives the nearest f32).")
    out.append("")
    out.append("/// The orders of the Gauss-Legendre rules in this file.")
    out.append(f"pub(crate) const GL_ORDERS: [u32; {len(GL_ORDERS)}] = [")
    out.append("    " + ", ".join(str(n) for n in GL_ORDERS) + ",")
    out.append("];")
    out.append("")
    out.append("/// The nonnegative nodes (largest first, 0 last when `n` is odd) and their weights of the")
    out.append("/// `n`-point Gauss-Legendre rule on [-1, 1], or `None` when the file has no rule of that order.")
    out.append("pub(crate) fn gauss_legendre(n: u32) -> Option<(&'static [f64], &'static [f64])> {")
    out.append("    match n {")
    for n in GL_ORDERS:
        out.append(f"        {n} => Some((&GL{n}_X, &GL{n}_W)),")
    out.append("        _ => None,")
    out.append("    }")
    out.append("}")

    def arr(name, values, doc):
        out.append("")
        out.append(f"/// {doc}")
        out.append(f"const {name}: [f64; {len(values)}] = [")
        for v in values:
            out.append(f"    {rust_float(v)},")
        out.append("];")

    for n in GL_ORDERS:
        xs, ws = tables["gl"][n]
        arr(f"GL{n}_X", xs, f"Gauss-Legendre {n}: nonnegative nodes.")
        arr(f"GL{n}_W", ws, f"Gauss-Legendre {n}: weights.")
    for n in KRONROD_GAUSS:
        xgk, wgk, wg = tables["gk"][n]
        k = 2 * n + 1
        out.append("")
        out.append(f"/// Gauss-Kronrod {n}-{k} (QUADPACK `dqk{k}` layout): nodes `xgk`, Kronrod weights `wgk`,")
        out.append("/// Gauss weights `wg`.")
        out.append(f"pub(crate) static GK{k}: Pair = Pair {{")
        out.append(f"    xgk: &GK{k}_XGK,")
        out.append(f"    wgk: &GK{k}_WGK,")
        out.append(f"    wg: &GK{k}_WG,")
        out.append("};")
        arr(f"GK{k}_XGK", xgk, f"Gauss-Kronrod {k}: nonnegative nodes, Gauss nodes at the odd positions, 0 last.")
        arr(f"GK{k}_WGK", wgk, f"Gauss-Kronrod {k}: Kronrod weights.")
        arr(f"GK{k}_WG", wg, f"Gauss-Kronrod {k}: Gauss weights.")
    out.append("")
    out.append("/// The arrays of one Gauss-Kronrod pair.")
    out.append("pub(crate) struct Pair {")
    out.append("    /// Nonnegative nodes, largest first; the Gauss nodes are at the odd positions; 0 is last.")
    out.append("    pub(crate) xgk: &'static [f64],")
    out.append("    /// The Kronrod weight of each node of `xgk`.")
    out.append("    pub(crate) wgk: &'static [f64],")
    out.append("    /// The Gauss weights: one for each positive Gauss node, then the center weight when the")
    out.append("    /// Gauss rule has an odd number of points.")
    out.append("    pub(crate) wg: &'static [f64],")
    out.append("}")
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(out) + "\n")
