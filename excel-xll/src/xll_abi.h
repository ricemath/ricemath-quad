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
#define DECLARE_sampled(name) XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *y, double dx);
#define DECLARE_sampled_x(name) XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y);
#define DECLARE_vec_x(name) XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x);
#define DECLARE_vec_xy(name) XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y);
#define DECLARE_vec_ydx(name) XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *y, double dx);
#define DECLARE_vec_xab(name) XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, double a, double b);
#define DECLARE_unc_xyu(name) XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, XLOPER12 *u);
#define DECLARE_unc_xyu_work(name) DECLARE_unc_xyu(name)
#define DECLARE_unc_cov(name) DECLARE_unc_xyu(name)
#define DECLARE_unc_common(name) XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *w, XLOPER12 *y, XLOPER12 *u, double c);
#define DECLARE_unc_xyxy(name) XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *ux, XLOPER12 *y, XLOPER12 *uy);
#define DECLARE_unc_peak(name) XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, XLOPER12 *u, double a, double b, double c);
#define UDF(name, id, shape, help) DECLARE_##shape(name)
#include "udf_list.h"
#undef UDF
#endif
