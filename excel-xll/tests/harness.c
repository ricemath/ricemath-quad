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
#define UDF(name, id, shape, help) \
            check(text_is(args[1], L"xll_" WIDE(#name)), "export name"); \
            check(text_is(args[2], L"QQB$"), "thread safe type text"); \
            check(text_is(args[3], L"QUAD." WIDE(#id)), "Excel name"); \
            check(text_is(args[6], L"ricemath quad"), "category"); \
            check(text_is(args[9], WIDE(help)), "function help");
#include "udf_list.h"
#undef UDF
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
    check(open_addin() == 1 && registrations == 1, "register exactly once");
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
    check(close_addin() == 1, "close");
    check(FreeLibrary(library) != 0, "unload");
    printf("XLL harness: %d failures, %d registration(s)\n", failures, registrations);
    return failures != 0;
}
