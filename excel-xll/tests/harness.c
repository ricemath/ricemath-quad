#include "xll_abi.h"
#include "ricemath_quad.h"
#include <stddef.h>
#include <stdint.h>
#include <wchar.h>
#include <math.h>
#include <winnls.h>
#include <stringapiset.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdio.h>
#include <string.h>

static int registrations;
static int failures;
static int frees;
static int coerce_failure;
static void check(int condition, const char *message) {
    if (!condition) { fprintf(stderr, "FAIL: %s\n", message); ++failures; }
}
static void set_cell(XLOPER12 *cell, uint32_t type, double value) {
    cell->xltype = type; cell->val.num = value;
}
static int text_is(const XLOPER12 *value, const wchar_t *text) {
    size_t length = wcslen(text);
    return value->xltype == xltypeStr && value->val.str != NULL &&
           value->val.str[0] == length &&
           memcmp(value->val.str + 1, text, length * sizeof(XCHAR)) == 0;
}
#include "replay.c" // NOLINT(bugprone-suspicious-include): replay.c is part of this harness unit
#define HARNESS_TYPES_sampled L"QQB$"
#define HARNESS_TYPES_sampled_x L"QQQ$"
typedef struct Expected { const wchar_t *name; const wchar_t *id; const wchar_t *types; const wchar_t *help; } Expected;
static const Expected expected_rows[] = {
#define UDF(name, id, shape, help) {L"xll_" WIDE(#name), L"QUAD." WIDE(#id), HARNESS_TYPES_##shape, WIDE(help)},
#include "udf_list.h"
#undef UDF
};
#define ROW_COUNT (sizeof expected_rows / sizeof expected_rows[0])
/* Exports of the C header in scope for this part (sampled data, no callback); each needs a UDF row. */
static const char *const in_scope[] = {"trapezoid", "trapezoid_x", "simpson"};
__declspec(dllexport) int WINAPI MdCallBack12(int function, XLOPER12 *result,
                                             int count, XLOPER12 **args);
int WINAPI MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args) {
    static XCHAR module[] = {7, 'h', 'a', 'r', 'n', 'e', 's', 's'};
    if (function == xlGetName) {
        result->xltype = xltypeStr; result->val.str = module;
    } else if (function == xlfRegister) {
        ++registrations;
        check(count == 12, "registration argument count");
        if (count == 12) {
            check(registrations <= (int)ROW_COUNT, "registration count within rows");
            const Expected *row = &expected_rows[registrations <= (int)ROW_COUNT ? registrations - 1 : 0];
            check(text_is(args[1], row->name), "export name");
            check(text_is(args[2], row->types), "thread safe type text");
            check(text_is(args[3], row->id), "Excel name");
            check(text_is(args[6], L"ricemath quad"), "category");
            check(text_is(args[9], row->help), "function help");
        }
        result->xltype = xltypeNum; result->val.num = 1;
    } else if (function == xlCoerce) {
        check(count == 2 && args[1]->val.w == xltypeMulti, "coerce multi");
        if (coerce_failure != 0) { return 1; }
        *result = *args[0];
    } else if (function == xlFree) { ++frees;
    } else if (function != xlfUnregister) { check(0, "unexpected callback"); }
    return xlretSuccess;
}
static FARPROC export_of(HMODULE library, const char *name) {
    char symbol[96];
    if (snprintf(symbol, sizeof symbol, "xll_%s", name) <= 0) { return NULL; }
    return GetProcAddress(library, symbol);
}
static void check_coverage(HMODULE library) {
    for (size_t i = 0; i < sizeof in_scope / sizeof in_scope[0]; ++i) {
        int found = export_of(library, in_scope[i]) != NULL;
        if (!found) { fprintf(stderr, "missing UDF row for export rm_quad_%s\n", in_scope[i]); }
        check(found, "every C export in scope has a UDF row");
    }
}
static void check_bits(const XLOPER12 *answer, double expected, const char *message) {
    check(answer->xltype == xltypeNum && bits_of(answer->val.num) == bits_of(expected), message);
}
#include "docs.c" // NOLINT(bugprone-suspicious-include): docs.c is part of this harness unit
static void check_new_udfs(HMODULE library) {
    ReplaySampledX trapezoid_x = NULL; ReplaySampled simpson = NULL;
    FARPROC address = export_of(library, "trapezoid_x"); memcpy((void *)&trapezoid_x, (const void *)&address, sizeof address);
    address = export_of(library, "simpson"); memcpy((void *)&simpson, (const void *)&address, sizeof address);
    check(trapezoid_x != NULL && simpson != NULL, "new exports");
    if (trapezoid_x == NULL || simpson == NULL) { return; }
    const double xs[] = {0, 1, 3, 4, 6}; const double ys[] = {1, -3, 7, 2, 5};
    XLOPER12 x_cells[5] = {0}; XLOPER12 y_cells[5] = {0}; XLOPER12 x_range = {0}; XLOPER12 y_range = {0};
    make_range(&x_range, x_cells, xs, 5); make_range(&y_range, y_cells, ys, 5);
    double expected = 0;
    check(rm_quad_trapezoid_x(xs, ys, 5, &expected, NULL) == RM_QUAD_OK, "C reference trapezoid_x");
    check_bits(trapezoid_x(&x_range, &y_range), expected, "trapezoid_x equal bits");
    check(rm_quad_simpson(ys, 5, 0.5, &expected, NULL) == RM_QUAD_OK, "C reference simpson");
    check_bits(simpson(&y_range, 0.5), expected, "simpson equal bits");
    const XLOPER12 *answer = simpson(&y_range, NAN);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "simpson invalid spacing");
    y_range.val.array.rows = 4;
    answer = trapezoid_x(&x_range, &y_range);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "trapezoid_x count mismatch");
}
int main(int argc, char **argv) {
    check(argc >= 2, "XLL path required");
    if (argc < 2) { return 1; }
    wchar_t path[32768];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 32768) == 0) { return 1; }
    HMODULE library = LoadLibraryW(path);
    check(library != NULL, "load XLL");
    if (library == NULL) { return 1; }
    int (WINAPI *open_addin)(void) = NULL;
    int (WINAPI *close_addin)(void) = NULL;
    XLOPER12 *(WINAPI *trapezoid)(XLOPER12 *, double) = NULL;
#define LOAD(target, name) do { FARPROC address = GetProcAddress(library, name); memcpy((void *)&(target), (const void *)&address, sizeof(target)); } while (0)
    LOAD(open_addin, "xlAutoOpen"); LOAD(close_addin, "xlAutoClose"); LOAD(trapezoid, "xll_trapezoid");
#undef LOAD
    check(open_addin != NULL && close_addin != NULL && trapezoid != NULL, "exports");
    if (open_addin == NULL || close_addin == NULL || trapezoid == NULL) { return 1; }
    check(open_addin() == 1 && registrations == (int)ROW_COUNT, "register every row once");
    XLOPER12 cells[4] = {0};
    const double samples[] = {1, -3, 7, 2};
    for (size_t i = 0; i < 4; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = samples[i]; }
    XLOPER12 input = {.val.array = {cells, 2, 2}, .xltype = xltypeMulti};
    double expected = 0;
    check(rm_quad_trapezoid(samples, 4, 0.25, &expected, NULL) == RM_QUAD_OK, "C reference");
    const XLOPER12 *answer = trapezoid(&input, 0.25);
    uint64_t actual_bits = 0; uint64_t expected_bits = 0;
    memcpy(&actual_bits, &answer->val.num, sizeof actual_bits);
    memcpy(&expected_bits, &expected, sizeof expected_bits);
    check(answer->xltype == xltypeNum && actual_bits == expected_bits, "row-major equal bits");
    answer = trapezoid(&input, NAN);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "C invalid spacing");
    set_cell(&cells[3], xltypeNum, INFINITY); answer = trapezoid(&input, 1);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "C invalid sample");
    set_cell(&cells[3], xltypeNum, samples[3]);
    input.val.array.rows = 0;
    answer = trapezoid(&input, 1);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "empty samples");
    input.val.array.rows = 2; set_cell(&cells[3], xltypeStr, 0);
    answer = trapezoid(&input, 1);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrValue, "nonnumeric cell");
    coerce_failure = 1; answer = trapezoid(&input, 1);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrValue, "coerce failure");
    check(frees == 6, "free module name and each coerced array");
    coerce_failure = 0;
    check_coverage(library);
    check_new_udfs(library);
    check_docs(library);
    check(argc >= 3, "results file path required");
    if (argc >= 3) { replay_results(library, argv[2]); }
    check(close_addin() == 1, "close");
    check(FreeLibrary(library) != 0, "unload");
    printf("XLL harness: %d failures, %d registration(s)\n", failures, registrations);
    return failures != 0;
}
