#include "ricemath_quad.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>

static unsigned checks;
static int failed;
static void check(int ok, const char *name) {
    ++checks;
    if (!ok) {
        printf("FAIL: %s\n", name);
        failed = 1;
    }
}
#define CHECK(expr) check((expr), #expr)
#define SIZE(type, n) CHECK(sizeof(type) == (n))
#define OFFSET(type, field, n) CHECK(offsetof(type, field) == (n))
#define PRECISION(S, T, bound) \
static T callback##S(T x, void *ctx) { \
    ++*(unsigned *)ctx; \
    return (T)1 / ((T)1 + x * x); \
} \
static T nan_callback##S(T x, void *ctx) { \
    (void)x; (void)ctx; return NAN; \
} \
static void precision##S(void) { \
    rm_quad_options##S options; \
    rm_quad_integral##S out = {0}; \
    rm_quad_integral##S marker = {(T)123, (T)456, 789, 12, 3}; \
    rm_quad_error_detail detail; \
    const rm_quad_error_detail zero = {0}; \
    rm_quad_rule##S rule = {0}; \
    rm_quad_extrapolation##S extrapolation = {0}; \
    const T points[] = {(T)0.5}; \
    T value = 0; \
    const T y[] = {1, 4, 9, 16, 25}; \
    const T x[] = {0, 1, 2, 3, 4}; \
    T terms[10]; \
    T sum = 0; \
    unsigned count = 0; \
    unsigned i; \
    int code; \
    CHECK(rm_quad_options_default##S(&options) == 0); \
    FINITE(S, rm_quad_qag##S(callback##S, &count, 0, 1, 2, 50, &options, &out, &detail), bound); \
    FINITE(S, rm_quad_qags##S(callback##S, &count, 0, 1, 50, &options, &out, &detail), bound); \
    FINITE(S, rm_quad_qagp##S(callback##S, &count, 0, 1, points, 1, 50, &options, &out, &detail), bound); \
    CHECK(rm_quad_qagp##S(callback##S, &count, 0, 1, NULL, 1, 50, &options, &out, &detail) == 1285); \
    FINITE(S, rm_quad_tanh_sinh##S(callback##S, &count, 0, 1, &options, &out, &detail), bound); \
    FINITE(S, rm_quad_romberg##S(callback##S, &count, 0, 1, &options, &out, &detail), bound); \
    FINITE(S, rm_quad_adaptive_simpson##S(callback##S, &count, 0, 1, &options, &out, &detail), bound); \
    CHECK(rm_quad_qagi##S(callback##S, &count, 0, INFINITY, 50, &options, &out, &detail) == 0); \
    check(fabs((double)out.value - 1.5707963267948966) <= (bound), "qagi half-line" #S); \
    CHECK(rm_quad_exp_sinh##S(callback##S, &count, 0, INFINITY, &options, &out, &detail) == 0); \
    check(fabs((double)out.value - 1.5707963267948966) <= (bound), "exp_sinh" #S); \
    CHECK(rm_quad_qagi##S(callback##S, &count, -INFINITY, INFINITY, 50, &options, &out, &detail) == 0); \
    check(fabs((double)out.value - 3.141592653589793) <= (bound), "qagi whole-line" #S); \
    CHECK(rm_quad_sinh_sinh##S(callback##S, &count, &options, &out, &detail) == 0); \
    check(fabs((double)out.value - 3.141592653589793) <= (bound), "sinh_sinh" #S); \
    CHECK(rm_quad_gauss_legendre##S(callback##S, &count, 0, 1, 20, &value, &detail) == 0); \
    check(fabs((double)value - 0.7853981633974483) <= (bound), "gauss_legendre" #S); \
    CHECK(rm_quad_gauss_kronrod##S(callback##S, &count, 0, 1, 2, &rule, &detail) == 0); \
    check(fabs((double)rule.result - 0.7853981633974483) <= (bound), "gauss_kronrod" #S); \
    CHECK(rule.evaluations == 21); \
    CHECK(rm_quad_pair_points(2) == 21); \
    CHECK(rm_quad_trapezoid##S(y, 5, 1, &value, &detail) == 0); \
    CHECK(value == 42); \
    CHECK(rm_quad_trapezoid_x##S(x, y, 5, &value, &detail) == 0); \
    CHECK(value == 42); \
    CHECK(rm_quad_simpson##S(y, 5, 1, &value, &detail) == 0); \
    CHECK(fabs((double)value - 124.0 / 3) <= 1e-5); \
    for (i = 0; i < 10; ++i) { \
        sum += (i % 2 ? (T)-1 : (T)1) / (T)(i + 1); \
        terms[i] = sum; \
    } \
    CHECK(rm_quad_epsilon_limit##S(terms, 10, &extrapolation, &detail) == 0); \
    CHECK(fabs((double)extrapolation.value - 0.6931471805599453) <= 1e-3); \
    out = marker; \
    memset(&detail, 0x5a, sizeof detail); \
    code = rm_quad_qags##S(callback##S, &count, 0, 1, 51, &options, &out, &detail); \
    CHECK(code == 1283); \
    CHECK(strcmp(detail.reason, "limit must be 50, 200 or 1000") == 0); \
    CHECK(detail.code == code); \
    CHECK(detail.set == 0); \
    CHECK(strcmp(detail.field, "limit") == 0); \
    CHECK(out.value == marker.value && out.abserr == marker.abserr && \
          out.evaluations == marker.evaluations && out.steps == marker.steps && out.status == marker.status); \
    CHECK(rm_quad_qags##S(callback##S, &count, 0, 1, 51, &options, &out, NULL) == code); \
    CHECK(rm_quad_qag##S(callback##S, &count, 0, 1, 9, 50, &options, &out, &detail) == 1283); \
    options.max_evaluations = 0; \
    CHECK(rm_quad_qags##S(callback##S, &count, 0, 1, 50, &options, &out, &detail) == 3); \
    CHECK(detail.reason[0] != 0); \
    CHECK(rm_quad_options_default##S(&options) == 0); \
    CHECK(rm_quad_qags##S(nan_callback##S, NULL, 0, 1, 50, &options, &out, &detail) == 258); \
    CHECK(detail.code == 258); \
    CHECK(isnan(detail.found_value)); \
    CHECK(detail.set == 24); \
    CHECK(strcmp(detail.field, "f") == 0); \
    CHECK(rm_quad_qags##S(callback##S, &count, 0, 1, 50, &options, &out, &detail) == 0); \
    CHECK(memcmp((const unsigned char *)&detail, (const unsigned char *)&zero, sizeof detail) == 0); \
    CHECK(rm_quad_qags##S(callback##S, &count, 0, 1, 50, &options, NULL, &detail) == 1797); \
    CHECK(rm_quad_qags##S(NULL, &count, 0, 1, 50, &options, &out, &detail) == 261); \
    CHECK(rm_quad_simpson##S(y, 0, 1, &value, &detail) == 3); \
}
#define FINITE(S, call, bound) do { \
    count = 0; \
    check((call) == 0, #call); \
    check(fabs((double)out.value - 0.7853981633974483) <= (bound), #call " value"); \
    check(out.status >= 0 && out.status <= 6, #call " status"); \
    check(count == out.evaluations, #call " evaluations"); \
} while (0)
PRECISION(, double, 1e-6)
PRECISION(_f32, float, 1e-2)

int main(void) {
    const int codes[] = {0, 2, 3, 5, 6, 7, 99};
    const char *names[] = {"ok", "non_finite_value", "invalid_input", "null_pointer",
                           "panic", "unknown_error", "unknown"};
    const char *statuses[] = {"converged", "subdivision_limit", "roundoff", "bad_integrand",
                              "no_convergence", "divergent", "evaluation_limit"};
    unsigned i;
    SIZE(rm_quad_options, 24); OFFSET(rm_quad_options, max_evaluations, 16);
    SIZE(rm_quad_options_f32, 12); OFFSET(rm_quad_options_f32, max_evaluations, 8);
    SIZE(rm_quad_integral, 32); OFFSET(rm_quad_integral, evaluations, 16);
    OFFSET(rm_quad_integral, steps, 20); OFFSET(rm_quad_integral, status, 24);
    SIZE(rm_quad_integral_f32, 20); OFFSET(rm_quad_integral_f32, status, 16);
    SIZE(rm_quad_rule, 40); OFFSET(rm_quad_rule, evaluations, 32);
    SIZE(rm_quad_rule_f32, 20); OFFSET(rm_quad_rule_f32, evaluations, 16);
    SIZE(rm_quad_extrapolation, 16); SIZE(rm_quad_extrapolation_f32, 8);
    SIZE(rm_quad_error_detail, 208); OFFSET(rm_quad_error_detail, code, 0);
    OFFSET(rm_quad_error_detail, expected, 8); OFFSET(rm_quad_error_detail, found, 16);
    OFFSET(rm_quad_error_detail, set, 4); OFFSET(rm_quad_error_detail, index, 24);
    OFFSET(rm_quad_error_detail, expected_value, 32); OFFSET(rm_quad_error_detail, found_value, 40);
    OFFSET(rm_quad_error_detail, field, 48); OFFSET(rm_quad_error_detail, reason, 80);
    precision();
    precision_f32();
    for (i = 0; i < 7; ++i) {
        check(strcmp(rm_quad_code_name(codes[i]), names[i]) == 0, names[i]);
        CHECK(rm_quad_error_kind(codes[i] + 256) == codes[i]);
        check(strcmp(rm_quad_error_kind_name(codes[i] + 256), names[i]) == 0, names[i]);
        check(strcmp(rm_quad_error_kind_name(codes[i]), names[i]) == 0, names[i]);
        check(strcmp(rm_quad_status_name((int)i), statuses[i]) == 0, statuses[i]);
    }
    CHECK(rm_quad_version()[0] != '\0');
    CHECK(rm_quad_gauss_legendre_order_count() == 27);
    CHECK(rm_quad_gauss_legendre_order(0) == 1);
    CHECK(rm_quad_gauss_legendre_order(26) == 128);
    CHECK(rm_quad_gauss_legendre_order(27) == 0);
    printf("C smoke: %u checks\n", checks);
    return failed;
}
