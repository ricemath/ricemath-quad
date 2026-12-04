/*
 * Return code: 0 on success, otherwise kind + 256 * (position + 1).
 * Position is zero-based among all arguments except detail; ctx and out count.
 * With no named argument, the code is the kind alone. Error kinds:
 * 0 success; 2 non-finite callback value; 3 invalid input;
 * 5 null pointer; 6 caught Rust panic; 7 unknown error. Kinds 1 and 4 are unused.
 * rm_quad_integral.status: 0 converged; 1 subdivision limit; 2 roundoff;
 * 3 bad integrand; 4 no convergence; 5 divergent; 6 evaluation limit;
 * 7 unknown. Statuses 1 through 5 are the QUADPACK ier codes.
 * Code 0 writes *out, including the best value when integral.status is nonzero.
 * Every other return code leaves *out unchanged. When detail is non-null, it
 * is written for every code: status is the return code, kind 2 supplies x and
 * value, and kind 3 supplies a NUL-terminated reason (at most 95 bytes).
 * Otherwise x and value are NaN and reason is zeroed.
 * A null f, options, out, or array with n > 0 returns kind 5 with its position.
 * ctx and detail may be null. Null points with npoints > 0 returns kind 5
 * with its position; empty points may be null.
 * The first null in argument order wins. Non-finite callback values name f.
 * C checks name pair, limit, or n (empty epsilon terms); core invalid input,
 * panic and unknown errors have no name. rm_quad_error_kind extracts code & 255;
 * rm_quad_error_kind_name names that kind. rm_quad_code_name takes a kind.
 * Arrays with n == 0 may be null. Workspace limit is 50, 200 or 1000.
 * Non-null inputs must be aligned, initialized and readable; outputs must be
 * aligned, writable, exclusively accessible and disjoint from inputs and each
 * other. Arrays span n elements in one allocation and stay valid for the call.
 * Callbacks must accept ctx and all samples, preserve inputs and outputs,
 * and must not unwind or longjmp out of the library.
 * Error codes carry no reason, x or value; those remain in detail.
 * There is no error state; a code can be decoded on any thread.
 * There is no global state; calls on separate data can run at the same time.
 * Returned strings are static, NUL-terminated and must not be freed.
 */
#ifndef RICEMATH_QUAD_H
#define RICEMATH_QUAD_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define RM_QUAD_OK 0
#define RM_QUAD_NON_FINITE_VALUE 2
#define RM_QUAD_INVALID_INPUT 3
#define RM_QUAD_NULL_POINTER 5
#define RM_QUAD_PANIC 6
#define RM_QUAD_UNKNOWN_ERROR 7
#define RM_QUAD_STATUS_CONVERGED 0
#define RM_QUAD_STATUS_SUBDIVISION_LIMIT 1
#define RM_QUAD_STATUS_ROUNDOFF 2
#define RM_QUAD_STATUS_BAD_INTEGRAND 3
#define RM_QUAD_STATUS_NO_CONVERGENCE 4
#define RM_QUAD_STATUS_DIVERGENT 5
#define RM_QUAD_STATUS_EVALUATION_LIMIT 6
#define RM_QUAD_STATUS_UNKNOWN 7
#define RM_QUAD_PAIR_GK15 1
#define RM_QUAD_PAIR_GK21 2
#define RM_QUAD_PAIR_GK31 3
#define RM_QUAD_PAIR_GK41 4
#define RM_QUAD_PAIR_GK51 5
#define RM_QUAD_PAIR_GK61 6

typedef double (*rm_quad_fn)(double x, void *ctx);
typedef float (*rm_quad_fn_f32)(float x, void *ctx);

typedef struct rm_quad_options {
    double epsabs;
    double epsrel;
    uint32_t max_evaluations;
} rm_quad_options;
typedef struct rm_quad_integral {
    double value;
    double abserr;
    uint32_t evaluations;
    uint32_t steps;
    int32_t status;
} rm_quad_integral;
typedef struct rm_quad_rule {
    double result;
    double abserr;
    double resabs;
    double resasc;
    uint32_t evaluations;
} rm_quad_rule;
typedef struct rm_quad_extrapolation {
    double value;
    double abserr;
} rm_quad_extrapolation;
typedef struct rm_quad_error {
    int32_t status;
    double x;
    double value;
    char reason[96];
} rm_quad_error;

typedef struct rm_quad_options_f32 {
    float epsabs;
    float epsrel;
    uint32_t max_evaluations;
} rm_quad_options_f32;
typedef struct rm_quad_integral_f32 {
    float value;
    float abserr;
    uint32_t evaluations;
    uint32_t steps;
    int32_t status;
} rm_quad_integral_f32;
typedef struct rm_quad_rule_f32 {
    float result;
    float abserr;
    float resabs;
    float resasc;
    uint32_t evaluations;
} rm_quad_rule_f32;
typedef struct rm_quad_extrapolation_f32 {
    float value;
    float abserr;
} rm_quad_extrapolation_f32;
typedef struct rm_quad_error_f32 {
    int32_t status;
    float x;
    float value;
    char reason[96];
} rm_quad_error_f32;

/* Default tolerances and budget. Returns 0, 5, 6 or 7. */
int32_t rm_quad_options_default(rm_quad_options *out);

/* Gauss-Legendre; tables from tools/oracle/rules.py. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_gauss_legendre(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t n, double *out, rm_quad_error *detail);

/* Gauss-Kronrod; dqk15.f, dqk21.f, dqk31.f, dqk41.f, dqk51.f, dqk61.f.
 * Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_gauss_kronrod(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t pair, rm_quad_rule *out, rm_quad_error *detail);

/* QAG adaptive bisection; dqag.f, dqage.f, dqpsrt.f. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qag(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t pair, uint32_t limit, const rm_quad_options *options,
    rm_quad_integral *out, rm_quad_error *detail);

/* QAGS extrapolation; dqags.f, dqagse.f, dqpsrt.f, dqelg.f.
 * Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qags(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t limit, const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error *detail);

/* QAGI infinite ranges; dqagi.f, dqagie.f, dqk15i.f. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qagi(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t limit, const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error *detail);

/* QAGP break points; dqagpe.f, dqk21.f, dqpsrt.f, dqelg.f. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qagp(rm_quad_fn f, void *ctx, double a, double b,
    const double *points, size_t npoints, uint32_t limit,
    const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error *detail);

/* Tanh-sinh finite-range double exponential rule. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_tanh_sinh(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error *detail);

/* Exp-sinh half-infinite double exponential rule. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_exp_sinh(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error *detail);

/* Sinh-sinh whole-line double exponential rule. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_sinh_sinh(rm_quad_fn f, void *ctx, const rm_quad_options *options,
    rm_quad_integral *out, rm_quad_error *detail);

/* Romberg trapezoid/Richardson extrapolation. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_romberg(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error *detail);

/* Adaptive Simpson rules with reused samples. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_adaptive_simpson(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error *detail);

/* Equally spaced trapezoid rule. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_trapezoid(const double *y, size_t n, double dx,
    double *out, rm_quad_error *detail);

/* Trapezoid rule with supplied coordinates. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_trapezoid_x(const double *x, const double *y, size_t n,
    double *out, rm_quad_error *detail);

/* Sampled Simpson rule with scipy 1.16.3 even-count correction.
 * Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_simpson(const double *y, size_t n, double dx,
    double *out, rm_quad_error *detail);

/* Wynn epsilon extrapolation; QUADPACK dqelg. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_epsilon_limit(const double *terms, size_t n,
    rm_quad_extrapolation *out, rm_quad_error *detail);

/* Float default tolerances and budget. Returns 0, 5, 6 or 7. */
int32_t rm_quad_options_default_f32(rm_quad_options_f32 *out);

/* Float Gauss-Legendre; tools/oracle/rules.py tables. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_gauss_legendre_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t n, float *out, rm_quad_error_f32 *detail);

/* Float Gauss-Kronrod; dqk15.f, dqk21.f, dqk31.f, dqk41.f, dqk51.f, dqk61.f.
 * Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_gauss_kronrod_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t pair, rm_quad_rule_f32 *out, rm_quad_error_f32 *detail);

/* Float QAG; dqag.f, dqage.f, dqpsrt.f. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qag_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t pair, uint32_t limit, const rm_quad_options_f32 *options,
    rm_quad_integral_f32 *out, rm_quad_error_f32 *detail);

/* Float QAGS; dqags.f, dqagse.f, dqpsrt.f, dqelg.f. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qags_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t limit, const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_f32 *detail);

/* Float QAGI; dqagi.f, dqagie.f, dqk15i.f. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qagi_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t limit, const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_f32 *detail);

/* QAGP break points; dqagpe.f, dqk21.f, dqpsrt.f, dqelg.f. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qagp_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const float *points, size_t npoints, uint32_t limit,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_f32 *detail);

/* Float tanh-sinh finite-range rule. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_tanh_sinh_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_f32 *detail);

/* Float exp-sinh half-infinite rule. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_exp_sinh_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_f32 *detail);

/* Float sinh-sinh whole-line rule. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_sinh_sinh_f32(rm_quad_fn_f32 f, void *ctx,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_f32 *detail);

/* Float Romberg trapezoid/Richardson extrapolation. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_romberg_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_f32 *detail);

/* Float adaptive Simpson rule with reused samples. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_adaptive_simpson_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_f32 *detail);

/* Float equally spaced trapezoid rule. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_trapezoid_f32(const float *y, size_t n, float dx,
    float *out, rm_quad_error_f32 *detail);

/* Float trapezoid rule with supplied coordinates. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_trapezoid_x_f32(const float *x, const float *y, size_t n,
    float *out, rm_quad_error_f32 *detail);

/* Float sampled Simpson rule with scipy 1.16.3 even-count correction.
 * Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_simpson_f32(const float *y, size_t n, float dx,
    float *out, rm_quad_error_f32 *detail);

/* Float Wynn epsilon extrapolation; QUADPACK dqelg. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_epsilon_limit_f32(const float *terms, size_t n,
    rm_quad_extrapolation_f32 *out, rm_quad_error_f32 *detail);

/* Supported Gauss-Legendre order count; returns a count, not a return code. */
uint32_t rm_quad_gauss_legendre_order_count(void);

/* Gauss-Legendre order at index; returns zero for an invalid index. */
uint32_t rm_quad_gauss_legendre_order(uint32_t index);

/* Kronrod point count; returns zero for an invalid pair key. */
uint32_t rm_quad_pair_points(uint32_t pair);

/* Static return-code name; unknown codes return "unknown". */
const char *rm_quad_code_name(int32_t code);
int32_t rm_quad_error_kind(int32_t code);
const char *rm_quad_error_kind_name(int32_t code);

/* Static integral-status name; unknown statuses return "unknown". */
const char *rm_quad_status_name(int32_t status);

/* Static core version string. */
const char *rm_quad_version(void);

#ifdef __cplusplus
}
#endif
#endif /* RICEMATH_QUAD_H */
