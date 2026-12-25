/* .Call wrappers of the ricemath-quad C library (capi/include/ricemath_quad.h). */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <string.h>

#include "ricemath_quad.h"

/* State of one call in progress: the R function and whether it failed. */
typedef struct callback_ctx {
    SEXP fn;
    int failed;
} callback_ctx;

typedef struct eval_job {
    SEXP call;
    SEXP value;
} eval_job;

static void eval_body(void *data)
{
    eval_job *job = (eval_job *)data;
    int err = 0;
    job->value = R_tryEvalSilent(job->call, R_GlobalEnv, &err);
    if (err) {
        job->value = R_NilValue;
    }
}

/* The R function must never unwind through the C library: every jump stops here. */
static double call_r(double x, void *ctx)
{
    callback_ctx *c = (callback_ctx *)ctx;
    if (c->failed) {
        return NAN;
    }
    SEXP arg = PROTECT(Rf_ScalarReal(x));
    eval_job job;
    job.call = PROTECT(Rf_lang2(c->fn, arg));
    job.value = R_NilValue;
    Rboolean ok = R_ToplevelExec(eval_body, &job);
    double out = NAN;
    if (ok && (TYPEOF(job.value) == REALSXP || TYPEOF(job.value) == INTSXP) &&
        XLENGTH(job.value) == 1) {
        out = Rf_asReal(job.value);
    } else {
        c->failed = 1;
    }
    UNPROTECT(2);
    return out;
}

/* Same as call_r for a point of n values: the R function gets one numeric vector. */
static double call_r_n(const double *x, size_t n, void *ctx)
{
    callback_ctx *c = (callback_ctx *)ctx;
    if (c->failed) {
        return NAN;
    }
    SEXP arg = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    memcpy(REAL(arg), x, n * sizeof(double));
    eval_job job;
    job.call = PROTECT(Rf_lang2(c->fn, arg));
    job.value = R_NilValue;
    Rboolean ok = R_ToplevelExec(eval_body, &job);
    double out = NAN;
    if (ok && (TYPEOF(job.value) == REALSXP || TYPEOF(job.value) == INTSXP) &&
        XLENGTH(job.value) == 1) {
        out = Rf_asReal(job.value);
    } else {
        c->failed = 1;
    }
    UNPROTECT(2);
    return out;
}

static SEXP named_list(const char **names, SEXP *values, int n)
{
    SEXP list = PROTECT(Rf_allocVector(VECSXP, n));
    SEXP nm = PROTECT(Rf_allocVector(STRSXP, n));
    for (int i = 0; i < n; i++) {
        SET_VECTOR_ELT(list, i, values[i]);
        SET_STRING_ELT(nm, i, Rf_mkChar(names[i]));
    }
    Rf_setAttrib(list, R_NamesSymbol, nm);
    UNPROTECT(2);
    return list;
}

/* A nonzero code becomes list(code, kind, reason, field, callback_failed). */
static SEXP error_value(int32_t code, const rm_quad_error_detail *d, int callback_failed)
{
    const char *names[] = {"code", "kind", "reason", "field", "callback_failed"};
    SEXP v[5];
    v[0] = PROTECT(Rf_ScalarInteger((int)code));
    v[1] = PROTECT(Rf_mkString(rm_quad_error_kind_name(code)));
    v[2] = PROTECT(Rf_mkString(d->reason));
    v[3] = PROTECT(Rf_mkString(d->field));
    v[4] = PROTECT(Rf_ScalarLogical(callback_failed));
    SEXP out = PROTECT(named_list(names, v, 5));
    Rf_setAttrib(out, R_ClassSymbol, Rf_mkString("rm_failure"));
    UNPROTECT(6);
    return out;
}

static SEXP integral_value(const rm_quad_integral *r)
{
    const char *names[] = {"value", "abserr", "evaluations", "steps", "status"};
    SEXP v[5];
    v[0] = PROTECT(Rf_ScalarReal(r->value));
    v[1] = PROTECT(Rf_ScalarReal(r->abserr));
    v[2] = PROTECT(Rf_ScalarReal((double)r->evaluations));
    v[3] = PROTECT(Rf_ScalarReal((double)r->steps));
    v[4] = PROTECT(Rf_mkString(rm_quad_status_name(r->status)));
    SEXP out = named_list(names, v, 5);
    UNPROTECT(5);
    return out;
}

/* options: numeric(3) = epsabs, epsrel, max_evaluations (checked in R). */
static rm_quad_options get_options(SEXP o)
{
    rm_quad_options opt;
    opt.epsabs = REAL(o)[0];
    opt.epsrel = REAL(o)[1];
    opt.max_evaluations = (uint32_t)REAL(o)[2];
    return opt;
}

SEXP C_options_default(void)
{
    rm_quad_options opt;
    int32_t code = rm_quad_options_default(&opt);
    if (code != 0) {
        Rf_error("options_default failed with code %d", (int)code);
    }
    SEXP out = PROTECT(Rf_allocVector(REALSXP, 3));
    REAL(out)[0] = opt.epsabs;
    REAL(out)[1] = opt.epsrel;
    REAL(out)[2] = (double)opt.max_evaluations;
    UNPROTECT(1);
    return out;
}

SEXP C_version(void)
{
    return Rf_mkString(rm_quad_version());
}

SEXP C_orders(void)
{
    uint32_t n = rm_quad_gauss_legendre_order_count();
    SEXP out = PROTECT(Rf_allocVector(REALSXP, n));
    for (uint32_t i = 0; i < n; i++) {
        REAL(out)[i] = (double)rm_quad_gauss_legendre_order(i);
    }
    UNPROTECT(1);
    return out;
}

/* method: 1 qag, 2 qags, 3 qagi, 4 qagp, 5 tanh_sinh, 6 exp_sinh, 7 sinh_sinh,
 * 8 romberg, 9 adaptive_simpson, 10 cauchy_pv, 11 cauchy_pv_infinite (the pole c is points[0]). R has checked the types of the arguments. */
SEXP C_integral(SEXP method, SEXP f, SEXP a, SEXP b, SEXP pair, SEXP limit, SEXP points,
                SEXP options)
{
    callback_ctx ctx;
    ctx.fn = f;
    ctx.failed = 0;
    rm_quad_error_detail detail;
    rm_quad_integral out;
    memset(&detail, 0, sizeof detail);
    memset(&out, 0, sizeof out);
    rm_quad_options opt = get_options(options);
    double lo = Rf_asReal(a), hi = Rf_asReal(b);
    uint32_t lim = (uint32_t)Rf_asInteger(limit);
    uint32_t pr = (uint32_t)Rf_asInteger(pair);
    int32_t code;
    switch (Rf_asInteger(method)) {
    case 1:
        code = rm_quad_qag(call_r, &ctx, lo, hi, pr, lim, &opt, &out, &detail);
        break;
    case 2:
        code = rm_quad_qags(call_r, &ctx, lo, hi, lim, &opt, &out, &detail);
        break;
    case 3:
        code = rm_quad_qagi(call_r, &ctx, lo, hi, lim, &opt, &out, &detail);
        break;
    case 4:
        code = rm_quad_qagp(call_r, &ctx, lo, hi, REAL(points), (size_t)XLENGTH(points), lim,
                            &opt, &out, &detail);
        break;
    case 5:
        code = rm_quad_tanh_sinh(call_r, &ctx, lo, hi, &opt, &out, &detail);
        break;
    case 6:
        code = rm_quad_exp_sinh(call_r, &ctx, lo, hi, &opt, &out, &detail);
        break;
    case 7:
        code = rm_quad_sinh_sinh(call_r, &ctx, &opt, &out, &detail);
        break;
    case 8:
        code = rm_quad_romberg(call_r, &ctx, lo, hi, &opt, &out, &detail);
        break;
    case 9:
        code = rm_quad_adaptive_simpson(call_r, &ctx, lo, hi, &opt, &out, &detail);
        break;
    case 10:
        code = rm_quad_cauchy_pv(call_r, &ctx, lo, hi, REAL(points)[0], lim, &opt, &out, &detail);
        break;
    case 11:
        code = rm_quad_cauchy_pv_infinite(call_r, &ctx, REAL(points)[0], lim, &opt, &out, &detail);
        break;
    default:
        Rf_error("unknown method");
    }
    if (code != 0) {
        return error_value(code, &detail, ctx.failed);
    }
    return integral_value(&out);
}

SEXP C_gauss_legendre(SEXP f, SEXP a, SEXP b, SEXP n)
{
    callback_ctx ctx;
    ctx.fn = f;
    ctx.failed = 0;
    rm_quad_error_detail detail;
    double out = 0.0;
    memset(&detail, 0, sizeof detail);
    int32_t code = rm_quad_gauss_legendre(call_r, &ctx, Rf_asReal(a), Rf_asReal(b),
                                          (uint32_t)Rf_asInteger(n), &out, &detail);
    return code != 0 ? error_value(code, &detail, ctx.failed) : Rf_ScalarReal(out);
}

SEXP C_gauss_kronrod(SEXP f, SEXP a, SEXP b, SEXP pair)
{
    callback_ctx ctx;
    ctx.fn = f;
    ctx.failed = 0;
    rm_quad_error_detail detail;
    rm_quad_rule out;
    memset(&detail, 0, sizeof detail);
    memset(&out, 0, sizeof out);
    int32_t code = rm_quad_gauss_kronrod(call_r, &ctx, Rf_asReal(a), Rf_asReal(b),
                                         (uint32_t)Rf_asInteger(pair), &out, &detail);
    if (code != 0) {
        return error_value(code, &detail, ctx.failed);
    }
    const char *names[] = {"result", "abserr", "resabs", "resasc", "evaluations"};
    SEXP v[5];
    v[0] = PROTECT(Rf_ScalarReal(out.result));
    v[1] = PROTECT(Rf_ScalarReal(out.abserr));
    v[2] = PROTECT(Rf_ScalarReal(out.resabs));
    v[3] = PROTECT(Rf_ScalarReal(out.resasc));
    v[4] = PROTECT(Rf_ScalarReal((double)out.evaluations));
    SEXP res = named_list(names, v, 5);
    UNPROTECT(5);
    return res;
}

/* kind: 1 trapezoid (dx), 2 trapezoid_x (x), 3 simpson (dx). */
SEXP C_sampled(SEXP kind, SEXP x, SEXP y, SEXP dx)
{
    rm_quad_error_detail detail;
    double out = 0.0;
    memset(&detail, 0, sizeof detail);
    size_t n = (size_t)XLENGTH(y);
    int32_t code;
    switch (Rf_asInteger(kind)) {
    case 1:
        code = rm_quad_trapezoid(REAL(y), n, Rf_asReal(dx), &out, &detail);
        break;
    case 2:
        code = rm_quad_trapezoid_x(REAL(x), REAL(y), n, &out, &detail);
        break;
    default:
        code = rm_quad_simpson(REAL(y), n, Rf_asReal(dx), &out, &detail);
        break;
    }
    return code != 0 ? error_value(code, &detail, 0) : Rf_ScalarReal(out);
}

SEXP C_epsilon_limit(SEXP terms)
{
    rm_quad_error_detail detail;
    rm_quad_extrapolation out;
    memset(&detail, 0, sizeof detail);
    memset(&out, 0, sizeof out);
    int32_t code = rm_quad_epsilon_limit(REAL(terms), (size_t)XLENGTH(terms), &out, &detail);
    if (code != 0) {
        return error_value(code, &detail, 0);
    }
    const char *names[] = {"value", "abserr"};
    SEXP v[2];
    v[0] = PROTECT(Rf_ScalarReal(out.value));
    v[1] = PROTECT(Rf_ScalarReal(out.abserr));
    SEXP res = named_list(names, v, 2);
    UNPROTECT(2);
    return res;
}

/* routine: 0 ooura_sin, 1 ooura_cos (a and b unused), 2 filon_sin, 3 filon_cos. */
SEXP C_oscillating(SEXP routine, SEXP f, SEXP a, SEXP b, SEXP omega, SEXP options)
{
    callback_ctx ctx;
    ctx.fn = f;
    ctx.failed = 0;
    rm_quad_error_detail detail;
    rm_quad_integral out;
    memset(&detail, 0, sizeof detail);
    memset(&out, 0, sizeof out);
    rm_quad_options opt = get_options(options);
    double lo = Rf_asReal(a), hi = Rf_asReal(b), w = Rf_asReal(omega);
    int32_t code;
    switch (Rf_asInteger(routine)) {
    case 0:
        code = rm_quad_ooura_sin(call_r, &ctx, w, &opt, &out, &detail);
        break;
    case 1:
        code = rm_quad_ooura_cos(call_r, &ctx, w, &opt, &out, &detail);
        break;
    case 2:
        code = rm_quad_filon_sin(call_r, &ctx, lo, hi, w, &opt, &out, &detail);
        break;
    default:
        code = rm_quad_filon_cos(call_r, &ctx, lo, hi, w, &opt, &out, &detail);
        break;
    }
    return code != 0 ? error_value(code, &detail, ctx.failed) : integral_value(&out);
}

SEXP C_cubature(SEXP f, SEXP lower, SEXP upper, SEXP limit, SEXP options)
{
    callback_ctx ctx;
    ctx.fn = f;
    ctx.failed = 0;
    rm_quad_error_detail detail;
    rm_quad_integral out;
    memset(&detail, 0, sizeof detail);
    memset(&out, 0, sizeof out);
    rm_quad_options opt = get_options(options);
    int32_t code = rm_quad_cubature(call_r_n, &ctx, (uint32_t)XLENGTH(lower), REAL(lower),
                                    REAL(upper), (uint32_t)Rf_asInteger(limit), &opt, &out,
                                    &detail);
    return code != 0 ? error_value(code, &detail, ctx.failed) : integral_value(&out);
}

/* routine: 0 triangle_sym2, 1 tetrahedron_sym2, 2 triangle_gauss, 3 tetrahedron_gauss.
 * vertices holds the corners one after the other (R has checked the length). */
SEXP C_simplex(SEXP routine, SEXP f, SEXP vertices, SEXP order)
{
    callback_ctx ctx;
    ctx.fn = f;
    ctx.failed = 0;
    rm_quad_error_detail detail;
    double out = 0.0;
    memset(&detail, 0, sizeof detail);
    const double *v = REAL(vertices);
    uint32_t ord = (uint32_t)Rf_asInteger(order);
    int32_t code;
    switch (Rf_asInteger(routine)) {
    case 0:
        code = rm_quad_triangle_sym2(call_r_n, &ctx, v, &out, &detail);
        break;
    case 1:
        code = rm_quad_tetrahedron_sym2(call_r_n, &ctx, v, &out, &detail);
        break;
    case 2:
        code = rm_quad_triangle_gauss(call_r_n, &ctx, v, ord, &out, &detail);
        break;
    default:
        code = rm_quad_tetrahedron_gauss(call_r_n, &ctx, v, ord, &out, &detail);
        break;
    }
    return code != 0 ? error_value(code, &detail, ctx.failed) : Rf_ScalarReal(out);
}

static SEXP uncertain_value(const rm_quad_uncertain *u)
{
    const char *names[] = {"value", "uncertainty"};
    SEXP v[2];
    v[0] = PROTECT(Rf_ScalarReal(u->value));
    v[1] = PROTECT(Rf_ScalarReal(u->uncertainty));
    SEXP res = named_list(names, v, 2);
    UNPROTECT(2);
    return res;
}

/* Functions of measured data. op: 0 weights_trapezoid_x, 1 cumulative_trapezoid_x,
 * 2 cumulative_trapezoid, 3 weights_simpson_x, 4 cumulative_simpson_x, 5 weights_between,
 * 6 simpson_x, 7 trapezoid_x_u, 8 simpson_x_u, 9 integral_u_cov, 10 integral_u_with_common,
 * 11 trapezoid_xy_u, 12 peak_area_with_baseline. a to d are the arrays, n the length,
 * s the numbers (s0, s1) and i the counts (i0, i1, i2). R has checked the lengths. */
SEXP C_sampled_ext(SEXP op, SEXP a, SEXP b, SEXP c, SEXP d, SEXP s, SEXP i)
{
    rm_quad_error_detail detail;
    memset(&detail, 0, sizeof detail);
    const double *pa = REAL(a), *pb = REAL(b), *pc = REAL(c), *pd = REAL(d);
    const double *sv = REAL(s);
    const int *iv = INTEGER(i);
    int o = Rf_asInteger(op);
    size_t n = (size_t)XLENGTH(a); /* the first array sets the length */
    int32_t code = 0;
    if (o <= 5) {
        SEXP out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
        double *buf = REAL(out);
        switch (o) {
        case 0: code = rm_quad_weights_trapezoid_x(pa, n, buf, &detail); break;
        case 1: code = rm_quad_cumulative_trapezoid_x(pa, pb, n, buf, &detail); break;
        case 2: code = rm_quad_cumulative_trapezoid(pa, n, sv[0], buf, &detail); break;
        case 3: code = rm_quad_weights_simpson_x(pa, n, buf, &detail); break;
        case 4: code = rm_quad_cumulative_simpson_x(pa, pb, n, buf, &detail); break;
        default: code = rm_quad_weights_between(pa, n, sv[0], sv[1], buf, &detail); break;
        }
        SEXP res = code != 0 ? error_value(code, &detail, 0) : out;
        UNPROTECT(1);
        return res;
    }
    if (o == 6) {
        double out = 0.0;
        code = rm_quad_simpson_x(pa, pb, n, &out, &detail);
        return code != 0 ? error_value(code, &detail, 0) : Rf_ScalarReal(out);
    }
    rm_quad_uncertain u;
    memset(&u, 0, sizeof u);
    switch (o) {
    case 7: code = rm_quad_trapezoid_x_u(pa, pb, pc, n, &u, &detail); break;
    case 8: {
        double *work = (double *)R_alloc(n ? n : 1, sizeof(double));
        code = rm_quad_simpson_x_u(pa, pb, pc, n, work, &u, &detail);
        break;
    }
    case 9: code = rm_quad_integral_u_cov(pa, pb, pc, n, &u, &detail); break;
    case 10: code = rm_quad_integral_u_with_common(pa, pb, pc, n, sv[0], &u, &detail); break;
    case 11: code = rm_quad_trapezoid_xy_u(pa, pb, pc, pd, n, &u, &detail); break;
    default:
        code = rm_quad_peak_area_with_baseline(pa, pb, pc, n, (size_t)iv[0], (size_t)iv[1],
                                               (size_t)iv[2], &u, &detail);
        break;
    }
    return code != 0 ? error_value(code, &detail, 0) : uncertain_value(&u);
}

/* The R names get the prefix C_ from useDynLib(.fixes = "C_"). */
static const R_CallMethodDef call_methods[] = {
    {"options_default", (DL_FUNC)&C_options_default, 0},
    {"version", (DL_FUNC)&C_version, 0},
    {"orders", (DL_FUNC)&C_orders, 0},
    {"integral", (DL_FUNC)&C_integral, 8},
    {"gauss_legendre", (DL_FUNC)&C_gauss_legendre, 4},
    {"gauss_kronrod", (DL_FUNC)&C_gauss_kronrod, 4},
    {"sampled", (DL_FUNC)&C_sampled, 4},
    {"epsilon_limit", (DL_FUNC)&C_epsilon_limit, 1},
    {"oscillating", (DL_FUNC)&C_oscillating, 6},
    {"cubature", (DL_FUNC)&C_cubature, 5},
    {"simplex", (DL_FUNC)&C_simplex, 4},
    {"sampled_ext", (DL_FUNC)&C_sampled_ext, 7},
    {NULL, NULL, 0}};

void R_init_ricemathquad(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
