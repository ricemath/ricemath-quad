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
from fractions import Fraction
from pathlib import Path

SEED = 20261224
F = Fraction
Frs = list[Fraction]


def fl(v: float | Fraction) -> str:
    """Return the shortest text of v rounded once to binary64."""
    return repr(float(v))


def lst(vs: list[float] | Frs) -> str:
    """Return a comma separated list of binary64 text."""
    return ",".join(fl(v) for v in vs)


def poly_mul(a: Frs, b: Frs) -> Frs:
    """Return the product of two polynomials (lowest power first)."""
    out = [F(0)] * (len(a) + len(b) - 1)
    for i, ai in enumerate(a):
        for j, bj in enumerate(b):
            out[i + j] += ai * bj
    return out


def poly_int(c: Frs, lo: Fraction, hi: Fraction) -> Fraction:
    """Return the exact integral of the polynomial c from lo to hi."""
    return sum((ck * (hi ** (k + 1) - lo ** (k + 1)) / (k + 1) for k, ck in enumerate(c)), F(0))


def lag_weights(pts: Frs, lo: Fraction, hi: Fraction) -> Frs:
    """Return the integral over [lo, hi] of each Lagrange basis polynomial of pts."""
    ws = []
    for j, pj in enumerate(pts):
        basis = [F(1)]
        for m, pm in enumerate(pts):
            if m != j:
                basis = poly_mul(basis, [-pm / (pj - pm), 1 / (pj - pm)])
        ws.append(poly_int(basis, lo, hi))
    return ws


def trap_w(x: Frs) -> Frs:
    """Return the trapezoid weights of the points x."""
    w = [F(0)] * len(x)
    for i in range(len(x) - 1):
        a, b = lag_weights([x[i], x[i + 1]], x[i], x[i + 1])
        w[i] += a
        w[i + 1] += b
    return w


def simp_parts(x: Frs) -> list[tuple[str, int, Fraction, Fraction]]:
    """Return (kind, first index, lo, hi) of the pieces of simpson_x."""
    n = len(x)
    if n == 2:
        return [("lin", 0, x[0], x[1])]
    parts = [("par", 2 * p, x[2 * p], x[2 * p + 2]) for p in range((n - 1) // 2)]
    if (n - 1) % 2:
        parts.append(("par", n - 3, x[n - 2], x[n - 1]))
    return parts


def piece_w(x: Frs, kind: str, i: int, lo: Fraction, hi: Fraction) -> Frs:
    """Return the weights of one piece, integrated over [lo, hi]."""
    pts = [x[i], x[i + 1]] if kind == "lin" else [x[i], x[i + 1], x[i + 2]]
    return lag_weights(pts, lo, hi)


def simp_w(x: Frs) -> Frs:
    """Return the weights of simpson_x for the points x."""
    w = [F(0)] * len(x)
    for kind, i, lo, hi in simp_parts(x):
        for k, wk in enumerate(piece_w(x, kind, i, lo, hi)):
            w[i + k] += wk
    return w


def cum_simp(x: Frs, y: Frs) -> Frs:
    """Return the running Simpson integral: strip i uses the points i-1, i, i+1."""
    n = len(x)
    out, acc = [F(0)], F(0)
    for i in range(n - 1):
        if n == 2:
            first, kind = 0, "lin"
        elif i == 0:
            first, kind = 0, "par"
        else:
            first, kind = i - 1, "par"
        ws = piece_w(x, kind, first, x[i], x[i + 1])
        acc += sum((wk * y[first + k] for k, wk in enumerate(ws)), F(0))
        out.append(acc)
    return out


def dot(w: Frs, y: Frs) -> Fraction:
    """Return the exact dot product."""
    return sum((a * b for a, b in zip(w, y, strict=True)), F(0))


def wsum(w: Frs, u2: Frs) -> Fraction:
    """Return sum w_i^2 u2_i."""
    return sum((a * a * b for a, b in zip(w, u2, strict=True)), F(0))


def grid(rng: random.Random, n: int) -> list[float]:
    """Return n strictly rising points; neighbour steps change by up to 1e3 each time."""
    s = 10 ** rng.uniform(-1, 1)
    x = [rng.uniform(-5, 5)]
    for _ in range(n - 1):
        s = min(1e3, max(1e-3, s * 10 ** rng.uniform(-3, 3)))
        nv = x[-1] + s
        x.append(nv if nv > x[-1] else math.nextafter(x[-1], math.inf))
    return x


def gen_case(rng: random.Random, idx: int, n: int) -> str:
    """Return one line of kind case."""
    x = grid(rng, n)
    y = [rng.uniform(-10, 10) for _ in range(n)]
    uy = [rng.uniform(0.01, 1) for _ in range(n)]
    ux = [(x[i + 1] - x[i]) * rng.uniform(0.01, 0.2) for i in range(n - 1)] + [0.01]
    xs, ys = [F(v) for v in x], [F(v) for v in y]
    w_t, w_s = trap_w(xs), simp_w(xs)
    cum_t = [F(0)]
    for i in range(n - 1):
        cum_t.append(cum_t[-1] + (xs[i + 1] - xs[i]) * (ys[i] + ys[i + 1]) / 2)
    cum_s = cum_simp(xs, ys)
    i_s = dot(w_s, ys)
    ymax = max(abs(v) for v in y)
    scale = ymax * sum(abs(w) for w in w_t + w_s) * 2 + ymax * 3 * (x[-1] - x[0])
    uy2 = [F(v) ** 2 for v in uy]
    u_t = math.sqrt(float(wsum(w_t, uy2)))
    u_s = math.sqrt(float(wsum(w_s, uy2)))
    cov = ucov = "-"
    if n <= 12:
        b = [[F(rng.uniform(-1, 1)) for _ in range(3)] for _ in range(n)]
        v = [[sum((b[i][k] * b[j][k] for k in range(3)), F(0)) for j in range(n)] for i in range(n)]
        cov = lst([v[i][j] for i in range(n) for j in range(n)])
        quad = sum((w_t[i] * v[i][j] * w_t[j] for i in range(n) for j in range(n)), F(0))
        ucov = fl(math.sqrt(float(quad)))
    common = F(0.05)
    ucommon = math.sqrt(float(wsum(w_t, uy2) + (common * sum(w_t, F(0))) ** 2))
    # derivative of the integral with respect to each x_i: the coefficient of x_i in
    # sum (x_{i+1} - x_i)(y_i + y_{i+1})/2.
    d = [F(0)] * n
    for i in range(n - 1):
        c = (ys[i] + ys[i + 1]) / 2
        d[i + 1] += c
        d[i] -= c
    ux2 = [F(v) ** 2 for v in ux]
    uxy = math.sqrt(float(wsum(w_t, uy2) + wsum(d, ux2)))
    cols = [
        "case", f"c{idx}_n{n}", lst(x), lst(y), lst(uy), lst(ux), cov, lst(w_t), lst(cum_t),
        lst(w_s), fl(i_s), lst(cum_s), fl(scale), fl(u_t), fl(u_s), ucov, fl(ucommon), fl(uxy),
    ]  # fmt: skip
    return "\t".join(cols)


def gen_poly(rng: random.Random, idx: int, n: int, degree: int, *, even: bool) -> str:
    """Return one line of kind poly: integer coefficients, dyadic points, exact integral."""
    if even:
        h = rng.choice([1, 2, 4]) / 4
        x = [-3 + h * i for i in range(n)]
    else:
        x = [-3.0]
        for _ in range(n - 1):
            x.append(x[-1] + rng.randint(1, 40) / 16 * rng.choice([1, 1, 8, 1 / 8]))
    coef = [rng.randint(-4, 4) for _ in range(degree + 1)]
    y = [float(sum((c * F(v) ** k for k, c in enumerate(coef)), F(0))) for v in x]
    exact = sum(
        (F(c) * (F(x[-1]) ** (k + 1) - F(x[0]) ** (k + 1)) / (k + 1) for k, c in enumerate(coef)),
        F(0),
    )
    scale = max(abs(v) for v in y) * (x[-1] - x[0]) * 4 + 1
    return "\t".join(["poly", f"p{idx}_n{n}_d{degree}", lst(x), lst(y), fl(exact), fl(scale)])


def gen_peak(rng: random.Random, idx: int) -> str:
    """Return one line of kind peak: a Gaussian on a sloped line."""
    n = rng.randint(12, 60)
    # uneven but moderate spacing (steps between 0.04 and 0.16) so that the peak is sampled
    x0 = rng.uniform(-2, 2)
    x = [x0 + 0.1 * i + 0.03 * math.sin(i) for i in range(n)]
    a, b = rng.uniform(-0.5, 0.5), rng.uniform(-1, 1)
    c = x[n // 2]
    y = [a + b * v + 5 * math.exp(-(((v - c) / 0.4) ** 2)) for v in x]
    uy = [rng.uniform(0.01, 0.2) for _ in range(n)]
    nb = rng.randint(1, 3)
    i_s = rng.randint(nb - 1, n // 2 - 2)
    i_e = rng.randint(n // 2 + 2, n - nb)
    xs, ys = [F(v) for v in x], [F(v) for v in y]

    def area(yv: Frs) -> Fraction:
        xa = sum(xs[i_s + 1 - nb : i_s + 1], F(0)) / nb
        xb = sum(xs[i_e : i_e + nb], F(0)) / nb
        ya = sum(yv[i_s + 1 - nb : i_s + 1], F(0)) / nb
        yb = sum(yv[i_e : i_e + nb], F(0)) / nb
        m = (yb - ya) / (xb - xa)
        r = [yv[i] - (ya + m * (xs[i] - xa)) for i in range(n)]
        return sum(((xs[i + 1] - xs[i]) * (r[i] + r[i + 1]) / 2 for i in range(i_s, i_e)), F(0))

    w = {}
    for i in range(i_s + 1 - nb, i_e + nb):
        e = [F(0)] * n
        e[i] = F(1)
        w[i] = area(e)
    total = area(ys)
    if total != sum((w[i] * ys[i] for i in w), F(0)):
        msg = "the area is not linear in y"
        raise ValueError(msg)
    u = math.sqrt(float(sum((w[i] ** 2 * F(uy[i]) ** 2 for i in w), F(0))))
    scale = sum(abs(w[i] * ys[i]) for i in w)
    cols = [
        "peak", f"k{idx}_n{n}_nb{nb}", lst(x), lst(y), lst(uy), str(i_s), str(i_e), str(nb),
        fl(total), fl(scale), fl(u),
    ]  # fmt: skip
    return "\t".join(cols)


def gen_between(rng: random.Random, idx: int) -> str:
    """Return one line of kind between: weights of the piecewise-linear integral from a to b."""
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
    xs = [F(v) for v in x]
    w = [F(0)] * n
    for i in range(n - 1):
        lo, hi = max(F(a), xs[i]), min(F(b), xs[i + 1])
        if lo < hi:
            ws = lag_weights([xs[i], xs[i + 1]], lo, hi)
            w[i] += ws[0]
            w[i + 1] += ws[1]
    return "\t".join(["between", f"b{idx}_n{n}", lst(x), fl(a), fl(b), lst(w)])


def main() -> None:
    """Write the case file."""
    out = sys.argv[1] if len(sys.argv) > 1 else "tests/data/sampled_cases.tsv"
    make_rng = random.Random  # seeded test data, not for security
    rng = make_rng(SEED)
    lines = []
    for idx in range(40):
        n = round(math.exp(rng.uniform(math.log(2), math.log(200))))
        if idx < 6:
            n = [2, 3, 4, 5, 200, 199][idx]
        lines.append(gen_case(rng, idx, max(2, min(200, n))))
    for idx in range(12):
        n = rng.randint(3, 40)
        lines.append(gen_poly(rng, idx, n, rng.choice([0, 1, 2, 2]), even=False))
    for idx in range(8):
        n = 2 * rng.randint(2, 20) + 1
        lines.append(gen_poly(rng, 100 + idx, n, 3, even=True))
    lines += [gen_peak(rng, idx) for idx in range(10)]
    lines += [gen_between(rng, idx) for idx in range(10)]
    head = (
        f"# generator: tools/oracle/gen_sampled.py seed {SEED}; exact fractions; 1e-13 relative\n"
    )
    Path(out).write_text(head + "\n".join(lines) + "\n", encoding="utf-8")
    sys.stdout.write(f"{len(lines)} cases written to {out}\n")


if __name__ == "__main__":
    main()
