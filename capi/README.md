# C library

The C interface is documented in [the C API page](../docs/c-api.md).

## Number types

The [shared list](../docs/number-forms.tsv) controls which new forms exist. The
[C coverage report](../docs/c-number-forms.tsv) records each listed function and its reason
when a form is absent. A `-` in the shared list does not request a new C form.
Existing C names remain available, including the single precision infinite-range
routines whose shared list has no finite example.

For example, these calls use the same sample values with `double` and `float`:

```c
#include <stdio.h>
#include "ricemath_quad.h"
int main(void) {
    const double y[] = {0.0, 1.0, 2.0};
    const float yf[] = {0.0f, 1.0f, 2.0f};
    double value = 0.0;
    float valuef = 0.0f;
    int code = rm_quad_trapezoid(y, 3, 1.0, &value, NULL);
    int codef = rm_quad_trapezoid_f32(yf, 3, 1.0f, &valuef, NULL);
    printf("double: code %d, value %.0f\n", code, value);
    printf("float: code %d, value %.0f\n", codef, (double)valuef);
    return code || codef;
}
```

```text
double: code 0, value 2
float: code 0, value 2
```

No current C computing function has a requested `_ratio` or `_i64` form.
The shared list marks both forms `-` for all functions in the present C ABI.
The two listed rounded ratio forms, `trapezoid_batch` and `simpson_batch`, have
no C batch output/status array or caller-owned conversion workspace interface.
Adding such an interface is separate work; these functions therefore have no
C `_f32`, `_ratio` or `_i64` form. `gauss_legendre_batch` also has no C slice-valued
batch callback or workspace interface. No conversion buffer is allocated by C.


`trapezoid_u` and `simpson_u`: not exported. These Rust uniform-grid uncertainty
forms require a separate C binding task. The plain C `trapezoid` and `simpson`
functions remain available.

The other listed functions without C forms are `genz_malik_rule` and
`genz_malik_box` (their structured Rust results have no C layout), `nested2` and
`nested3` (the nested bound callbacks and multiple workspaces have no C interface),
and `batch_kernel` (an internal dispatch selector with no real input).

C silently converts an `int64_t` argument to `double`, including integers above
2^53: passing 9007199254740993 to a plain `double` parameter gives
9007199254740992. An explicit `_i64` entry point is necessary to reject this
loss or preserve an exact result. An `int32_t` fits in `int64_t` without loss.
Until a function's shared list requests a ratio form, C has no exact integer or
ratio call for it. There is consequently no C ratio denominator to validate;
no function accepts a ratio with denominator zero. A finite `double` above the
`float` range becomes infinite when converted to `float`; finite-input routines
reject that value and leave their output unchanged.
