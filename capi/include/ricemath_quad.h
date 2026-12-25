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
 * Every other return code leaves *out unchanged.
 * The last argument, detail, may be null; otherwise it is written for every
 * outcome, with all fields zero on success. Use one struct per call in progress.
 * Detail must not overlap any other argument; overlap is not checked.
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

#define RM_QUAD_DETAIL_EXPECTED 1u
#define RM_QUAD_DETAIL_FOUND 2u
#define RM_QUAD_DETAIL_INDEX 4u
#define RM_QUAD_DETAIL_EXPECTED_VALUE 8u
#define RM_QUAD_DETAIL_FOUND_VALUE 16u

typedef struct rm_quad_error_detail {
    int32_t code;
    uint32_t set;
    uint64_t expected;
    uint64_t found;
    uint64_t index;
    double expected_value;
    double found_value;
    char field[32];
    char reason[128];
} rm_quad_error_detail;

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
typedef struct rm_quad_uncertain {
    double value;
    double uncertainty;
} rm_quad_uncertain;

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
typedef struct rm_quad_uncertain_f32 {
    float value;
    float uncertainty;
} rm_quad_uncertain_f32;

/* Default tolerances and budget. Returns 0, 5, 6 or 7. */
int32_t rm_quad_options_default(rm_quad_options *out);

/* Gauss-Legendre; tables from tools/oracle/rules.py. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_gauss_legendre(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t n, double *out, rm_quad_error_detail *detail);

/* Gauss-Kronrod; dqk15.f, dqk21.f, dqk31.f, dqk41.f, dqk51.f, dqk61.f.
 * Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_gauss_kronrod(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t pair, rm_quad_rule *out, rm_quad_error_detail *detail);

/* QAG adaptive bisection; dqag.f, dqage.f, dqpsrt.f. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qag(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t pair, uint32_t limit, const rm_quad_options *options,
    rm_quad_integral *out, rm_quad_error_detail *detail);

/* QAGS extrapolation; dqags.f, dqagse.f, dqpsrt.f, dqelg.f.
 * Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qags(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t limit, const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);

/* QAGI infinite ranges; dqagi.f, dqagie.f, dqk15i.f. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qagi(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t limit, const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);

/* Cauchy principal value of f(x)/(x - c) over [a, b], c inside; f excludes the 1/(x - c) factor. */
int32_t rm_quad_cauchy_pv(rm_quad_fn f, void *ctx, double a, double b, double c,
    uint32_t limit, const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);

/* Cauchy principal value of f(x)/(x - c) over the whole line. */
int32_t rm_quad_cauchy_pv_infinite(rm_quad_fn f, void *ctx, double c,
    uint32_t limit, const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);

/* QAGP break points; dqagpe.f, dqk21.f, dqpsrt.f, dqelg.f. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qagp(rm_quad_fn f, void *ctx, double a, double b,
    const double *points, size_t npoints, uint32_t limit,
    const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);

/* Tanh-sinh finite-range double exponential rule. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_tanh_sinh(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

/* Exp-sinh half-infinite double exponential rule. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_exp_sinh(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

/* Sinh-sinh whole-line double exponential rule. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_sinh_sinh(rm_quad_fn f, void *ctx, const rm_quad_options *options,
    rm_quad_integral *out, rm_quad_error_detail *detail);

/* Romberg trapezoid/Richardson extrapolation. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_romberg(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

/* Adaptive Simpson rules with reused samples. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_adaptive_simpson(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

/* Equally spaced trapezoid rule. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_trapezoid(const double *y, size_t n, double dx,
    double *out, rm_quad_error_detail *detail);

/* Trapezoid rule with supplied coordinates. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_trapezoid_x(const double *x, const double *y, size_t n,
    double *out, rm_quad_error_detail *detail);

/* Sampled Simpson rule with scipy 1.16.3 even-count correction.
 * Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_simpson(const double *y, size_t n, double dx,
    double *out, rm_quad_error_detail *detail);

/* Trapezoid weights for coordinates x; buf holds n values. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_weights_trapezoid_x(const double *x, size_t n, double *buf, rm_quad_error_detail *detail);

/* Running trapezoid integral; buf holds n values. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_cumulative_trapezoid_x(const double *x, const double *y, size_t n, double *buf, rm_quad_error_detail *detail);

/* Running trapezoid integral, equal spacing dx; buf holds n values. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_cumulative_trapezoid(const double *y, size_t n, double dx, double *buf, rm_quad_error_detail *detail);

/* Simpson weights for coordinates x; buf holds n values. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_weights_simpson_x(const double *x, size_t n, double *buf, rm_quad_error_detail *detail);

/* Running Simpson integral; buf holds n values. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_cumulative_simpson_x(const double *x, const double *y, size_t n, double *buf, rm_quad_error_detail *detail);

/* Weights for the area between limits a and b_; buf holds n values. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_weights_between(const double *x, size_t n, double a, double b_, double *buf, rm_quad_error_detail *detail);

/* Simpson rule with supplied coordinates. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_simpson_x(const double *x, const double *y, size_t n,
    double *out, rm_quad_error_detail *detail);

/* Trapezoid integral and its uncertainty. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_trapezoid_x_u(const double *x, const double *y, const double *u_y, size_t n, rm_quad_uncertain *out, rm_quad_error_detail *detail);

/* Simpson integral and its uncertainty; work holds n values. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_simpson_x_u(const double *x, const double *y, const double *u_y, size_t n, double *work, rm_quad_uncertain *out, rm_quad_error_detail *detail);

/* Weighted integral; cov is n*n values, row by row. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_integral_u_cov(const double *weights, const double *y, const double *cov, size_t n, rm_quad_uncertain *out, rm_quad_error_detail *detail);

/* Weighted integral with a common uncertainty. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_integral_u_with_common(const double *weights, const double *y, const double *u_y, size_t n, double u_common, rm_quad_uncertain *out, rm_quad_error_detail *detail);

/* Trapezoid integral, uncertain x and y. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_trapezoid_xy_u(const double *x, const double *u_x, const double *y, const double *u_y, size_t n, rm_quad_uncertain *out, rm_quad_error_detail *detail);

/* Peak area over a baseline. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_peak_area_with_baseline(const double *x, const double *y, const double *u_y, size_t n, size_t i_start, size_t i_end, size_t n_base, rm_quad_uncertain *out, rm_quad_error_detail *detail);

/* Wynn epsilon extrapolation; QUADPACK dqelg. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_epsilon_limit(const double *terms, size_t n,
    rm_quad_extrapolation *out, rm_quad_error_detail *detail);

/* Float default tolerances and budget. Returns 0, 5, 6 or 7. */
int32_t rm_quad_options_default_f32(rm_quad_options_f32 *out);

/* Float Gauss-Legendre; tools/oracle/rules.py tables. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_gauss_legendre_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t n, float *out, rm_quad_error_detail *detail);

/* Float Gauss-Kronrod; dqk15.f, dqk21.f, dqk31.f, dqk41.f, dqk51.f, dqk61.f.
 * Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_gauss_kronrod_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t pair, rm_quad_rule_f32 *out, rm_quad_error_detail *detail);

/* Float QAG; dqag.f, dqage.f, dqpsrt.f. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qag_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t pair, uint32_t limit, const rm_quad_options_f32 *options,
    rm_quad_integral_f32 *out, rm_quad_error_detail *detail);

/* Float QAGS; dqags.f, dqagse.f, dqpsrt.f, dqelg.f. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qags_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t limit, const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

/* Float QAGI; dqagi.f, dqagie.f, dqk15i.f. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qagi_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t limit, const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

/* Cauchy principal value of f(x)/(x - c) over [a, b], c inside; f excludes the 1/(x - c) factor. */
int32_t rm_quad_cauchy_pv_f32(rm_quad_fn_f32 f, void *ctx, float a, float b, float c,
    uint32_t limit, const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

/* Cauchy principal value of f(x)/(x - c) over the whole line. */
int32_t rm_quad_cauchy_pv_infinite_f32(rm_quad_fn_f32 f, void *ctx, float c,
    uint32_t limit, const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

/* QAGP break points; dqagpe.f, dqk21.f, dqpsrt.f, dqelg.f. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_qagp_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const float *points, size_t npoints, uint32_t limit,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

/* Float tanh-sinh finite-range rule. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_tanh_sinh_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

/* Float exp-sinh half-infinite rule. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_exp_sinh_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

/* Float sinh-sinh whole-line rule. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_sinh_sinh_f32(rm_quad_fn_f32 f, void *ctx,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

/* Float Romberg trapezoid/Richardson extrapolation. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_romberg_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

/* Float adaptive Simpson rule with reused samples. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_adaptive_simpson_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

/* Float equally spaced trapezoid rule. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_trapezoid_f32(const float *y, size_t n, float dx,
    float *out, rm_quad_error_detail *detail);

/* Float trapezoid rule with supplied coordinates. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_trapezoid_x_f32(const float *x, const float *y, size_t n,
    float *out, rm_quad_error_detail *detail);

/* Float sampled Simpson rule with scipy 1.16.3 even-count correction.
 * Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_simpson_f32(const float *y, size_t n, float dx,
    float *out, rm_quad_error_detail *detail);

/* Float: Trapezoid weights for coordinates x; buf holds n values. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_weights_trapezoid_x_f32(const float *x, size_t n, float *buf, rm_quad_error_detail *detail);

/* Float: Running trapezoid integral; buf holds n values. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_cumulative_trapezoid_x_f32(const float *x, const float *y, size_t n, float *buf, rm_quad_error_detail *detail);

/* Float: Running trapezoid integral, equal spacing dx; buf holds n values. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_cumulative_trapezoid_f32(const float *y, size_t n, float dx, float *buf, rm_quad_error_detail *detail);

/* Float: Simpson weights for coordinates x; buf holds n values. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_weights_simpson_x_f32(const float *x, size_t n, float *buf, rm_quad_error_detail *detail);

/* Float: Running Simpson integral; buf holds n values. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_cumulative_simpson_x_f32(const float *x, const float *y, size_t n, float *buf, rm_quad_error_detail *detail);

/* Float: Weights for the area between limits a and b_; buf holds n values. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_weights_between_f32(const float *x, size_t n, float a, float b_, float *buf, rm_quad_error_detail *detail);

/* Float: Simpson rule with supplied coordinates. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_simpson_x_f32(const float *x, const float *y, size_t n,
    float *out, rm_quad_error_detail *detail);

/* Float: Trapezoid integral and its uncertainty. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_trapezoid_x_u_f32(const float *x, const float *y, const float *u_y, size_t n, rm_quad_uncertain_f32 *out, rm_quad_error_detail *detail);

/* Float: Simpson integral and its uncertainty; work holds n values. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_simpson_x_u_f32(const float *x, const float *y, const float *u_y, size_t n, float *work, rm_quad_uncertain_f32 *out, rm_quad_error_detail *detail);

/* Float: Weighted integral; cov is n*n values, row by row. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_integral_u_cov_f32(const float *weights, const float *y, const float *cov, size_t n, rm_quad_uncertain_f32 *out, rm_quad_error_detail *detail);

/* Float: Weighted integral with a common uncertainty. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_integral_u_with_common_f32(const float *weights, const float *y, const float *u_y, size_t n, float u_common, rm_quad_uncertain_f32 *out, rm_quad_error_detail *detail);

/* Float: Trapezoid integral, uncertain x and y. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_trapezoid_xy_u_f32(const float *x, const float *u_x, const float *y, const float *u_y, size_t n, rm_quad_uncertain_f32 *out, rm_quad_error_detail *detail);

/* Float: Peak area over a baseline. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_peak_area_with_baseline_f32(const float *x, const float *y, const float *u_y, size_t n, size_t i_start, size_t i_end, size_t n_base, rm_quad_uncertain_f32 *out, rm_quad_error_detail *detail);

/* Float Wynn epsilon extrapolation; QUADPACK dqelg. Returns 0, 3, 5, 6 or 7. */
int32_t rm_quad_epsilon_limit_f32(const float *terms, size_t n,
    rm_quad_extrapolation_f32 *out, rm_quad_error_detail *detail);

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

/* double integral from 0 to infinity of f(x) sin(omega x) or cos(omega x) (Ooura rule). omega must be finite and above 0.
   Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_ooura_sin(rm_quad_fn f, void *ctx, double omega,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

int32_t rm_quad_ooura_cos(rm_quad_fn f, void *ctx, double omega,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

/* double integral from a to b of f(x) sin(omega x) or cos(omega x) (Filon-type rule). Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_filon_sin(rm_quad_fn f, void *ctx, double a, double b, double omega,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

int32_t rm_quad_filon_cos(rm_quad_fn f, void *ctx, double a, double b, double omega,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

/* float integral from 0 to infinity of f(x) sin(omega x) or cos(omega x) (Ooura rule). omega must be finite and above 0.
   Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_ooura_sin_f32(rm_quad_fn_f32 f, void *ctx, float omega,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);

int32_t rm_quad_ooura_cos_f32(rm_quad_fn_f32 f, void *ctx, float omega,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);

/* float integral from a to b of f(x) sin(omega x) or cos(omega x) (Filon-type rule). Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_filon_sin_f32(rm_quad_fn_f32 f, void *ctx, float a, float b, float omega,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);

int32_t rm_quad_filon_cos_f32(rm_quad_fn_f32 f, void *ctx, float a, float b, float omega,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);

/* Multidimensional callback: point x of n values, then the context. */
typedef double (*rm_quad_fn_n)(const double *x, size_t n, void *ctx);
typedef float (*rm_quad_fn_n_f32)(const float *x, size_t n, void *ctx);

/* Adaptive Genz-Malik cubature on a box of 2 to 8 dimensions; limit is 25, 50 or 100 boxes.
 * lower and upper hold dimension values. Returns 0, 2, 3, 5, 6 or 7. */
int32_t rm_quad_cubature(rm_quad_fn_n f, void *ctx, uint32_t dimension,
    const double *lower, const double *upper, uint32_t limit,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);
int32_t rm_quad_cubature_f32(rm_quad_fn_n_f32 f, void *ctx, uint32_t dimension,
    const float *lower, const float *upper, uint32_t limit,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);

/* Degree 2 rule on a triangle (3 corners of 2 values) or tetrahedron (4 corners of 3 values). */
int32_t rm_quad_triangle_sym2(rm_quad_fn_n f, void *ctx, const double *vertices,
    double *out, rm_quad_error_detail *detail);
int32_t rm_quad_tetrahedron_sym2(rm_quad_fn_n f, void *ctx, const double *vertices,
    double *out, rm_quad_error_detail *detail);
int32_t rm_quad_triangle_sym2_f32(rm_quad_fn_n_f32 f, void *ctx, const float *vertices,
    float *out, rm_quad_error_detail *detail);
int32_t rm_quad_tetrahedron_sym2_f32(rm_quad_fn_n_f32 f, void *ctx, const float *vertices,
    float *out, rm_quad_error_detail *detail);

/* Gauss rule of the given order on a triangle or tetrahedron (same corner layout). */
int32_t rm_quad_triangle_gauss(rm_quad_fn_n f, void *ctx, const double *vertices,
    uint32_t order, double *out, rm_quad_error_detail *detail);
int32_t rm_quad_tetrahedron_gauss(rm_quad_fn_n f, void *ctx, const double *vertices,
    uint32_t order, double *out, rm_quad_error_detail *detail);
int32_t rm_quad_triangle_gauss_f32(rm_quad_fn_n_f32 f, void *ctx, const float *vertices,
    uint32_t order, float *out, rm_quad_error_detail *detail);
int32_t rm_quad_tetrahedron_gauss_f32(rm_quad_fn_n_f32 f, void *ctx, const float *vertices,
    uint32_t order, float *out, rm_quad_error_detail *detail);

#ifdef __cplusplus
}
#endif
#endif /* RICEMATH_QUAD_H */
