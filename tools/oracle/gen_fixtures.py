"""Write the node tables, the fixtures of tests/fixtures/ and their MANIFEST.

Run from the repository root (needs mpmath, numpy and scipy; the gate does not run this file):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --quadpack PATH --date YYYY-MM-DD

PATH is a folder with the QUADPACK files dqk15.f ... dqk61.f of netlib (public domain). They are
read as text only (the data statements of the nodes and weights), never compiled or run.

Outputs:
  src/generated/tables.rs       the node and weight tables (tools/oracle/rules.py)
  tests/fixtures/problems.tsv   the catalog with exact values, f64 (problems_f32.tsv: f32)
  tests/fixtures/rules.tsv      one fixed rule on one problem, f64 (rules_f32.tsv: f32)
  tests/fixtures/cases.tsv      one adaptive routine on one problem, f64 (cases_f32.tsv: f32)
  tests/fixtures/samples.tsv    one sampled-data rule on one sample set (samples_f32.tsv: f32)
  tests/fixtures/sequences.tsv  one sequence for the epsilon algorithm (sequences_f32.tsv: f32)
  tests/fixtures/MANIFEST       the sha256 of each file above and of the generator sources

Routes: O = exact values in mpmath at DPS digits; X = scipy (quad, tanhsinh, trapezoid,
simpson) in float64; P = the properties of the spec files, checked by tests/common/. The
exact rules of each column are in the header of each file (RULES below).
"""

import argparse
import hashlib
import math
import os
import sys
import warnings

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import mpmath
import numpy as np
import problems as P
import rules as R
import scipy
import scipy.integrate
from mpmath import mpf

GENERATOR_VERSION = "1.0"
DPS = 60
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
UFLOW = {"f64": 2.0**-1022, "f32": 2.0**-126}
BITS = {"f64": 53, "f32": 24}
TOLS = {"f64": (1e-12, 1e-10), "f32": (1e-5, 1e-4)}
LIMIT = 50
MAX_EVALS = {
    "qag": 21 * (2 * LIMIT - 1),
    "qags": 21 * (2 * LIMIT - 1),
    "qagi": 15 * (2 * LIMIT - 1),
    "tanh_sinh": 4096,
    "exp_sinh": 4096,
    "sinh_sinh": 4096,
    "romberg": 65537,
    "adaptive_simpson": 200001,
}
ROUTINES = list(MAX_EVALS)
SAMPLE_PROBLEMS = [
    "power.k1",
    "power.k3",
    "exp.c1",
    "cos.k10",
    "runge.c1",
    "sqrt1p",
    "xsin.k1",
    "power.a0.5",
]
SAMPLE_N = [2, 3, 4, 5, 9, 17, 65, 129]
UNEVEN_N = [2, 3, 5, 17, 129]
NOISE_SAMPLES = 1000

PCOLS = [
    "id",
    "family",
    "params",
    "a",
    "b",
    "class",
    "hard",
    "o",
    "o_dec",
    "l1",
    "nf",
    "ends_finite",
    "probes",
]
RCOLS = [
    "rule",
    "id",
    "o_rule",
    "o_rule_dec",
    "resabs",
    "resasc",
    "abserr_lo",
    "abserr_hi",
    "tol",
    "est_ok",
]
CCOLS = ["routine", "id", "epsabs", "epsrel", "tol", "max_evals", "expect", "x", "x_neval", "x_ier"]
SCOLS = ["rule", "id", "n", "dx", "xs", "ys", "o", "o_dec", "x", "tol", "exact_poly"]
QCOLS = ["id", "terms", "o", "o_dec", "x", "tol"]

PROBLEM_RULES = [
    (
        "a, b: the limits in the float type of the file (inf for an infinite limit); params: the "
        "binary64 parameters of the family (the f32 file computes the function in f64 and rounds the "
        "value to f32)"
    ),
    (
        "o: the exact integral between these limits (closed form in mpmath, cross-checked with "
        "mpmath.quad), nearest binary64; o_dec: 30 digits"
    ),
    (
        "l1: the integral of |f| (mpmath, about 8 digits); nf: the float noise of the integrand, the "
        "integral of |f_float - f| / eps + |x f'(x)| (sampled at 1000 points; see gen_fixtures.py)"
    ),
    (
        "ends_finite: 1 when f is finite at both limits in the float type (Romberg and adaptive Simpson "
        "evaluate the limits); probes: x:y:t, |f(x) - y| <= t for the catalog function of tests/common"
    ),
]
RULE_RULES = [
    (
        "rule: gl<n> (Gauss-Legendre, n points) or gk<n> (Gauss-Kronrod pair, n Kronrod points); one row "
        "for each finite problem"
    ),
    (
        "the rule evaluates f at centr - absc and centr + absc with centr = 0.5 * (a + b), hlgth = "
        "0.5 * (b - a), absc = hlgth * node, in the float type (QUADPACK order); the f32 nodes and "
        "weights are the nearest f32 values"
    ),
    (
        "o_rule: the rule in exact arithmetic (exact weights, exact f) at those float nodes; resabs, "
        "resasc: the same for the QUADPACK sums (gk rows; '-' for gl rows)"
    ),
    (
        "tol: 2 * (sum of |w f_float(x) - w f(x)| * |hlgth|) + k * eps * resabs, k = the smallest power "
        "of two >= 2 * (points + 4); check: |result - o_rule| <= tol, and the same for resabs and resasc "
        "(gk rows)"
    ),
    (
        "abserr_lo, abserr_hi: the QUADPACK error formula over the box result +- tol, resg +- tol, "
        "resasc and resabs +- their tol, with the eps and the smallest normal of the type; check: "
        "abserr_lo <= abserr <= abserr_hi"
    ),
    (
        "est_ok: 1 when the class is smooth and abserr_lo >= |o_rule - o| (the estimate holds in exact "
        "arithmetic); check: |result - o| <= abserr + tol"
    ),
]
CASE_RULES = [
    (
        "routine: the adaptive routine (qag with the pair Gk21); one row for each problem that the "
        "routine accepts (finite limits; qagi and exp_sinh: one or two infinite limits; sinh_sinh: both "
        "infinite; romberg and adaptive_simpson: also ends_finite = 1)"
    ),
    (
        "epsabs, epsrel: the options of the run; max_evals: the options field max_evaluations and the "
        "largest number of calls of f permitted (qag family: the work area capacity 50)"
    ),
    "tol: 4 * max(epsabs, epsrel * |o|) + 64 * eps * max(l1, nf)",
    (
        "expect: converged (the status must be Converged, |value - o| <= tol, abserr <= max(epsabs, "
        "epsrel * |value|)) or any (no demand on the value; the run must stay in the budget)"
    ),
    (
        "x, x_neval, x_ier: route X, scipy.integrate.quad (QUADPACK qagse or qagie, limit 50) for the "
        "qag family, romberg and adaptive_simpson; scipy.integrate.tanhsinh for the double exponential "
        "rules ('-': no converged scipy result); check: |value - x| <= tol + |x - o|"
    ),
    (
        "expect is converged for: qag, classes smooth, peaked, oscillatory where scipy quad gave ier 0 "
        "within tol; qags and qagi, every row where scipy quad gave ier 0 within tol; tanh_sinh, class "
        "smooth and the end-point problems that are not hard; exp_sinh and sinh_sinh, every problem "
        "that is not hard; romberg and adaptive_simpson, class smooth. The f32 file: only the problems "
        "that are easy (smooth, peaked or simple decay, not hard) and, for the qag family, where scipy "
        "converged"
    ),
]
SAMPLE_RULES = [
    (
        "rule: trapezoid (y, dx), trapezoid_x (x, y; uneven x = a + (b - a) t^2, t = i / (n - 1)) or "
        "simpson (y, dx; the scipy 1.16 rule: composite Simpson for odd n, Cartwright's correction of the "
        "last interval for even n >= 4, the trapezoid for n = 2)"
    ),
    (
        "xs: the sample points ('-' for even spacing: x_i = a + i * dx in the float type); ys: f_float "
        "at the points; o: the rule in exact arithmetic at these values; x: scipy in float64"
    ),
    (
        "tol: (2 n + 8) * eps * (sum of the absolute terms); checks: |y - o| <= tol, |y - x| <= tol + "
        "|x - o|; exact_poly = 1: the rule is exact for the data (degree 1, or degree 3 for simpson with "
        "odd n, dyadic points), check |y - o_problem| <= tol"
    ),
]
SEQ_RULES = [
    (
        "terms: partial sums s_1 .. s_n computed in the float type (sequential sum); o: the exact "
        "limit; x: mpmath.shanks (epsilon algorithm in exact arithmetic) on the same float terms, last "
        "extrapolant (even epsilon column) of the last row"
    ),
    (
        "tol: 10 * |x - o| + (1000 eps + sqrt(eps)) * max |s_i| (the sqrt(eps) part is room for the "
        "float epsilon table, not measured); check: |value - o| <= tol for the value after the "
        "last term"
    ),
]


def fmt(v):
    v = float(v)
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(v)


def pow2ceil(x):
    p = 1
    while p < x:
        p *= 2
    return p


def nearest(v, kind):
    return R.nearest(mpf(v), BITS[kind])


class Num:
    """Float arithmetic of one type: f64 (Python float) or f32 (numpy.float32)."""

    def __init__(self, kind):
        self.kind = kind
        self.t = float if kind == "f64" else np.float32

    def __call__(self, v):
        return self.t(v)

    def f(self, family, x, params):
        v = P.f_fl(family, float(x), params)
        return float(v) if self.kind == "f64" else float(np.float32(v))


def mpf_of(v):
    return mpf(float(v))


# ---- problems -----------------------------------------------------------------------------------


def limits(prob, num):
    return num(prob["a"]), num(prob["b"])


def exact(prob, a, b):
    if prob.get("value") is not None:
        if (float(a), float(b)) != (prob["a"], prob["b"]):
            raise RuntimeError(f"{prob['id']}: limits change in this type")
        return prob["value"]()
    F = P._anti(prob["family"], prob["params"])
    return F(mpf_of(b)) - F(mpf_of(a))


def l1_of(prob):
    fam, p = prob["family"], prob["params"]
    f = lambda x: abs(P.f_mp(fam, x, p))
    a, b = mpf(prob["a"]), mpf(prob["b"])
    with mpmath.workdps(20):
        try:
            if prob["power_map"] > 1:
                m = prob["power_map"]
                v = mpmath.quad(lambda u: m * u ** (m - 1) * f(u**m), [a, b])
            else:
                pts = [a] + [mpf(s) for s in prob["splits"]] + [b]
                if prob["pieces"] > 1:
                    n = prob["pieces"]
                    pts = [a + (b - a) * i / n for i in range(n + 1)]
                v = mpmath.quad(f, pts)
        except Exception:
            return None
    return v if mpmath.isfinite(v) else None


def sample_points(a, b):
    """(x, jacobian * dt) pairs of a midpoint rule over the range, mapped for infinite limits."""
    n = NOISE_SAMPLES
    out = []
    for i in range(n):
        t = (i + 0.5) / n
        if math.isfinite(a) and math.isfinite(b):
            out.append((a + (b - a) * t, (b - a) / n))
        elif math.isfinite(a):
            out.append((a + t / (1 - t), 1 / (1 - t) ** 2 / n))
        elif math.isfinite(b):
            out.append((b - t / (1 - t), 1 / (1 - t) ** 2 / n))
        else:
            u = 2 * t - 1
            out.append((u / (1 - u * u), 2 * (1 + u * u) / (1 - u * u) ** 2 / n))
    return out


def noise(prob, a, b, num):
    eps = EPS[num.kind]
    fam, p = prob["family"], prob["params"]
    total, l1s = mpf(0), mpf(0)
    with mpmath.workdps(30):
        for x, w in sample_points(float(a), float(b)):
            x = float(num(x))
            if not math.isfinite(x):
                continue
            fm = P.f_mp(fam, mpf(x), p)
            fc = num.f(fam, x, p)
            if not (mpmath.isfinite(fm) and math.isfinite(fc)):
                continue
            x2 = mpf(x) * (1 + mpf(eps))
            d = abs(P.f_mp(fam, x2, p) - fm) / eps
            total += (abs(mpf(fc) - fm) / eps + d) * mpf(w)
            l1s += abs(fm) * mpf(w)
    return total, l1s


def probes(prob, a, b, num):
    fam, p = prob["family"], prob["params"]
    a, b = float(a), float(b)
    if math.isfinite(a) and math.isfinite(b):
        xs = [a + (b - a) * t for t in (0.125, 0.5, 0.875)]
    elif math.isfinite(a):
        xs = [a + d for d in (0.5, 1.0, 4.0)]
    elif math.isfinite(b):
        xs = [b - d for d in (0.5, 1.0, 4.0)]
    else:
        xs = [-2.0, 0.5, 3.0]
    out = []
    for x in xs:
        x = float(num(x))
        fm = P.f_mp(fam, mpf(x), p)
        y = nearest(fm, num.kind)
        fc = num.f(fam, x, p)
        ulp = abs(y) * EPS[num.kind] + 2.0**-1074
        t = 4 * abs(mpf(fc) - fm) + 4 * ulp
        out.append(f"{fmt(x)}:{fmt(y)}:{fmt(float(t) * 1.01)}")
    return ",".join(out)


def problem_rows(num):
    rows, info = [], {}
    for prob in P.PROBLEMS:
        a, b = limits(prob, num)
        o = exact(prob, a, b)
        if (float(a), float(b)) == (prob["a"], prob["b"]):
            q = P.check_value(prob, DPS)
            if abs(q - o) > mpf(10) ** -30 * max(1, abs(o)):
                raise RuntimeError(f"{prob['id']}: closed form {o} and mpmath.quad {q} differ")
        nf, l1s = noise(prob, a, b, num)
        l1 = l1_of(prob)
        if l1 is None:
            l1 = l1s
        fam, p = prob["family"], prob["params"]
        ends = all(
            math.isfinite(v) and math.isfinite(num.f(fam, v, p)) for v in (float(a), float(b))
        )
        info[prob["id"]] = {"prob": prob, "a": a, "b": b, "o": o, "l1": l1, "nf": nf, "ends": ends}
        rows.append(
            [
                prob["id"],
                fam,
                ",".join(fmt(v) for v in p) or "-",
                fmt(a),
                fmt(b),
                prob["cls"],
                "1" if prob["hard"] else "0",
                fmt(nearest(o, "f64")),
                mpmath.nstr(o, 30),
                fmt(float(l1)),
                fmt(float(nf)),
                "1" if ends else "0",
                probes(prob, a, b, num),
            ]
        )
    return rows, info


# ---- fixed rules ------------------------------------------------------------------------------


def qp_abserr(diff, resasc, resabs, eps, uflow):
    e = diff
    if resasc != 0 and e != 0:
        e = resasc * min(mpf(1), (200 * e / resasc) ** mpf(1.5))
    if resabs > uflow / (50 * eps):
        e = max(50 * eps * resabs, e)
    return e


def apply_rule(kind_rule, n, tables, pinfo, num):
    """Exact sums of one rule at the float nodes. Returns a dict."""
    prob = pinfo["prob"]
    fam, p = prob["family"], prob["params"]
    a, b = pinfo["a"], pinfo["b"]
    T = num.t
    centr = T(0.5) * (a + b)
    hlgth = T(0.5) * (b - a)
    h = mpf_of(hlgth)
    eps = EPS[num.kind]
    noise_sum = mpf(0)

    def ev(x, w):
        nonlocal noise_sum
        x = float(x)
        fm = P.f_mp(fam, mpf(x), p)
        fc = num.f(fam, x, p)
        if not (mpmath.isfinite(fm) and math.isfinite(fc)):
            raise RuntimeError(f"{prob['id']}: f is not finite at the node {x}")
        noise_sum += w * abs(mpf(fc) - fm)
        return fm

    def node(v):
        return T(nearest(v, num.kind))

    if kind_rule == "gl":
        xs, ws = tables["gl"][n]
        s, sabs = mpf(0), mpf(0)
        for x, w in zip(xs, ws, strict=False):
            if x == 0:
                fv = [ev(centr, w)]
            else:
                absc = hlgth * node(x)
                fv = [ev(centr - absc, w), ev(centr + absc, w)]
            for v in fv:
                s += w * v
                sabs += w * abs(v)
        points = n
        res = {"result": s * h, "resabs": sabs * abs(h), "resasc": None, "resg": None}
    else:
        xgk, wgk, wg = tables["gk"][n]
        m = len(xgk)
        fc = ev(centr, wgk[-1])
        resk = wgk[-1] * fc
        resg = wg[-1] * fc if n % 2 == 1 else mpf(0)
        resabs = abs(resk)
        fv1, fv2 = [None] * (m - 1), [None] * (m - 1)
        for j in range(m - 1):
            absc = hlgth * node(xgk[j])
            f1, f2 = ev(centr - absc, wgk[j]), ev(centr + absc, wgk[j])
            fv1[j], fv2[j] = f1, f2
            resk += wgk[j] * (f1 + f2)
            resabs += wgk[j] * (abs(f1) + abs(f2))
            if j % 2 == 1:
                resg += wg[(j - 1) // 2] * (f1 + f2)
        reskh = resk / 2
        resasc = wgk[-1] * abs(fc - reskh)
        for j in range(m - 1):
            resasc += wgk[j] * (abs(fv1[j] - reskh) + abs(fv2[j] - reskh))
        points = 2 * n + 1
        res = {
            "result": resk * h,
            "resg": resg * h,
            "resabs": resabs * abs(h),
            "resasc": resasc * abs(h),
        }
    k = pow2ceil(2 * (points + 4))
    tol = 2 * noise_sum * abs(h) + k * eps * res["resabs"]
    res.update(tol=tol, k=k, noise=noise_sum * abs(h))
    if kind_rule == "gk":
        uflow = mpf(UFLOW[num.kind])
        e = mpf(eps)
        diff = abs(res["result"] - res["resg"])
        ta = k * e * (res["resasc"] + res["resabs"]) + 2 * res["noise"]
        lo_hi = []
        for i in range(5):
            dd = max(mpf(0), diff - 2 * tol + i * tol)
            for j in range(5):
                ra = max(mpf(0), res["resasc"] - ta + j * ta / 2)
                for r in (res["resabs"] - tol, res["resabs"], res["resabs"] + tol):
                    lo_hi.append(qp_abserr(dd, ra, max(r, mpf(0)), e, uflow))
        widen = 16 * e
        res["abserr_lo"] = min(lo_hi) * (1 - widen)
        res["abserr_hi"] = max(lo_hi) * (1 + widen)
        res["abserr_o"] = qp_abserr(diff, res["resasc"], res["resabs"], e, uflow)
    return res


def rule_rows(tables, info, num):
    rows, est = [], [0, 0]
    names = [("gl", n) for n in R.GL_ORDERS] + [("gk", n) for n in R.KRONROD_GAUSS]
    for kind_rule, n in names:
        label = f"gl{n}" if kind_rule == "gl" else f"gk{2 * n + 1}"
        for pid, pi in info.items():
            if not (math.isfinite(pi["a"]) and math.isfinite(pi["b"])):
                continue
            r = apply_rule(kind_rule, n, tables, pi, num)
            if kind_rule == "gl":
                rows.append(
                    [
                        label,
                        pid,
                        fmt(nearest(r["result"], "f64")),
                        mpmath.nstr(r["result"], 30),
                        fmt(float(r["resabs"])),
                        "-",
                        "-",
                        "-",
                        fmt(float(r["tol"]) * 1.01),
                        "-",
                    ]
                )
                continue
            ok = pi["prob"]["cls"] == "smooth" and r["abserr_lo"] >= abs(r["result"] - pi["o"])
            if pi["prob"]["cls"] == "smooth":
                est[0] += 1
                est[1] += 1 if ok else 0
            rows.append(
                [
                    label,
                    pid,
                    fmt(nearest(r["result"], "f64")),
                    mpmath.nstr(r["result"], 30),
                    fmt(float(r["resabs"])),
                    fmt(float(r["resasc"])),
                    fmt(float(r["abserr_lo"])),
                    fmt(float(r["abserr_hi"])),
                    fmt(float(r["tol"]) * 1.01),
                    "1" if ok else "0",
                ]
            )
    note = (
        f"est_ok: the QUADPACK error estimate is not below the true error (with the margin) in "
        f"{est[1]} of the {est[0]} gk rows of class smooth"
    )
    return rows, [note]


# ---- adaptive routines ------------------------------------------------------------------------


def vec(prob):
    fam, p = prob["family"], prob["params"]
    return np.vectorize(lambda x: P.f_fl(fam, float(x), p), otypes=[float])


def scipy_quad(prob, a, b, epsabs, epsrel):
    fam, p = prob["family"], prob["params"]
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        try:
            out = scipy.integrate.quad(
                lambda x: P.f_fl(fam, x, p),
                float(a),
                float(b),
                epsabs=epsabs,
                epsrel=epsrel,
                limit=LIMIT,
                full_output=1,
            )
        except Exception:
            return None, None, None
    value, info = out[0], out[2]
    ier = 0 if len(out) == 3 else _ier_from_message(out[3])
    return value, info["neval"], ier


def _ier_from_message(msg):
    table = [
        ("maximum number of subdivisions", 1),
        ("roundoff error", 2),
        ("extremely bad integrand", 3),
        ("does not converge", 4),
        ("divergent", 5),
        ("invalid", 6),
    ]
    low = msg.lower()
    for key, ier in table:
        if key in low:
            return ier
    return 9


def scipy_tanhsinh(prob, a, b, epsabs, epsrel):
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        try:
            r = scipy.integrate.tanhsinh(vec(prob), float(a), float(b), atol=epsabs, rtol=epsrel)
        except Exception:
            return None, None, None
    return float(r.integral), int(r.nfev), int(r.status)


EASY_DECAY = {"exp", "runge", "gpeak", "sech", "alg2", "alg4"}


def easy(prob):
    if prob["hard"]:
        return False
    if prob["cls"] in ("smooth", "peaked"):
        return True
    return prob["cls"] == "infinite" and (
        prob["family"] in EASY_DECAY or (prob["family"] == "gammaint" and prob["params"][0] >= 1)
    )


def accepts(routine, pi):
    a, b = float(pi["a"]), float(pi["b"])
    fin = math.isfinite(a) and math.isfinite(b)
    both = math.isinf(a) and math.isinf(b)
    if routine in ("qag", "qags", "tanh_sinh"):
        return fin
    if routine in ("romberg", "adaptive_simpson"):
        return fin and pi["ends"]
    if routine in ("qagi", "exp_sinh"):
        return not fin and (routine == "qagi" or not both)
    if routine == "sinh_sinh":
        return both
    raise ValueError(routine)


def case_rows(info, num):
    rows, counts = [], {}
    epsabs, epsrel = TOLS[num.kind]
    eps = EPS[num.kind]
    for routine in ROUTINES:
        for pid, pi in info.items():
            if not accepts(routine, pi):
                continue
            prob, o = pi["prob"], pi["o"]
            tol = 4 * max(mpf(epsabs), epsrel * abs(o)) + 64 * eps * max(pi["l1"], pi["nf"])
            de = routine in ("tanh_sinh", "exp_sinh", "sinh_sinh")
            if de:
                x, neval, ier = scipy_tanhsinh(prob, pi["a"], pi["b"], epsabs, epsrel)
            else:
                x, neval, ier = scipy_quad(prob, pi["a"], pi["b"], epsabs, epsrel)
            good = x is not None and math.isfinite(x) and ier == 0
            within = good and abs(mpf(x) - o) <= tol
            cls = prob["cls"]
            if num.kind == "f64":
                if routine == "qag":
                    conv = within and cls in ("smooth", "peaked", "oscillatory")
                elif routine in ("qags", "qagi"):
                    conv = within
                elif routine == "tanh_sinh":
                    conv = cls == "smooth" or (cls == "endpoint" and not prob["hard"])
                elif routine in ("exp_sinh", "sinh_sinh"):
                    conv = not prob["hard"]
                else:
                    conv = cls == "smooth"
            else:
                conv = easy(prob)
                if routine in ("qag", "qags", "qagi"):
                    conv = conv and within
                if routine in ("romberg", "adaptive_simpson", "tanh_sinh"):
                    conv = conv and cls == "smooth"
            if routine == "qagi":
                me = MAX_EVALS["qagi"] * (
                    2 if math.isinf(float(pi["a"])) and math.isinf(float(pi["b"])) else 1
                )
            else:
                me = MAX_EVALS[routine]
            keep_x = good and abs(mpf(x) - o) <= 1e3 * tol
            rows.append(
                [
                    routine,
                    pid,
                    fmt(epsabs),
                    fmt(epsrel),
                    fmt(float(tol) * 1.01),
                    str(me),
                    "converged" if conv else "any",
                    fmt(x) if keep_x else "-",
                    str(neval) if neval is not None else "-",
                    str(ier) if ier is not None else "-",
                ]
            )
            c = counts.setdefault(routine, [0, 0])
            c[0] += 1
            c[1] += 1 if conv else 0
    notes = [f"{r}: {c[0]} rows, {c[1]} of them converged" for r, c in counts.items()]
    return rows, notes


# ---- sampled data -----------------------------------------------------------------------------


def simpson_exact(y, dx):
    n = len(y)
    if n == 1:
        return mpf(0), mpf(0)
    if n == 2:
        t = [dx * (y[0] + y[1]) / 2]
        return t[0], abs(dx) * (abs(y[0]) + abs(y[1])) / 2

    def basic(stop):
        s, sa = mpf(0), mpf(0)
        for i in range(0, stop, 2):
            s += y[i] + 4 * y[i + 1] + y[i + 2]
            sa += abs(y[i]) + 4 * abs(y[i + 1]) + abs(y[i + 2])
        return s * dx / 3, sa * abs(dx) / 3

    if n % 2 == 1:
        return basic(n - 2)
    s, sa = basic(n - 3)
    alpha, beta, eta = 5 * dx / 12, 2 * dx / 3, dx / 12
    s += alpha * y[-1] + beta * y[-2] - eta * y[-3]
    sa += abs(alpha * y[-1]) + abs(beta * y[-2]) + abs(eta * y[-3])
    return s, sa


def sample_rows(info, num):
    rows = []
    eps = EPS[num.kind]
    T = num.t
    for pid in SAMPLE_PROBLEMS:
        pi = info[pid]
        prob = pi["prob"]
        fam, p = prob["family"], prob["params"]
        a, b = pi["a"], pi["b"]
        for rule in ("trapezoid", "simpson", "trapezoid_x"):
            for n in UNEVEN_N if rule == "trapezoid_x" else SAMPLE_N:
                dyadic = ((n - 1) & (n - 2)) == 0 and (float(a), float(b)) == (0.0, 1.0)
                if rule == "trapezoid_x":
                    xs = [
                        T(a) + (T(b) - T(a)) * (T(i) / T(n - 1)) * (T(i) / T(n - 1))
                        for i in range(n)
                    ]
                    xs[-1] = T(b)
                    dx = None
                else:
                    dx = (T(b) - T(a)) / T(n - 1)
                    xs = [T(a) + T(i) * dx for i in range(n)]
                ys = [num.f(fam, float(x), p) for x in xs]
                ym = [mpf(v) for v in ys]
                xm = [mpf_of(v) for v in xs]
                if rule == "simpson":
                    o, sa = simpson_exact(ym, mpf_of(dx))
                    x = scipy.integrate.simpson(np.array(ys, dtype=float), dx=float(dx))
                    exact_poly = dyadic and (
                        pid == "power.k1" or (pid == "power.k3" and n % 2 == 1)
                    )
                elif rule == "trapezoid":
                    d = mpf_of(dx)
                    o = mpmath.fsum(d * (ym[i] + ym[i + 1]) / 2 for i in range(n - 1))
                    sa = mpmath.fsum(
                        abs(d) * (abs(ym[i]) + abs(ym[i + 1])) / 2 for i in range(n - 1)
                    )
                    x = scipy.integrate.trapezoid(np.array(ys, dtype=float), dx=float(dx))
                    exact_poly = dyadic and pid == "power.k1"
                else:
                    o = mpmath.fsum(
                        (xm[i + 1] - xm[i]) * (ym[i] + ym[i + 1]) / 2 for i in range(n - 1)
                    )
                    sa = mpmath.fsum(
                        abs(xm[i + 1] - xm[i]) * (abs(ym[i]) + abs(ym[i + 1])) / 2
                        for i in range(n - 1)
                    )
                    x = scipy.integrate.trapezoid(
                        np.array(ys, dtype=float), x=np.array([float(v) for v in xs], dtype=float)
                    )
                    exact_poly = dyadic and pid == "power.k1"
                tol = (2 * n + 8) * eps * sa
                if exact_poly and abs(o - pi["o"]) > tol:
                    raise RuntimeError(f"{pid} {rule} {n}: the rule is not exact for the data")
                rows.append(
                    [
                        rule,
                        pid,
                        str(n),
                        "-" if dx is None else fmt(dx),
                        "-" if dx is not None else ",".join(fmt(v) for v in xs),
                        ",".join(fmt(v) for v in ys),
                        fmt(nearest(o, "f64")),
                        mpmath.nstr(o, 30),
                        fmt(x),
                        fmt(float(tol) * 1.01 + 2.0**-1074),
                        "1" if exact_poly else "0",
                    ]
                )
    return rows, []


# ---- sequences --------------------------------------------------------------------------------


def sequences():
    """(id, term function k -> mpf term of index k >= 1 as a float of the type, count, limit)."""
    return [
        ("alternating_harmonic", lambda k: (-1) ** (k + 1) / mpf(k), 20, mpmath.log(2)),
        ("leibniz", lambda k: (-1) ** (k + 1) / mpf(2 * k - 1), 16, mpmath.pi / 4),
        ("alternating_squares", lambda k: (-1) ** (k + 1) / mpf(k * k), 20, mpmath.pi**2 / 12),
        ("geometric_m0.9", lambda k: mpf(-0.9) ** (k - 1), 12, 1 / (1 - mpf(-0.9))),
        ("geometric_0.5", lambda k: mpf(0.5) ** (k - 1), 10, mpf(2)),
        ("exp_m1", lambda k: (-1) ** (k - 1) / mpmath.factorial(k - 1), 12, mpmath.exp(-1)),
        (
            "alternating_sqrt",
            lambda k: (-1) ** (k + 1) / mpmath.sqrt(k),
            24,
            (1 - mpmath.sqrt(2)) * mpmath.zeta(mpf(1) / 2),
        ),
    ]


def sequence_rows(num):
    rows = []
    eps = EPS[num.kind]
    T = num.t
    for sid, term, count, limit in sequences():
        s = T(0)
        terms = []
        for k in range(1, count + 1):
            s = s + T(nearest(term(k), num.kind))
            terms.append(s)
        mp_terms = [mpf_of(v) for v in terms]
        table = mpmath.shanks(mp_terms)
        last = table[-1]
        # mpmath leaves out column 0 (the sequence): the odd 0-based columns hold the extrapolants.
        x = last[-1] if len(last) % 2 == 0 else last[-2]
        big = max(abs(v) for v in mp_terms)
        # sqrt(eps) part: room for the float epsilon table of dqelg (it is not measured here).
        tol = 10 * abs(x - limit) + 1000 * eps * big + mpmath.sqrt(eps) * big
        rows.append(
            [
                sid,
                ",".join(fmt(v) for v in terms),
                fmt(nearest(limit, "f64")),
                mpmath.nstr(limit, 30),
                fmt(nearest(x, "f64")),
                fmt(float(tol)),
            ]
        )
    return rows, []


# ---- output -----------------------------------------------------------------------------------


def write(path, versions, what, columns, rows, rules, notes):
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(f"# generator: tools/oracle/gen_fixtures.py {GENERATOR_VERSION}; {versions}\n")
        fh.write(f"# file: {what}; {len(rows)} rows\n")
        fh.writelines(f"# {r}\n" for r in rules)
        fh.writelines(f"# note: {note}\n" for note in notes)
        fh.write("\t".join(columns) + "\n")
        for r in rows:
            if len(r) != len(columns):
                raise RuntimeError(f"{path}: bad row {r}")
            fh.write("\t".join(r) + "\n")
    print(f"{path}: {len(rows)} rows")
    return path, len(rows)


def sha256(path):
    with open(path, "rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--quadpack", default=None)
    ap.add_argument("--date", required=True)
    ap.add_argument("--out", default="tests/fixtures")
    ap.add_argument("--tables", default="src/generated/tables.rs")
    args = ap.parse_args()
    here = os.path.dirname(os.path.abspath(__file__))
    root = os.path.abspath(os.path.join(here, "..", ".."))
    tables, tnotes = R.all_tables(args.quadpack)
    qp = []
    if args.quadpack:
        for n in R.KRONROD_GAUSS:
            name = R.QUADPACK_FILE[n]
            qp.append(f"{name} sha256 {sha256(os.path.join(args.quadpack, name))}")
    head = [
        (
            f"Generated by tools/oracle/gen_fixtures.py {GENERATOR_VERSION} (tools/oracle/rules.py) on "
            f"{args.date}; mpmath {mpmath.__version__} at {R.DPS} digits."
        ),
        "Gauss-Legendre orders: " + ", ".join(str(n) for n in R.GL_ORDERS) + ".",
        "Gauss-Kronrod pairs: 7-15, 10-21, 15-31, 20-41, 25-51, 30-61 (the pairs of QUADPACK).",
    ]
    head += [n[0].upper() + n[1:] + "." for n in tnotes]
    head += [f"QUADPACK file {q}." for q in qp]
    R.write_rust(args.tables, tables, head)
    mpmath.mp.dps = DPS
    versions = (
        f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; numpy {np.__version__}; "
        f"scipy {scipy.__version__}; date {args.date}; {DPS} digits"
    )
    files = []
    for kind in ("f64", "f32"):
        num = Num(kind)
        sfx = "" if kind == "f64" else "_f32"
        prows, info = problem_rows(num)
        files.append(
            write(
                os.path.join(args.out, f"problems{sfx}.tsv"),
                versions,
                f"{kind} problem catalog",
                PCOLS,
                prows,
                PROBLEM_RULES,
                [],
            )
        )
        rrows, rnotes = rule_rows(tables, info, num)
        files.append(
            write(
                os.path.join(args.out, f"rules{sfx}.tsv"),
                versions,
                f"{kind} fixed rules",
                RCOLS,
                rrows,
                RULE_RULES,
                rnotes + tnotes,
            )
        )
        crows, cnotes = case_rows(info, num)
        files.append(
            write(
                os.path.join(args.out, f"cases{sfx}.tsv"),
                versions,
                f"{kind} adaptive routines",
                CCOLS,
                crows,
                CASE_RULES,
                cnotes,
            )
        )
        srows, snotes = sample_rows(info, num)
        files.append(
            write(
                os.path.join(args.out, f"samples{sfx}.tsv"),
                versions,
                f"{kind} sampled-data rules",
                SCOLS,
                srows,
                SAMPLE_RULES,
                snotes,
            )
        )
        qrows, qnotes = sequence_rows(num)
        files.append(
            write(
                os.path.join(args.out, f"sequences{sfx}.tsv"),
                versions,
                f"{kind} sequences for the epsilon algorithm",
                QCOLS,
                qrows,
                SEQ_RULES,
                qnotes,
            )
        )
    tracked = (
        files
        + [(args.tables, 0)]
        + [(os.path.join(here, n), 0) for n in ("problems.py", "rules.py", "gen_fixtures.py")]
    )
    with open(os.path.join(args.out, "MANIFEST"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write(
            "# sha256 of each fixture file, of the generated tables and of the generator sources; "
            "rows = data rows (0 for a source file). Written by tools/oracle/gen_fixtures.py; "
            "checked by tools/check_fixtures.py.\n"
        )
        for path, n in tracked:
            fh.write(f"{sha256(path)}  {n}  {os.path.relpath(os.path.abspath(path), root)}\n")


if __name__ == "__main__":
    main()
