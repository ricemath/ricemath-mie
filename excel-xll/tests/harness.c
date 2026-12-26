#include <stddef.h>
#ifdef __clang__
#include <__stddef_size_t.h>
#endif
/* Console host: registration and bit-for-bit C ABI checks, without Excel. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnt.h>
#include <winnls.h>
#include <stdint.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_mie.h"
static int failures;
static const unsigned char udf_marks[] = {
#define UDF(func, id, shape, help) 1,
#include "udf_list.h"
#undef UDF
#define UDFU(func, id, shape, help) 1,
#include "udf_list_u.h"
#undef UDFU
};
#define UDF_COUNT (sizeof(udf_marks) / sizeof(udf_marks[0]))
static unsigned registered[UDF_COUNT];
static void check(int ok) { if (!ok) { ++failures; } }
static int equal_text(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; } }
    return 1;
}
static void registration(XLOPER12 **args) {
    static const struct { const char *proc; const char *types; const char *name; const char *arguments; const char *help; } rows[] = {
#define UDF(func, id, shape, help) {"xll_" #func, TYPE_##shape, "MIE." #id, ARGS_##shape, help},
#include "udf_list.h"
#undef UDF
#define UDFU(func, id, shape, help) {"xll_" #func "_u", TYPE_##shape, "MIE." #id "_U", ARGS_##shape, help},
#include "udf_list_u.h"
#undef UDFU
    };
    unsigned matches = 0;
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        if (equal_text(args[1], rows[i].proc)) {
            check(equal_text(args[2], rows[i].types) && equal_text(args[3], rows[i].name));
            check(equal_text(args[4], rows[i].arguments) && args[5]->xltype == xltypeNum && args[5]->val.num == 1);
            check(equal_text(args[6], "ricemath mie") && equal_text(args[9], rows[i].help));
            ++registered[i]; ++matches;
        }
    }
    check(matches == 1);
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR name[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
    if (fn == xlGetName) {
        if (count != 0 || args != NULL || out == NULL) { ++failures; return 1; }
        out->xltype = xltypeStr; out->val.str = name; return xlretSuccess;
    }
    if (fn == xlFree) { return xlretSuccess; }
    if (fn == xlCoerce) {
        if (count != 2 || args[0] == NULL || (args[0]->xltype & xltypeMask) != xltypeMulti) { return 1; }
        *out = *args[0]; return xlretSuccess;
    }
    if (fn == xlfRegister && count == 10) { registration(args); out->xltype = xltypeNum; out->val.num = 1; return xlretSuccess; }
    fprintf(stderr, "callback fn %d count %d\n", fn, count); ++failures; return 1;
}
static FARPROC symbol(HMODULE module, const char *name) {
    FARPROC proc = GetProcAddress(module, name); check(proc != NULL); return proc;
}
static void test_count(HMODULE module, const char *name, int32_t (*core)(double, size_t *, rm_mie_error_detail *)) {
    XLOPER12 *(*udf)(double) = NULL; FARPROC proc = symbol(module, name);
    memcpy((void *)&udf, (const void *)&proc, sizeof(udf)); if (udf == NULL) { return; }
    size_t expected = 0; check(core(2, &expected, NULL) == 0);
    const XLOPER12 *out = udf(2); check(out->xltype == xltypeNum && out->val.num == (double)expected);
    out = udf(-1); check(out->xltype == xltypeErr && out->val.err == xlerrNum);
}
static void test_coeff(HMODULE module, const char *name, int32_t (*core)(double, rm_mie_complex, rm_mie_complex *, size_t, rm_mie_complex *, size_t, size_t *, rm_mie_error_detail *)) {
    XLOPER12 *(*udf)(double, XLOPER12 *) = NULL; FARPROC proc = symbol(module, name);
    memcpy((void *)&udf, (const void *)&proc, sizeof(udf)); if (udf == NULL) { return; }
    XLOPER12 cells[2] = {{.val.num = 1.5, .xltype = xltypeNum}, {.val.num = 0.1, .xltype = xltypeNum}};
    XLOPER12 m = {.val.array = {cells, 1, 2}, .xltype = xltypeMulti};
    rm_mie_complex a[32]; rm_mie_complex b[32]; size_t n = 0;
    check(core(2, (rm_mie_complex){1.5, 0.1}, a, 32, b, 32, &n, NULL) == 0);
    const XLOPER12 *out = udf(2, &m);
    check(out->xltype == xltypeMulti && out->val.array.rows == (int)n && out->val.array.columns == 4);
    if (out->xltype == xltypeMulti && out->val.array.rows == (int)n && out->val.array.columns == 4 && out->val.array.lparray != NULL && n <= 32) {
        for (size_t i = 0; i < n; ++i) {
            const double expected[4] = {a[i].re, a[i].im, b[i].re, b[i].im};
            for (size_t j = 0; j < 4; ++j) {
                const XLOPER12 *cell = &out->val.array.lparray[4 * i + j];
                uint64_t actual_bits = 0; uint64_t expected_bits = 0;
                memcpy(&actual_bits, &cell->val.num, sizeof(actual_bits)); memcpy(&expected_bits, &expected[j], sizeof(expected_bits));
                check(cell->xltype == xltypeNum && actual_bits == expected_bits);
            }
        }
    }
    out = udf(-1, &m); check(out->xltype == xltypeErr && out->val.err == xlerrNum);
    XLOPER12 owned_cells[2] = {{.val.num = 1.5, .xltype = xltypeNum | 0x1000}, {.val.num = 0.1, .xltype = xltypeNum}};
    XLOPER12 owned_m = {.val.array = {owned_cells, 1, 2}, .xltype = xltypeMulti | 0x1000};
    out = udf(2, &owned_m); check(out->xltype == xltypeMulti);
    m.val.array.columns = 1; out = udf(2, &m); check(out->xltype == xltypeErr && out->val.err == xlerrNum);
    out = udf(2, NULL); check(out->xltype == xltypeErr && out->val.err == xlerrValue);
}
/* GCC includes the test helpers. Clang only declares them to avoid include lint exceptions. */
#ifdef __clang__
static int replay(HMODULE module, const char *path);
static void scoped_coverage(HMODULE module);
static void range_edges(HMODULE module);
static int docs_check(HMODULE module);
static void uncertain_reference(HMODULE module);
#else
#include "replay.c"
#include "docs.c"
#include "uncertain.c"
#endif
int main(int argc, char **argv) {
    if (argc < 3) { return 1; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 32768) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path); if (module == NULL) { fprintf(stderr, "LoadLibrary: %lu\n", GetLastError()); return 1; }
    int (WINAPI *open_xll)(void) = NULL; FARPROC proc = symbol(module, "xlAutoOpen");
    memcpy((void *)&open_xll, (const void *)&proc, sizeof(open_xll)); if (open_xll == NULL) { return 1; }
    check(open_xll() == 1);
    for (size_t i = 0; i < UDF_COUNT; ++i) { check(registered[i] == 1); }
    test_count(module, "xll_terms", rm_mie_terms); test_count(module, "xll_work_len", rm_mie_work_len);
    test_coeff(module, "xll_coefficients", rm_mie_coefficients);
    test_coeff(module, "xll_internal_coefficients", rm_mie_internal_coefficients);
    scoped_coverage(module); range_edges(module);
    failures += replay(module, argv[2]);
    uncertain_reference(module);
    failures += docs_check(module);
    check(FreeLibrary(module) != 0); printf("XLL harness: %d failures\n", failures); return failures != 0;
}
