#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
/* Own interoperability declarations, 64-bit Windows only. No Excel SDK used.
 * Layout: a single reference has a 2-byte count, 2 padding bytes and four
 * 4-byte coordinates (20 bytes). The union rounds to 24 for 8-byte alignment;
 * the 4-byte type tag and 4 tail padding bytes give 32 bytes.
 */
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
typedef WCHAR XCHAR;
typedef struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t w;
        int32_t err;
        struct { struct XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
} XLOPER12;
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Windows x64 required");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
enum {
    xltypeNum = 0x0001, xltypeStr = 0x0002, xltypeErr = 0x0010,
    xltypeMulti = 0x0040, xltypeInt = 0x0800,
    xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
    xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
    xlGetName = xlSpecial | 9, xlfRegister = 149, xlfUnregister = 201
};
typedef int (WINAPI *Excel12v)(int, XLOPER12 *, int, XLOPER12 **);
#define XLL_EXPORT __declspec(dllexport)
#define WIDE_INNER(text) L##text
#define WIDE(text) WIDE_INNER(text)
XLL_EXPORT int WINAPI xlAutoOpen(void);
XLL_EXPORT int WINAPI xlAutoClose(void);
XLL_EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
/* Per shape: C signature, Excel type text, argument names and argument help. */
// NOLINTNEXTLINE(bugprone-macro-parentheses): a declaration head cannot be parenthesized
#define XLL_SIG_sampled(name) XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *y, double dx)
// NOLINTNEXTLINE(bugprone-macro-parentheses): a declaration head cannot be parenthesized
#define XLL_SIG_paired(name) XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y)
#define XLL_TYPES_sampled L"QQB$"
#define XLL_TYPES_paired L"QQQ$"
#define XLL_NAMES_sampled L"y,dx"
#define XLL_NAMES_paired L"x,y"
#define XLL_HELP1_sampled L"Sample values on a uniform grid, in sample units; at least one finite value."
#define XLL_HELP1_paired L"Coordinates of the samples, in coordinate units; finite, same count as y."
#define XLL_HELP2_sampled L"Spacing between adjacent samples, in coordinate units; finite."
#define XLL_HELP2_paired L"Sample values, in sample units; finite, same count as x."
#define UDF(name, id, shape, help) XLL_SIG_##shape(name);
#include "udf_list.h"
#undef UDF
#endif
