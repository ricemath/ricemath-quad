#include "ricemath_quad.h"
#include <inttypes.h>
#include <math.h>
#include <stdio.h>

static double integrand(double x, void *ctx) {
    (void)ctx;
    return 1 / (1 + x * x);
}
static float integrand_f32(float x, void *ctx) {
    (void)ctx;
    return 1.0f / (1.0f + x * x);
}
static void print_integral(const char *name, const rm_quad_integral *r) {
    printf("%s: %.12g error %.3g evaluations %" PRIu32 " %s\n",
           name, r->value, r->abserr, r->evaluations,
           rm_quad_status_name(r->status));
}
int main(void) {
    rm_quad_options options;
    rm_quad_options_f32 options_f32;
    rm_quad_integral result;
    rm_quad_integral_f32 result_f32;
    rm_quad_error_detail detail;
    const double y[] = {1, 4, 9, 16, 25};
    double value;
    int32_t code;
    if (rm_quad_options_default(&options) != RM_QUAD_OK ||
        rm_quad_options_default_f32(&options_f32) != RM_QUAD_OK) {
        return 1;
    }
    if (rm_quad_qags(integrand, NULL, 0, 1, 50, &options,
                     &result, NULL) != RM_QUAD_OK) {
        return 1;
    }
    print_integral("qags", &result);
    if (rm_quad_qagi(integrand, NULL, 0, INFINITY, 50, &options,
                     &result, NULL) != RM_QUAD_OK) {
        return 1;
    }
    print_integral("qagi", &result);
    if (rm_quad_tanh_sinh_f32(integrand_f32, NULL, 0, 1, &options_f32,
                              &result_f32, NULL) != RM_QUAD_OK) {
        return 1;
    }
    printf("tanh_sinh_f32: %.5g error %.3g evaluations %" PRIu32 " %s\n",
           (double)result_f32.value, (double)result_f32.abserr, result_f32.evaluations,
           rm_quad_status_name(result_f32.status));
    if (rm_quad_simpson(y, 5, 1, &value, NULL) != RM_QUAD_OK) {
        return 1;
    }
    printf("simpson: %.12g\n", value);
    code = rm_quad_qags(integrand, NULL, 0, 1, 51, &options, &result, &detail);
    printf("error: %" PRId32 " %s position %" PRId32 ": %s\n",
           code, rm_quad_error_kind_name(code), (code >> 8) - 1, detail.reason);
    printf("detail: %s: %s\n", detail.field, detail.reason);
    return 0;
}
