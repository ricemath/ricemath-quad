#!/usr/bin/env python3
"""Reference values for the sampled-data functions of src/sampled.rs, in exact fractions.

Standard library only (fractions, math, random). It shares no code with the crate and uses no
closed form of the crate: the weights come from integrating Lagrange basis polynomials over
the interval of the rule, the derivatives from collecting the coefficients of the integral
as a polynomial in the coordinates, and the peak weights from the integral applied to unit
vectors. Inputs are binary64 numbers; every expected value is computed from the exact
values of these inputs and then rounded once to binary64.

Usage: python3 tools/oracle/gen_sampled.py [output]   (default tests/data/sampled_cases.tsv)

File format: lines starting with '#' are comments. Other lines are tab separated:
  case  name  x  y  u_y  u_x  cov  wT  cumT  wS  IS  cumS  scale  uT  uS  ucov  ucommon  uxy
  poly  name  x  y  exact  scale
  peak  name  x  y  u_y  i_start  i_end  n_base  area  scale  u
  between  name  x  a  b  weights
A list is comma separated binary64 text; '-' means the column is not given.
"""
import math
import random
import sys
from fractions import Fraction as F

SEED = 20261224


def fl(v):
    return repr(float(v))


def lst(vs):
    return ",".join(fl(v) for v in vs)


def poly_mul(a, b):
    out = [F(0)] * (len(a) + len(b) - 1)
    for i, ai in enumerate(a):
        for j, bj in enumerate(b):
            out[i + j] += ai * bj
    return out


def poly_int(c, lo, hi):
    return sum(ck * (hi ** (k + 1) - lo ** (k + 1)) / (k + 1) for k, ck in enumerate(c))


def lag_weights(pts, lo, hi):
    """Integral over [lo, hi] of each Lagrange basis polynomial of the points pts."""
    ws = []
    for j, pj in enumerate(pts):
        basis = [F(1)]
        for m, pm in enumerate(pts):
            if m != j:
                basis = poly_mul(basis, [-pm / (pj - pm), 1 / (pj - pm)])
        ws.append(poly_int(basis, lo, hi))
    return ws


def trap_w(x):
    n = len(x)
    w = [F(0)] * n
    for i in range(n - 1):
        a, b = lag_weights([x[i], x[i + 1]], x[i], x[i + 1])
        w[i] += a
        w[i + 1] += b
    return w


def simp_parts(x):
    """List of (first index, interval lo, interval hi) of the parabola pieces of simpson_x."""
    n = len(x)
    if n == 2:
        return [("lin", 0, x[0], x[1])]
    parts = [("par", 2 * p, x[2 * p], x[2 * p + 2]) for p in range((n - 1) // 2)]
    if (n - 1) % 2:
        parts.append(("par", n - 3, x[n - 2], x[n - 1]))
    return parts


def piece_w(x, kind, i, lo, hi):
    pts = [x[i], x[i + 1]] if kind == "lin" else [x[i], x[i + 1], x[i + 2]]
    return pts, lag_weights(pts, lo, hi)


def simp_w(x):
    w = [F(0)] * len(x)
    for kind, i, lo, hi in simp_parts(x):
        _, ws = piece_w(x, kind, i, lo, hi)
        for k, wk in enumerate(ws):
            w[i + k] += wk
    return w


def cum_simp(x, y):
    n = len(x)
    out, acc = [F(0)], F(0)
    for i in range(n - 1):
        if n == 2:
            first, kind = 0, "lin"
        elif i == 0:
            first, kind = 0, "par"
        else:
            first, kind = i - 1, "par"
        _, ws = piece_w(x, kind, first, x[i], x[i + 1])
        acc += sum(wk * y[first + k] for k, wk in enumerate(ws))
        out.append(acc)
    return out


def dot(w, y):
    return sum(a * b for a, b in zip(w, y))


def grid(rng, n):
    steps, s = [], 10 ** rng.uniform(-1, 1)
    for _ in range(n - 1):
        s = min(1e3, max(1e-3, s * 10 ** rng.uniform(-3, 3)))
        steps.append(s)
    x, v = [rng.uniform(-5, 5)], 0.0
    v = x[0]
    for s in steps:
        nv = v + s
        if not nv > v:
            nv = math.nextafter(v, math.inf)
        x.append(nv)
        v = nv
    return x


def gen_case(rng, idx, n):
    x = grid(rng, n)
    y = [rng.uniform(-10, 10) for _ in range(n)]
    uy = [rng.uniform(0.01, 1) for _ in range(n)]
    ux = [(x[i + 1] - x[i]) * rng.uniform(0.01, 0.2) for i in range(n - 1)] + [0.01]
    X = [F(v) for v in x]
    Y = [F(v) for v in y]
    wT = trap_w(X)
    wS = simp_w(X)
    cumT = [F(0)]
    for i in range(n - 1):
        cumT.append(cumT[-1] + (X[i + 1] - X[i]) * (Y[i] + Y[i + 1]) / 2)
    cumS = cum_simp(X, Y)
    IS = dot(wS, Y)
    ymax = max(abs(v) for v in y)
    scale = ymax * sum(abs(w) for w in wT + wS) * 2 + ymax * 3 * (x[-1] - x[0])
    UY2 = [F(v) ** 2 for v in uy]
    uT = math.sqrt(float(sum(w * w * u for w, u in zip(wT, UY2))))
    uS = math.sqrt(float(sum(w * w * u for w, u in zip(wS, UY2))))
    cov = ucov = "-"
    if n <= 12:
        b = [[F(rng.uniform(-1, 1)) for _ in range(3)] for _ in range(n)]
        V = [[sum(b[i][k] * b[j][k] for k in range(3)) for j in range(n)] for i in range(n)]
        cov = lst([V[i][j] for i in range(n) for j in range(n)])
        ucov = fl(math.sqrt(float(sum(wT[i] * V[i][j] * wT[j] for i in range(n) for j in range(n)))))
    common = F(0.05)
    ucommon = math.sqrt(float(sum(w * w * u for w, u in zip(wT, UY2)) + (common * sum(wT)) ** 2))
    # derivative of the integral with respect to each x_i: the coefficient of x_i in
    # sum (x_{i+1} - x_i)(y_i + y_{i+1})/2.
    d = [F(0)] * n
    for i in range(n - 1):
        c = (Y[i] + Y[i + 1]) / 2
        d[i + 1] += c
        d[i] -= c
    UX2 = [F(v) ** 2 for v in ux]
    uxy = math.sqrt(float(sum(w * w * u for w, u in zip(wT, UY2)) + sum(a * a * u for a, u in zip(d, UX2))))
    return "\t".join(["case", f"c{idx}_n{n}", lst(x), lst(y), lst(uy), lst(ux), cov, lst(wT), lst(cumT),
                      lst(wS), fl(IS), lst(cumS), fl(scale), fl(uT), fl(uS), ucov, fl(ucommon), fl(uxy)])


def gen_poly(rng, idx, n, degree, even):
    if even:
        h = rng.choice([1, 2, 4]) / 4
        x = [-3 + h * i for i in range(n)]
    else:
        x = [-3.0]
        for _ in range(n - 1):
            x.append(x[-1] + rng.randint(1, 40) / 16 * rng.choice([1, 1, 8, 1 / 8]))
    coef = [rng.randint(-4, 4) for _ in range(degree + 1)]
    y = [float(sum(c * F(v) ** k for k, c in enumerate(coef))) for v in x]
    exact = sum(F(c) * (F(x[-1]) ** (k + 1) - F(x[0]) ** (k + 1)) / (k + 1) for k, c in enumerate(coef))
    scale = max(abs(v) for v in y) * (x[-1] - x[0]) * 4 + 1
    return "\t".join(["poly", f"p{idx}_n{n}_d{degree}", lst(x), lst(y), fl(exact), fl(scale)])


def gen_peak(rng, idx):
    n = rng.randint(12, 60)
    # uneven but moderate spacing (steps between 0.04 and 0.16) so that the peak is sampled
    x0 = rng.uniform(-2, 2)
    x = [x0 + 0.1 * i + 0.03 * math.sin(i) for i in range(n)]
    a, b = rng.uniform(-0.5, 0.5), rng.uniform(-1, 1)
    c = x[n // 2]
    y = [a + b * v + 5 * math.exp(-((v - c) / 0.4) ** 2) for v in x]
    uy = [rng.uniform(0.01, 0.2) for _ in range(n)]
    nb = rng.randint(1, 3)
    i_s = rng.randint(nb - 1, n // 2 - 2)
    i_e = rng.randint(n // 2 + 2, n - nb)
    X = [F(v) for v in x]
    Y = [F(v) for v in y]

    def area(yv):
        xa = sum(X[i_s + 1 - nb:i_s + 1]) / nb
        xb = sum(X[i_e:i_e + nb]) / nb
        ya = sum(yv[i_s + 1 - nb:i_s + 1]) / nb
        yb = sum(yv[i_e:i_e + nb]) / nb
        m = (yb - ya) / (xb - xa)
        r = [yv[i] - (ya + m * (X[i] - xa)) for i in range(n)]
        return sum((X[i + 1] - X[i]) * (r[i] + r[i + 1]) / 2 for i in range(i_s, i_e))

    lo, hi = i_s + 1 - nb, i_e + nb - 1
    w = {}
    for i in range(lo, hi + 1):
        e = [F(0)] * n
        e[i] = F(1)
        w[i] = area(e)
    A = area(Y)
    assert A == sum(w[i] * Y[i] for i in w)
    u = math.sqrt(float(sum(w[i] ** 2 * F(uy[i]) ** 2 for i in w)))
    scale = sum(abs(w[i] * Y[i]) for i in w)
    return "\t".join(["peak", f"k{idx}_n{n}_nb{nb}", lst(x), lst(y), lst(uy), str(i_s), str(i_e), str(nb),
                      fl(A), fl(scale), fl(u)])


def gen_between(rng, idx):
    n = rng.randint(2, 30)
    x = grid(rng, n)
    a = rng.uniform(x[0], x[-1])
    b = rng.uniform(x[0], x[-1])
    a, b = min(a, b), max(a, b)
    if rng.random() < 0.3:
        a = x[0]
    if rng.random() < 0.3:
        b = x[-1]
    if not a < b:
        a, b = x[0], x[-1]
    X = [F(v) for v in x]
    A, B = F(a), F(b)
    w = [F(0)] * n
    for i in range(n - 1):
        lo, hi = max(A, X[i]), min(B, X[i + 1])
        if lo < hi:
            ws = lag_weights([X[i], X[i + 1]], lo, hi)
            w[i] += ws[0]
            w[i + 1] += ws[1]
    return "\t".join(["between", f"b{idx}_n{n}", lst(x), fl(a), fl(b), lst(w)])


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else "tests/data/sampled_cases.tsv"
    rng = random.Random(SEED)
    lines = []
    for idx in range(40):
        n = max(2, min(200, int(round(math.exp(rng.uniform(math.log(2), math.log(200)))))))
        if idx < 6:
            n = [2, 3, 4, 5, 200, 199][idx]
        lines.append(gen_case(rng, idx, n))
    for idx in range(12):
        n = rng.randint(3, 40)
        lines.append(gen_poly(rng, idx, n, rng.choice([0, 1, 2, 2]), False))
    for idx in range(8):
        n = 2 * rng.randint(2, 20) + 1
        lines.append(gen_poly(rng, 100 + idx, n, 3, True))
    for idx in range(10):
        lines.append(gen_peak(rng, idx))
    for idx in range(10):
        lines.append(gen_between(rng, idx))
    with open(out, "w", encoding="utf-8") as fh:
        fh.write(f"# generator: tools/oracle/gen_sampled.py seed {SEED}; exact fractions; tolerance 1e-13 relative\n")
        fh.write("\n".join(lines) + "\n")
    print(f"{len(lines)} cases written to {out}")


if __name__ == "__main__":
    main()
