#include "xll_abi.h"
#include "ricemath_quad.h"
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdlib.h>
#include <string.h>

static Excel12v excel;
static double registration;
static _Thread_local XLOPER12 result;
static XLOPER12 *error_result(int error) {
    result.xltype = xltypeErr; result.val.err = error; return &result;
}
static void text_value(XLOPER12 *value, XCHAR *buffer, const XCHAR *text) {
    size_t length = 0;
    while (length < 255 && text[length] != 0) { buffer[length + 1] = text[length]; ++length; }
    buffer[0] = (XCHAR)length;
    value->xltype = xltypeStr; value->val.str = buffer;
}
#define H_X L"Sample coordinates, in coordinate units; finite, same count as y."
#define H_Y L"Sample values, in sample units; finite, same count as x."
#define H_XONLY L"Sample coordinates, in coordinate units; finite and rising."
#define H_YY L"Sample values on a uniform grid, in sample units; at least one finite value."
#define H_DX L"Spacing between adjacent samples, in coordinate units; finite."
#define H_UY L"Standard deviation of each sample value, in sample units; finite, not negative, same count as y."
#define H_W L"Weight of each sample, in coordinate units; finite, same count as y."
#define H_UX L"Standard deviation of each coordinate, in coordinate units; finite, not negative, same count as x."
#define H_A L"Lower limit, in coordinate units; finite."
#define H_B L"Upper limit, in coordinate units; finite."
#define H_COV L"Covariance matrix of the sample values, n by n cells, in squared sample units."
#define H_UC L"Standard deviation shared by all sample values, in sample units; finite, not negative."
#define H_IS L"Index of the first peak sample, counted from 0."
#define H_IE L"Index after the last peak sample, counted from 0."
#define H_NB L"Number of samples at each side of the peak used for the baseline."
#define SHAPE_TYPES_sampled L"QQB$"
#define SHAPE_NAMES_sampled L"y,dx"
#define SHAPE_HELPS_sampled H_YY, H_DX
#define SHAPE_TYPES_sampled_x L"QQQ$"
#define SHAPE_NAMES_sampled_x L"x,y"
#define SHAPE_HELPS_sampled_x H_X, H_Y
#define SHAPE_TYPES_vec_x L"QQ$"
#define SHAPE_NAMES_vec_x L"x"
#define SHAPE_HELPS_vec_x H_XONLY
#define SHAPE_TYPES_vec_xy SHAPE_TYPES_sampled_x
#define SHAPE_NAMES_vec_xy SHAPE_NAMES_sampled_x
#define SHAPE_HELPS_vec_xy H_X, H_Y
#define SHAPE_TYPES_vec_ydx SHAPE_TYPES_sampled
#define SHAPE_NAMES_vec_ydx SHAPE_NAMES_sampled
#define SHAPE_HELPS_vec_ydx H_YY, H_DX
#define SHAPE_TYPES_vec_xab L"QQBB$"
#define SHAPE_NAMES_vec_xab L"x,a,b"
#define SHAPE_HELPS_vec_xab H_XONLY, H_A, H_B
#define SHAPE_TYPES_unc_xyu L"QQQQ$"
#define SHAPE_NAMES_unc_xyu L"x,y,u_y"
#define SHAPE_HELPS_unc_xyu H_X, H_Y, H_UY
#define SHAPE_TYPES_unc_xyu_work SHAPE_TYPES_unc_xyu
#define SHAPE_NAMES_unc_xyu_work SHAPE_NAMES_unc_xyu
#define SHAPE_HELPS_unc_xyu_work H_X, H_Y, H_UY
#define SHAPE_TYPES_unc_cov L"QQQQ$"
#define SHAPE_NAMES_unc_cov L"weights,y,cov"
#define SHAPE_HELPS_unc_cov H_W, H_Y, H_COV
#define SHAPE_TYPES_unc_common L"QQQQB$"
#define SHAPE_NAMES_unc_common L"weights,y,u_y,u_common"
#define SHAPE_HELPS_unc_common H_W, H_Y, H_UY, H_UC
#define SHAPE_TYPES_unc_xyxy L"QQQQQ$"
#define SHAPE_NAMES_unc_xyxy L"x,u_x,y,u_y"
#define SHAPE_HELPS_unc_xyxy H_X, H_UX, H_Y, H_UY
#define SHAPE_TYPES_unc_peak L"QQQQBBB$"
#define SHAPE_NAMES_unc_peak L"x,y,u_y,i_start,i_end,n_base"
#define SHAPE_HELPS_unc_peak H_X, H_Y, H_UY, H_IS, H_IE, H_NB
#define REGISTER_MAX_HELPS 8
static int register_udf(const XLOPER12 *module, const XCHAR *name, const XCHAR *id, const XCHAR *help,
                        const XCHAR *types, const XCHAR *names, const XCHAR *const *helps, size_t help_count) {
    XCHAR strings[9 + REGISTER_MAX_HELPS][257]; XLOPER12 values[10 + REGISTER_MAX_HELPS] = {0};
    XLOPER12 *args[10 + REGISTER_MAX_HELPS];
    const XCHAR *texts[9 + REGISTER_MAX_HELPS] = {name, types, id, names, L"", L"ricemath quad", L"", L"", help};
    if (help_count > REGISTER_MAX_HELPS) { return 0; }
    for (size_t i = 0; i < help_count; ++i) { texts[9 + i] = helps[i]; }
    const size_t total = 9 + help_count;
    values[0] = *module; args[0] = &values[0];
    for (size_t i = 0; i < total; ++i) {
        text_value(&values[i + 1], strings[i], texts[i]);
    }
    values[5].xltype = xltypeInt; values[5].val.w = 1;
    for (size_t i = 1; i <= total; ++i) { args[i] = &values[i]; }
    XLOPER12 registered = {0};
    if (excel(xlfRegister, &registered, (int)total + 1, args) != xlretSuccess || registered.xltype != xltypeNum) { return 0; }
    registration = registered.val.num; return 1;
}
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (address == NULL) { return 0; }
    _Static_assert(sizeof address == sizeof excel, "callback pointer size");
    memcpy((void *)&excel, (const void *)&address, sizeof excel);
    XLOPER12 module = {0};
    if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int success = 1;
#define UDF(name, id, shape, help) { \
        static const XCHAR *const helps[] = {SHAPE_HELPS_##shape}; \
        success &= register_udf(&module, L"xll_" WIDE(#name), L"QUAD." WIDE(#id), WIDE(help), \
        SHAPE_TYPES_##shape, SHAPE_NAMES_##shape, helps, sizeof helps / sizeof helps[0]); }
#include "udf_list.h"
#undef UDF
    XLOPER12 *args[] = {&module};
    (void)excel(xlFree, NULL, 1, args); return success;
}
int WINAPI xlAutoClose(void) {
    if (excel != NULL) {
        XLOPER12 id = {.val.num = registration, .xltype = xltypeNum};
        XLOPER12 ignored = {0}; XLOPER12 *args[] = {&id};
        (void)excel(xlfUnregister, &ignored, 1, args);
    }
    return 1;
}
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR name[] = {13, 'r','i','c','e','m','a','t','h',' ','q','u','a','d'};
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error_result(xlerrValue); }
    result.xltype = xltypeStr; result.val.str = name; return &result;
}
typedef int32_t (*Sampled)(const double *, size_t, double, double *, rm_quad_error_detail *);
typedef int32_t (*SampledX)(const double *, const double *, size_t, double *, rm_quad_error_detail *);
/* Read a coerced range as numbers, row by row; returns 0 or an Excel error code. The caller frees the array. */
static int read_samples(const XLOPER12 *multi, double **samples, size_t *count) {
    if ((multi->xltype & 0x0fffU) != xltypeMulti || multi->val.array.rows <= 0 ||
        multi->val.array.rows > 1048576 || multi->val.array.columns <= 0 || multi->val.array.columns > 16384) { return xlerrNum; }
    if (multi->val.array.lparray == NULL) { return xlerrValue; }
    *count = (size_t)multi->val.array.rows * (size_t)multi->val.array.columns;
    *samples = malloc(*count * sizeof **samples);
    if (*samples == NULL) { return xlerrValue; }
    for (size_t i = 0; i < *count; ++i) {
        if (multi->val.array.lparray[i].xltype != xltypeNum) { free(*samples); *samples = NULL; return xlerrValue; }
        (*samples)[i] = multi->val.array.lparray[i].val.num;
    }
    return 0;
}
static int map_code(int32_t code) {
    if (code == RM_QUAD_OK) { return 0; }
    return rm_quad_error_kind(code) == RM_QUAD_INVALID_INPUT ? xlerrNum : xlerrValue;
}
static int coerce_range(XLOPER12 *input, XLOPER12 *multi) {
    XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    return excel != NULL && input != NULL && excel(xlCoerce, multi, 2, args) == xlretSuccess;
}
static void release(XLOPER12 *multi) { XLOPER12 *owned[] = {multi}; (void)excel(xlFree, NULL, 1, owned); }
static XLOPER12 *finish(int error, double value) {
    if (error != 0) { return error_result(error); }
    result.xltype = xltypeNum; result.val.num = value; return &result;
}
static XLOPER12 *sampled(XLOPER12 *input, double dx, Sampled function) {
    XLOPER12 multi = {0};
    if (!coerce_range(input, &multi)) { return error_result(xlerrValue); }
    double value = 0; double *samples = NULL; size_t count = 0;
    int error = read_samples(&multi, &samples, &count);
    if (error == 0) { error = map_code(function(samples, count, dx, &value, NULL)); free(samples); }
    release(&multi);
    return finish(error, value);
}
static XLOPER12 *sampled_x(XLOPER12 *x_input, XLOPER12 *y_input, SampledX function) {
    XLOPER12 x_multi = {0}; XLOPER12 y_multi = {0};
    if (!coerce_range(x_input, &x_multi)) { return error_result(xlerrValue); }
    if (!coerce_range(y_input, &y_multi)) { release(&x_multi); return error_result(xlerrValue); }
    double value = 0; double *xs = NULL; double *ys = NULL; size_t x_count = 0; size_t y_count = 0;
    int error = read_samples(&x_multi, &xs, &x_count);
    if (error == 0) {
        error = read_samples(&y_multi, &ys, &y_count);
        if (error == 0) {
            error = x_count == y_count ? map_code(function(xs, ys, x_count, &value, NULL)) : xlerrNum;
            free(ys);
        }
        free(xs);
    }
    release(&x_multi); release(&y_multi);
    return finish(error, value);
}

/* Array and uncertain results: the answer lives in thread-local storage until the next call of the same thread. */
#define MAX_RESULT_CELLS 1048576U
static _Thread_local XLOPER12 *vector_cells;
static _Thread_local size_t vector_capacity;
static _Thread_local XLOPER12 triple_cells[3];
static _Thread_local XCHAR note_buffer[257];
static XLOPER12 *vector_result(const double *values, size_t count) {
    if (count == 0 || count > MAX_RESULT_CELLS) { return error_result(xlerrNum); }
    if (count > vector_capacity) {
        XLOPER12 *grown = realloc(vector_cells, count * sizeof *grown);
        if (grown == NULL) { return error_result(xlerrValue); }
        vector_cells = grown; vector_capacity = count;
    }
    for (size_t i = 0; i < count; ++i) {
        vector_cells[i] = (XLOPER12){0}; vector_cells[i].xltype = xltypeNum; vector_cells[i].val.num = values[i];
    }
    result.xltype = xltypeMulti; result.val.array.lparray = vector_cells;
    result.val.array.rows = (int32_t)count; result.val.array.columns = 1;
    return &result;
}
static XLOPER12 *uncertain_result(const rm_quad_uncertain *out, const XCHAR *note) {
    triple_cells[0] = (XLOPER12){0}; triple_cells[0].xltype = xltypeNum; triple_cells[0].val.num = out->value;
    triple_cells[1] = (XLOPER12){0}; triple_cells[1].xltype = xltypeNum; triple_cells[1].val.num = out->uncertainty;
    triple_cells[2] = (XLOPER12){0}; text_value(&triple_cells[2], note_buffer, note);
    result.xltype = xltypeMulti; result.val.array.lparray = triple_cells;
    result.val.array.rows = 1; result.val.array.columns = 3;
    return &result;
}
typedef struct Series { double *values; size_t count; } Series;
static int load_series(XLOPER12 *input, Series *series) {
    XLOPER12 multi = {0};
    series->values = NULL; series->count = 0;
    if (!coerce_range(input, &multi)) { return xlerrValue; }
    const int error = read_samples(&multi, &series->values, &series->count);
    release(&multi);
    return error;
}
/* Loads up to four ranges; frees them all and returns an Excel error code when one fails or the counts differ. */
static int load_all(XLOPER12 *const *inputs, Series *series, size_t number, int square_last) {
    int error = 0;
    for (size_t i = 0; i < number; ++i) { series[i].values = NULL; series[i].count = 0; }
    for (size_t i = 0; i < number && error == 0; ++i) { error = load_series(inputs[i], &series[i]); }
    for (size_t i = 1; i < number && error == 0; ++i) {
        const size_t last = square_last != 0 && i == number - 1;
        if (last ? series[i].count != series[0].count * series[0].count : series[i].count != series[0].count) { error = xlerrNum; }
    }
    if (error != 0) { for (size_t i = 0; i < number; ++i) { free(series[i].values); series[i].values = NULL; } }
    return error;
}
static void free_all(Series *series, size_t number) { for (size_t i = 0; i < number; ++i) { free(series[i].values); } }
/* A size from a worksheet number: a whole number from 0 to 2^32 - 1. */
static int whole_number(double value, size_t *out) {
    if (!(value >= 0.0 && value <= 4294967295.0) || value != (double)(uint32_t)value) { return xlerrNum; }
    *out = (size_t)value; return 0;
}
typedef int32_t (*VecX)(const double *, size_t, double *, rm_quad_error_detail *);
typedef int32_t (*VecXY)(const double *, const double *, size_t, double *, rm_quad_error_detail *);
typedef int32_t (*VecYDx)(const double *, size_t, double, double *, rm_quad_error_detail *);
typedef int32_t (*VecXAB)(const double *, size_t, double, double, double *, rm_quad_error_detail *);
typedef int32_t (*UncXYU)(const double *, const double *, const double *, size_t, rm_quad_uncertain *, rm_quad_error_detail *);
typedef int32_t (*UncXYUWork)(const double *, const double *, const double *, size_t, double *, rm_quad_uncertain *, rm_quad_error_detail *);
typedef int32_t (*UncCommon)(const double *, const double *, const double *, size_t, double, rm_quad_uncertain *, rm_quad_error_detail *);
typedef int32_t (*UncXYXY)(const double *, const double *, const double *, const double *, size_t, rm_quad_uncertain *, rm_quad_error_detail *);
typedef int32_t (*UncPeak)(const double *, const double *, const double *, size_t, size_t, size_t, size_t, rm_quad_uncertain *, rm_quad_error_detail *);
static XLOPER12 *vector_finish(int error, double *buffer, size_t count) {
    XLOPER12 *answer = error != 0 ? error_result(error) : vector_result(buffer, count);
    free(buffer); return answer;
}
static XLOPER12 *vec_x(XLOPER12 *x, VecX function) {
    Series s[1]; XLOPER12 *inputs[] = {x};
    int error = load_all(inputs, s, 1, 0); double *buffer = NULL;
    if (error != 0) { return error_result(error); }
    buffer = malloc(s[0].count * sizeof *buffer);
    error = buffer == NULL ? xlerrValue : map_code(function(s[0].values, s[0].count, buffer, NULL));
    const size_t count = s[0].count; free_all(s, 1);
    return vector_finish(error, buffer, count);
}
static XLOPER12 *vec_xy(XLOPER12 *x, XLOPER12 *y, VecXY function) {
    Series s[2]; XLOPER12 *inputs[] = {x, y};
    int error = load_all(inputs, s, 2, 0); double *buffer = NULL;
    if (error != 0) { return error_result(error); }
    buffer = malloc(s[0].count * sizeof *buffer);
    error = buffer == NULL ? xlerrValue : map_code(function(s[0].values, s[1].values, s[0].count, buffer, NULL));
    const size_t count = s[0].count; free_all(s, 2);
    return vector_finish(error, buffer, count);
}
static XLOPER12 *vec_ydx(XLOPER12 *y, double dx, VecYDx function) {
    Series s[1]; XLOPER12 *inputs[] = {y};
    int error = load_all(inputs, s, 1, 0); double *buffer = NULL;
    if (error != 0) { return error_result(error); }
    buffer = malloc(s[0].count * sizeof *buffer);
    error = buffer == NULL ? xlerrValue : map_code(function(s[0].values, s[0].count, dx, buffer, NULL));
    const size_t count = s[0].count; free_all(s, 1);
    return vector_finish(error, buffer, count);
}
static XLOPER12 *vec_xab(XLOPER12 *x, double a, double b, VecXAB function) {
    Series s[1]; XLOPER12 *inputs[] = {x};
    int error = load_all(inputs, s, 1, 0); double *buffer = NULL;
    if (error != 0) { return error_result(error); }
    buffer = malloc(s[0].count * sizeof *buffer);
    error = buffer == NULL ? xlerrValue : map_code(function(s[0].values, s[0].count, a, b, buffer, NULL));
    const size_t count = s[0].count; free_all(s, 1);
    return vector_finish(error, buffer, count);
}
static XLOPER12 *unc_finish(int error, const rm_quad_uncertain *out, const XCHAR *note) {
    return error != 0 ? error_result(error) : uncertain_result(out, note);
}
static XLOPER12 *unc_xyu(XLOPER12 *x, XLOPER12 *y, XLOPER12 *u, int square, const XCHAR *note, UncXYU function) {
    Series s[3]; XLOPER12 *inputs[] = {x, y, u}; rm_quad_uncertain out = {0, 0};
    int error = load_all(inputs, s, 3, square);
    if (error != 0) { return error_result(error); }
    error = map_code(function(s[0].values, s[1].values, s[2].values, s[0].count, &out, NULL)); free_all(s, 3);
    return unc_finish(error, &out, note);
}
static XLOPER12 *unc_xyu_work(XLOPER12 *x, XLOPER12 *y, XLOPER12 *u, const XCHAR *note, UncXYUWork function) {
    Series s[3]; XLOPER12 *inputs[] = {x, y, u}; rm_quad_uncertain out = {0, 0};
    int error = load_all(inputs, s, 3, 0);
    if (error != 0) { return error_result(error); }
    double *work = malloc(s[0].count * sizeof *work);
    error = work == NULL ? xlerrValue : map_code(function(s[0].values, s[1].values, s[2].values, s[0].count, work, &out, NULL));
    free(work); free_all(s, 3);
    return unc_finish(error, &out, note);
}
static XLOPER12 *unc_common(XLOPER12 *w, XLOPER12 *y, XLOPER12 *u, double common, UncCommon function) {
    Series s[3]; XLOPER12 *inputs[] = {w, y, u}; rm_quad_uncertain out = {0, 0};
    int error = load_all(inputs, s, 3, 0);
    if (error != 0) { return error_result(error); }
    error = map_code(function(s[0].values, s[1].values, s[2].values, s[0].count, common, &out, NULL)); free_all(s, 3);
    return unc_finish(error, &out, L"all values share one uncertainty");
}
static XLOPER12 *unc_xyxy(XLOPER12 *x, XLOPER12 *ux, XLOPER12 *y, XLOPER12 *uy, UncXYXY function) {
    Series s[4]; XLOPER12 *inputs[] = {x, ux, y, uy}; rm_quad_uncertain out = {0, 0};
    int error = load_all(inputs, s, 4, 0);
    if (error != 0) { return error_result(error); }
    error = map_code(function(s[0].values, s[1].values, s[2].values, s[3].values, s[0].count, &out, NULL)); free_all(s, 4);
    return unc_finish(error, &out, L"x and y errors are independent");
}
static XLOPER12 *unc_peak(XLOPER12 *x, XLOPER12 *y, XLOPER12 *u, double first, double last, double base, UncPeak function) {
    Series s[3]; rm_quad_uncertain out = {0, 0};
    size_t i_start = 0; size_t i_end = 0; size_t n_base = 0;
    int error = whole_number(first, &i_start);
    if (error == 0) { error = whole_number(last, &i_end); }
    if (error == 0) { error = whole_number(base, &n_base); }
    XLOPER12 *inputs[] = {x, y, u};
    if (error == 0) { error = load_all(inputs, s, 3, 0); }
    if (error != 0) { return error_result(error); }
    error = map_code(function(s[0].values, s[1].values, s[2].values, s[0].count, i_start, i_end, n_base, &out, NULL)); free_all(s, 3);
    return unc_finish(error, &out, L"baseline from the samples next to the peak");
}

typedef XLOPER12 *XllResult;
#define DEFINE_vec_x(name) XllResult WINAPI xll_##name(XLOPER12 *x) { return vec_x(x, rm_quad_##name); }
#define DEFINE_vec_xy(name) XllResult WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y) { return vec_xy(x, y, rm_quad_##name); }
#define DEFINE_vec_ydx(name) XllResult WINAPI xll_##name(XLOPER12 *y, double dx) { return vec_ydx(y, dx, rm_quad_##name); }
#define DEFINE_vec_xab(name) XllResult WINAPI xll_##name(XLOPER12 *x, double a, double b) { return vec_xab(x, a, b, rm_quad_##name); }
#define DEFINE_unc_xyu(name) XllResult WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, XLOPER12 *u) \
    { return unc_xyu(x, y, u, 0, L"x is exact; y errors are independent", rm_quad_##name); }
#define DEFINE_unc_xyu_work(name) XllResult WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, XLOPER12 *u) \
    { return unc_xyu_work(x, y, u, L"x is exact; y errors are independent", rm_quad_##name); }
#define DEFINE_unc_cov(name) XllResult WINAPI xll_##name(XLOPER12 *w, XLOPER12 *y, XLOPER12 *cov) \
    { return unc_xyu(w, y, cov, 1, L"covariance matrix given", rm_quad_##name); }
#define DEFINE_unc_common(name) XllResult WINAPI xll_##name(XLOPER12 *w, XLOPER12 *y, XLOPER12 *u, double c) \
    { return unc_common(w, y, u, c, rm_quad_##name); }
#define DEFINE_unc_xyxy(name) XllResult WINAPI xll_##name(XLOPER12 *x, XLOPER12 *ux, XLOPER12 *y, XLOPER12 *uy) \
    { return unc_xyxy(x, ux, y, uy, rm_quad_##name); }
#define DEFINE_unc_peak(name) XllResult WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, XLOPER12 *u, double a, double b, double c) \
    { return unc_peak(x, y, u, a, b, c, rm_quad_##name); }
#define DEFINE_sampled(name) \
    XllResult WINAPI xll_##name(XLOPER12 *y, double dx) { return sampled(y, dx, rm_quad_##name); }
#define DEFINE_sampled_x(name) \
    XllResult WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y) { return sampled_x(x, y, rm_quad_##name); }
#define UDF(name, id, shape, help) DEFINE_##shape(name)
#include "udf_list.h"
#undef UDF
