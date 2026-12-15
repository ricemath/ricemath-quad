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
#define SHAPE_TYPES_sampled L"QQB$"
#define SHAPE_NAMES_sampled L"y,dx"
#define SHAPE_HELP1_sampled L"Sample values on a uniform grid, in sample units; at least one finite value."
#define SHAPE_HELP2_sampled L"Spacing between adjacent samples, in coordinate units; finite."
#define SHAPE_TYPES_sampled_x L"QQQ$"
#define SHAPE_NAMES_sampled_x L"x,y"
#define SHAPE_HELP1_sampled_x L"Sample coordinates, in coordinate units; finite, same count as y."
#define SHAPE_HELP2_sampled_x L"Sample values, in sample units; finite, same count as x."
static int register_udf(const XLOPER12 *module, const XCHAR *name, const XCHAR *id, const XCHAR *help,
                        const XCHAR *types, const XCHAR *names, const XCHAR *help1, const XCHAR *help2) {
    XCHAR strings[11][257]; XLOPER12 values[12] = {0}; XLOPER12 *args[12];
    const XCHAR *texts[] = {name, types, id, names, L"", L"ricemath quad", L"", L"", help, help1, help2};
    values[0] = *module; args[0] = &values[0];
    for (size_t i = 0; i < 11; ++i) {
        text_value(&values[i + 1], strings[i], texts[i]);
    }
    values[5].xltype = xltypeInt; values[5].val.w = 1;
    for (size_t i = 1; i < 12; ++i) { args[i] = &values[i]; }
    XLOPER12 registered = {0};
    if (excel(xlfRegister, &registered, 12, args) != xlretSuccess || registered.xltype != xltypeNum) { return 0; }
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
#define UDF(name, id, shape, help) success &= register_udf(&module, L"xll_" WIDE(#name), L"QUAD." WIDE(#id), WIDE(help), \
        SHAPE_TYPES_##shape, SHAPE_NAMES_##shape, SHAPE_HELP1_##shape, SHAPE_HELP2_##shape);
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
static int compute_samples(XLOPER12 *multi, double dx, Sampled function, double *value) {
    if ((multi->xltype & 0x0fffU) != xltypeMulti || multi->val.array.rows <= 0 ||
        multi->val.array.rows > 1048576 || multi->val.array.columns <= 0 || multi->val.array.columns > 16384) { return xlerrNum; }
    if (multi->val.array.lparray == NULL) { return xlerrValue; }
    size_t count = (size_t)multi->val.array.rows * (size_t)multi->val.array.columns;
    double *samples = malloc(count * sizeof *samples);
    if (samples == NULL) { return xlerrValue; }
    size_t i = 0;
    while (i < count) {
        if (multi->val.array.lparray[i].xltype != xltypeNum) { break; }
        samples[i] = multi->val.array.lparray[i].val.num; ++i;
    }
    int error = xlerrValue;
    if (i == count) {
        int32_t code = function(samples, count, dx, value, NULL);
        if (code == RM_QUAD_OK) { error = 0; }
        else if (rm_quad_error_kind(code) == RM_QUAD_INVALID_INPUT) { error = xlerrNum; }
    }
    free(samples); return error;
}
static XLOPER12 *sampled(XLOPER12 *input, double dx, Sampled function) {
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (excel == NULL || input == NULL || excel(xlCoerce, &multi, 2, args) != xlretSuccess) { return error_result(xlerrValue); }
    double value = 0;
    int error = compute_samples(&multi, dx, function, &value);
    XLOPER12 *owned[] = {&multi}; (void)excel(xlFree, NULL, 1, owned);
    if (error != 0) { return error_result(error); }
    result.xltype = xltypeNum; result.val.num = value; return &result;
}

typedef XLOPER12 *XllResult;
#define UDF(name, id, shape, help) \
    XllResult WINAPI xll_##name(XLOPER12 *y, double dx) { return shape(y, dx, rm_quad_##name); }
#include "udf_list.h"
#undef UDF
