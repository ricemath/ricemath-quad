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
    {NULL, NULL, 0}};

void R_init_ricemathquad(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
