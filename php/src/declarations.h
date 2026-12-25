/* Made by tools/gen_php.py from capi/include/ricemath_quad.h. Do not edit by hand. */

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

int32_t rm_quad_options_default(rm_quad_options *out);

int32_t rm_quad_gauss_legendre(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t n, double *out, rm_quad_error_detail *detail);

int32_t rm_quad_gauss_kronrod(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t pair, rm_quad_rule *out, rm_quad_error_detail *detail);

int32_t rm_quad_qag(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t pair, uint32_t limit, const rm_quad_options *options,
    rm_quad_integral *out, rm_quad_error_detail *detail);

int32_t rm_quad_qags(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t limit, const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_qagi(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t limit, const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_cauchy_pv(rm_quad_fn f, void *ctx, double a, double b, double c,
    uint32_t limit, const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_cauchy_pv_infinite(rm_quad_fn f, void *ctx, double c,
    uint32_t limit, const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_qagp(rm_quad_fn f, void *ctx, double a, double b,
    const double *points, size_t npoints, uint32_t limit,
    const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_tanh_sinh(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

int32_t rm_quad_exp_sinh(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

int32_t rm_quad_sinh_sinh(rm_quad_fn f, void *ctx, const rm_quad_options *options,
    rm_quad_integral *out, rm_quad_error_detail *detail);

int32_t rm_quad_romberg(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

int32_t rm_quad_adaptive_simpson(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

int32_t rm_quad_trapezoid(const double *y, size_t n, double dx,
    double *out, rm_quad_error_detail *detail);

int32_t rm_quad_trapezoid_x(const double *x, const double *y, size_t n,
    double *out, rm_quad_error_detail *detail);

int32_t rm_quad_simpson(const double *y, size_t n, double dx,
    double *out, rm_quad_error_detail *detail);

int32_t rm_quad_weights_trapezoid_x(const double *x, size_t n, double *buf, rm_quad_error_detail *detail);

int32_t rm_quad_cumulative_trapezoid_x(const double *x, const double *y, size_t n, double *buf, rm_quad_error_detail *detail);

int32_t rm_quad_cumulative_trapezoid(const double *y, size_t n, double dx, double *buf, rm_quad_error_detail *detail);

int32_t rm_quad_weights_simpson_x(const double *x, size_t n, double *buf, rm_quad_error_detail *detail);

int32_t rm_quad_cumulative_simpson_x(const double *x, const double *y, size_t n, double *buf, rm_quad_error_detail *detail);

int32_t rm_quad_weights_between(const double *x, size_t n, double a, double b_, double *buf, rm_quad_error_detail *detail);

int32_t rm_quad_simpson_x(const double *x, const double *y, size_t n,
    double *out, rm_quad_error_detail *detail);

int32_t rm_quad_trapezoid_x_u(const double *x, const double *y, const double *u_y, size_t n, rm_quad_uncertain *out, rm_quad_error_detail *detail);

int32_t rm_quad_simpson_x_u(const double *x, const double *y, const double *u_y, size_t n, double *work, rm_quad_uncertain *out, rm_quad_error_detail *detail);

int32_t rm_quad_integral_u_cov(const double *weights, const double *y, const double *cov, size_t n, rm_quad_uncertain *out, rm_quad_error_detail *detail);

int32_t rm_quad_integral_u_with_common(const double *weights, const double *y, const double *u_y, size_t n, double u_common, rm_quad_uncertain *out, rm_quad_error_detail *detail);

int32_t rm_quad_trapezoid_xy_u(const double *x, const double *u_x, const double *y, const double *u_y, size_t n, rm_quad_uncertain *out, rm_quad_error_detail *detail);

int32_t rm_quad_peak_area_with_baseline(const double *x, const double *y, const double *u_y, size_t n, size_t i_start, size_t i_end, size_t n_base, rm_quad_uncertain *out, rm_quad_error_detail *detail);

int32_t rm_quad_epsilon_limit(const double *terms, size_t n,
    rm_quad_extrapolation *out, rm_quad_error_detail *detail);

int32_t rm_quad_options_default_f32(rm_quad_options_f32 *out);

int32_t rm_quad_gauss_legendre_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t n, float *out, rm_quad_error_detail *detail);

int32_t rm_quad_gauss_kronrod_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t pair, rm_quad_rule_f32 *out, rm_quad_error_detail *detail);

int32_t rm_quad_qag_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t pair, uint32_t limit, const rm_quad_options_f32 *options,
    rm_quad_integral_f32 *out, rm_quad_error_detail *detail);

int32_t rm_quad_qags_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t limit, const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_qagi_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t limit, const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_cauchy_pv_f32(rm_quad_fn_f32 f, void *ctx, float a, float b, float c,
    uint32_t limit, const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_cauchy_pv_infinite_f32(rm_quad_fn_f32 f, void *ctx, float c,
    uint32_t limit, const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_qagp_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const float *points, size_t npoints, uint32_t limit,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_tanh_sinh_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_exp_sinh_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_sinh_sinh_f32(rm_quad_fn_f32 f, void *ctx,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_romberg_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_adaptive_simpson_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);

int32_t rm_quad_trapezoid_f32(const float *y, size_t n, float dx,
    float *out, rm_quad_error_detail *detail);

int32_t rm_quad_trapezoid_x_f32(const float *x, const float *y, size_t n,
    float *out, rm_quad_error_detail *detail);

int32_t rm_quad_simpson_f32(const float *y, size_t n, float dx,
    float *out, rm_quad_error_detail *detail);

int32_t rm_quad_weights_trapezoid_x_f32(const float *x, size_t n, float *buf, rm_quad_error_detail *detail);

int32_t rm_quad_cumulative_trapezoid_x_f32(const float *x, const float *y, size_t n, float *buf, rm_quad_error_detail *detail);

int32_t rm_quad_cumulative_trapezoid_f32(const float *y, size_t n, float dx, float *buf, rm_quad_error_detail *detail);

int32_t rm_quad_weights_simpson_x_f32(const float *x, size_t n, float *buf, rm_quad_error_detail *detail);

int32_t rm_quad_cumulative_simpson_x_f32(const float *x, const float *y, size_t n, float *buf, rm_quad_error_detail *detail);

int32_t rm_quad_weights_between_f32(const float *x, size_t n, float a, float b_, float *buf, rm_quad_error_detail *detail);

int32_t rm_quad_simpson_x_f32(const float *x, const float *y, size_t n,
    float *out, rm_quad_error_detail *detail);

int32_t rm_quad_trapezoid_x_u_f32(const float *x, const float *y, const float *u_y, size_t n, rm_quad_uncertain_f32 *out, rm_quad_error_detail *detail);

int32_t rm_quad_simpson_x_u_f32(const float *x, const float *y, const float *u_y, size_t n, float *work, rm_quad_uncertain_f32 *out, rm_quad_error_detail *detail);

int32_t rm_quad_integral_u_cov_f32(const float *weights, const float *y, const float *cov, size_t n, rm_quad_uncertain_f32 *out, rm_quad_error_detail *detail);

int32_t rm_quad_integral_u_with_common_f32(const float *weights, const float *y, const float *u_y, size_t n, float u_common, rm_quad_uncertain_f32 *out, rm_quad_error_detail *detail);

int32_t rm_quad_trapezoid_xy_u_f32(const float *x, const float *u_x, const float *y, const float *u_y, size_t n, rm_quad_uncertain_f32 *out, rm_quad_error_detail *detail);

int32_t rm_quad_peak_area_with_baseline_f32(const float *x, const float *y, const float *u_y, size_t n, size_t i_start, size_t i_end, size_t n_base, rm_quad_uncertain_f32 *out, rm_quad_error_detail *detail);

int32_t rm_quad_epsilon_limit_f32(const float *terms, size_t n,
    rm_quad_extrapolation_f32 *out, rm_quad_error_detail *detail);

uint32_t rm_quad_gauss_legendre_order_count(void);

uint32_t rm_quad_gauss_legendre_order(uint32_t index);

uint32_t rm_quad_pair_points(uint32_t pair);

const char *rm_quad_code_name(int32_t code);
int32_t rm_quad_error_kind(int32_t code);
const char *rm_quad_error_kind_name(int32_t code);

const char *rm_quad_status_name(int32_t status);

const char *rm_quad_version(void);

int32_t rm_quad_ooura_sin(rm_quad_fn f, void *ctx, double omega,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

int32_t rm_quad_ooura_cos(rm_quad_fn f, void *ctx, double omega,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

int32_t rm_quad_filon_sin(rm_quad_fn f, void *ctx, double a, double b, double omega,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

int32_t rm_quad_filon_cos(rm_quad_fn f, void *ctx, double a, double b, double omega,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);

int32_t rm_quad_ooura_sin_f32(rm_quad_fn_f32 f, void *ctx, float omega,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);

int32_t rm_quad_ooura_cos_f32(rm_quad_fn_f32 f, void *ctx, float omega,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);

int32_t rm_quad_filon_sin_f32(rm_quad_fn_f32 f, void *ctx, float a, float b, float omega,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);

int32_t rm_quad_filon_cos_f32(rm_quad_fn_f32 f, void *ctx, float a, float b, float omega,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);

typedef double (*rm_quad_fn_n)(const double *x, size_t n, void *ctx);
typedef float (*rm_quad_fn_n_f32)(const float *x, size_t n, void *ctx);

int32_t rm_quad_cubature(rm_quad_fn_n f, void *ctx, uint32_t dimension,
    const double *lower, const double *upper, uint32_t limit,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);
int32_t rm_quad_cubature_f32(rm_quad_fn_n_f32 f, void *ctx, uint32_t dimension,
    const float *lower, const float *upper, uint32_t limit,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);

int32_t rm_quad_triangle_sym2(rm_quad_fn_n f, void *ctx, const double *vertices,
    double *out, rm_quad_error_detail *detail);
int32_t rm_quad_tetrahedron_sym2(rm_quad_fn_n f, void *ctx, const double *vertices,
    double *out, rm_quad_error_detail *detail);
int32_t rm_quad_triangle_sym2_f32(rm_quad_fn_n_f32 f, void *ctx, const float *vertices,
    float *out, rm_quad_error_detail *detail);
int32_t rm_quad_tetrahedron_sym2_f32(rm_quad_fn_n_f32 f, void *ctx, const float *vertices,
    float *out, rm_quad_error_detail *detail);

int32_t rm_quad_triangle_gauss(rm_quad_fn_n f, void *ctx, const double *vertices,
    uint32_t order, double *out, rm_quad_error_detail *detail);
int32_t rm_quad_tetrahedron_gauss(rm_quad_fn_n f, void *ctx, const double *vertices,
    uint32_t order, double *out, rm_quad_error_detail *detail);
int32_t rm_quad_triangle_gauss_f32(rm_quad_fn_n_f32 f, void *ctx, const float *vertices,
    uint32_t order, float *out, rm_quad_error_detail *detail);
int32_t rm_quad_tetrahedron_gauss_f32(rm_quad_fn_n_f32 f, void *ctx, const float *vertices,
    uint32_t order, float *out, rm_quad_error_detail *detail);
