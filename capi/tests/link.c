#include "ricemath_quad.h"

typedef void (*any_fn)(void);

static const any_fn all[] = {
    (any_fn)rm_quad_options_default,
    (any_fn)rm_quad_gauss_legendre,
    (any_fn)rm_quad_gauss_kronrod,
    (any_fn)rm_quad_qag,
    (any_fn)rm_quad_qags,
    (any_fn)rm_quad_qagi,
    (any_fn)rm_quad_qagp,
    (any_fn)rm_quad_cauchy_pv,
    (any_fn)rm_quad_cauchy_pv_infinite,
    (any_fn)rm_quad_tanh_sinh,
    (any_fn)rm_quad_exp_sinh,
    (any_fn)rm_quad_sinh_sinh,
    (any_fn)rm_quad_romberg,
    (any_fn)rm_quad_adaptive_simpson,
    (any_fn)rm_quad_trapezoid,
    (any_fn)rm_quad_trapezoid_x,
    (any_fn)rm_quad_simpson,
    (any_fn)rm_quad_epsilon_limit,
    (any_fn)rm_quad_options_default_f32,
    (any_fn)rm_quad_gauss_legendre_f32,
    (any_fn)rm_quad_gauss_kronrod_f32,
    (any_fn)rm_quad_qag_f32,
    (any_fn)rm_quad_qags_f32,
    (any_fn)rm_quad_qagi_f32,
    (any_fn)rm_quad_qagp_f32,
    (any_fn)rm_quad_cauchy_pv_f32,
    (any_fn)rm_quad_cauchy_pv_infinite_f32,
    (any_fn)rm_quad_tanh_sinh_f32,
    (any_fn)rm_quad_exp_sinh_f32,
    (any_fn)rm_quad_sinh_sinh_f32,
    (any_fn)rm_quad_romberg_f32,
    (any_fn)rm_quad_adaptive_simpson_f32,
    (any_fn)rm_quad_trapezoid_f32,
    (any_fn)rm_quad_trapezoid_x_f32,
    (any_fn)rm_quad_simpson_f32,
    (any_fn)rm_quad_epsilon_limit_f32,
    (any_fn)rm_quad_gauss_legendre_order_count,
    (any_fn)rm_quad_gauss_legendre_order,
    (any_fn)rm_quad_pair_points,
    (any_fn)rm_quad_code_name,
    (any_fn)rm_quad_error_kind,
    (any_fn)rm_quad_error_kind_name,
    (any_fn)rm_quad_status_name,
    (any_fn)rm_quad_version
};

int main(void)
{
    size_t i;
    if (sizeof all / sizeof all[0] != 40) {
        return 1;
    }
    for (i = 0; i < sizeof all / sizeof all[0]; ++i) {
        if (all[i] == NULL) {
            return 1;
        }
    }
    return 0;
}
