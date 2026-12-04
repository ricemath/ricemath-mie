#include <stddef.h>
#if defined(__clang__)
#include <__stddef_size_t.h>
#endif
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdint.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_mie.h"
/* MdCallBack12 uses host order; Excel12v exposes result before count. */
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
static ExcelCallback excel;
static _Thread_local XLOPER12 result;
/* terms(x) <= 10175 for the C API's stated range, rounded up for capacity. */
enum { CAPACITY = 10200 };
static _Thread_local XLOPER12 cells[4 * CAPACITY];
static _Thread_local rm_mie_complex first[CAPACITY], second[CAPACITY];
static XLOPER12 *failure(int32_t code) {
    int32_t kind = rm_mie_error_kind(code);
    result.xltype = xltypeErr;
    result.val.err = kind == RM_MIE_INVALID_INPUT || kind == RM_MIE_NO_VALUE ? xlerrNum : xlerrValue;
    return &result;
}
typedef int32_t (*Count)(double, size_t *, rm_mie_error_detail *);
typedef int32_t (*Coefficients)(double, rm_mie_complex, rm_mie_complex *, size_t, rm_mie_complex *, size_t, size_t *, rm_mie_error_detail *);
static XLOPER12 *count_result(double x, Count core) {
    size_t n = 0; int32_t code = core(x, &n, NULL);
    if (code != 0) { return failure(code); }
    result.xltype = xltypeNum; result.val.num = (double)n; return &result;
}
static XLOPER12 *coefficient_result(double x, XLOPER12 *input, Coefficients core) {
    if (input == NULL || excel == NULL) { return failure(RM_MIE_NULL_POINTER); }
    XLOPER12 multi = {0}; XLOPER12 type = {.val.num = xltypeMulti, .xltype = xltypeNum};
    XLOPER12 *args[] = {input, &type};
    if (excel(xlCoerce, 2, args, &multi) != xlretSuccess) { return failure(RM_MIE_INVALID_INPUT); }
    int32_t code = RM_MIE_INVALID_INPUT; size_t n = 0;
    if ((multi.xltype & xltypeMask) == xltypeMulti && multi.val.array.rows == 1 && multi.val.array.columns == 2 && multi.val.array.lparray != NULL) {
        const XLOPER12 *v = multi.val.array.lparray;
        if ((v[0].xltype & xltypeMask) == xltypeNum && (v[1].xltype & xltypeMask) == xltypeNum) {
            code = core(x, (rm_mie_complex){v[0].val.num, v[1].val.num}, first, CAPACITY, second, CAPACITY, &n, NULL);
        }
    }
    XLOPER12 *free_args[] = {&multi}; (void)excel(xlFree, 1, free_args, NULL);
    if (code != 0) { return failure(code); }
    if (n > CAPACITY) { return failure(RM_MIE_UNKNOWN_ERROR); }
    for (size_t i = 0; i < n; ++i) {
        const double values[] = {first[i].re, first[i].im, second[i].re, second[i].im};
        for (size_t j = 0; j < 4; ++j) { cells[4 * i + j].xltype = xltypeNum; cells[4 * i + j].val.num = values[j]; }
    }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)n; result.val.array.columns = 4; return &result;
}
#define COUNT(func) __declspec(dllexport) XLOPER12 *xll_##func(double x); \
    XLOPER12 *xll_##func(double x) { return count_result(x, rm_mie_##func); }
#define COEFF(func) __declspec(dllexport) XLOPER12 *xll_##func(double x, XLOPER12 *m); \
    XLOPER12 *xll_##func(double x, XLOPER12 *m) { return coefficient_result(x, m, rm_mie_##func); }
#define UDF(func, id, shape, help) shape(func)
#include "udf_list.h"
#undef UDF
static void text(XLOPER12 *out, XCHAR *buffer, const char *source) {
    size_t n = strlen(source);
    if (n > 255) { n = 255; }
    buffer[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)source[i]; }
    out->xltype = xltypeStr; out->val.str = buffer;
}
static int register_udf(XLOPER12 *module, const char *procedure, const char *types, const char *name, const char *arguments, const char *help) {
    XLOPER12 values[9] = {0}; XLOPER12 registered = {0}; XCHAR buffers[9][256];
    const char *strings[] = {procedure, types, name, arguments, "", "ricemath mie", "", "", help};
    XLOPER12 *args[10] = {module};
    for (size_t i = 0; i < 9; ++i) { text(&values[i], buffers[i], strings[i]); args[i + 1] = &values[i]; }
    args[5]->xltype = xltypeNum; args[5]->val.num = 1;
    return excel(xlfRegister, 10, args, &registered) == xlretSuccess && registered.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC proc = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof(proc) == sizeof(excel), "callback pointer size");
    memcpy((void *)&excel, (const void *)&proc, sizeof(excel)); if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(func, id, shape, help) if (!register_udf(&module, "xll_" #func, TYPE_##shape, "MIE." #id, ARGS_##shape, help)) { ok = 0; }
#include "udf_list.h"
#undef UDF
    XLOPER12 *args[] = {&module}; (void)excel(xlFree, 1, args, NULL); return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR name[] = {12, 'r', 'i', 'c', 'e', 'm', 'a', 't', 'h', ' ', 'm', 'i', 'e'};
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return failure(RM_MIE_UNKNOWN_ERROR); }
    result.xltype = xltypeStr; result.val.str = name; return &result;
}
