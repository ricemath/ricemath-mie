/* Included by harness.c after the Windows headers and the harness helpers.
 * A host compile (C lint v1 gcc flags) has neither, so the stubs below stand in. */
#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_mie.h"
#include "ricemath_mie_uncertain.h"
#ifndef RICEMATH_XLL_ABI_H
#if defined(_WIN64)
#include "../src/xll_abi.h"
#else
#define RICEMATH_XLL_ABI_H
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xlerrValue = 15, xlerrNum = 36 };
#endif
#endif
#ifndef _WINDOWS_
#if defined(__MINGW32__) || defined(_MSC_VER)
#include <windows.h>
#endif
#endif
#if !defined(_WINDOWS_)
typedef struct HINSTANCE__ *HMODULE;
typedef intptr_t (*FARPROC)(void);
FARPROC GetProcAddress(HMODULE module, const char *name);
static int failures;
static void check(int ok) { if (!ok) { ++failures; } }
static FARPROC symbol(HMODULE module, const char *name) {
    FARPROC proc = GetProcAddress(module, name); check(proc != NULL); return proc;
}
#endif
#if defined(_WINDOWS_)
/* The harness already included string.h, which declares Microsoft strtok_s. */
#define split_field strtok_s
#else
/* Same split as strtok_s: skip leading delimiters and keep a private context.
 * Line fields and hex lists are nested, so one shared strtok cursor would mix them. */
static char *split_field(char *text, const char *delimiters, char **context) {
    if (context == NULL || delimiters == NULL) { return NULL; }
    if (text == NULL) { text = *context; }
    if (text == NULL) { return NULL; }
    text += strspn(text, delimiters);
    if (*text == '\0') { *context = text; return NULL; }
    char *token = text;
    text += strcspn(text, delimiters);
    if (*text != '\0') { *text = '\0'; text += 1; }
    *context = text;
    return token;
}
#endif
static rm_mie_complex replay_work[20400];
static XLOPER12 input_cells[4096];
static XLOPER12 input_array(const double *a, size_t n, size_t offset) {
    for (size_t i = 0; i < n; ++i) { input_cells[offset + i].xltype = xltypeNum; input_cells[offset + i].val.num = a[i]; }
    return (XLOPER12){.val.array = {input_cells + offset, 1, (int32_t)n}, .xltype = xltypeMulti};
}
static int same_bits(double a, double b) {
    uint64_t x = 0; uint64_t y = 0; memcpy(&x, &a, sizeof(x)); memcpy(&y, &b, sizeof(y)); return x == y;
}
static int result_matches(const XLOPER12 *out, const double *values, size_t n, int32_t code) {
    if (out == NULL) { return 0; }
    if (code != 0) { int32_t kind = rm_mie_error_kind(code); return out->xltype == xltypeErr && out->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue); }
    if (n == 1) { return out->xltype == xltypeNum && same_bits(out->val.num, values[0]); }
    if (out->xltype != xltypeMulti || out->val.array.rows != 1 || out->val.array.columns != (int32_t)n || out->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (out->val.array.lparray[i].xltype != xltypeNum || !same_bits(out->val.array.lparray[i].val.num, values[i])) { return 0; } }
    return 1;
}
typedef int32_t (*Check_WS)(double, rm_mie_complex, rm_mie_complex *, size_t, double *, rm_mie_error_detail *);
static XLOPER12 *invoke_WS(FARPROC proc, const double *a, size_t n, Check_WS core, int baseline) {
    if (proc == NULL || n < 3) { return NULL; }
    XLOPER12 *(*udf)(double, XLOPER12 *) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    static XLOPER12 input; input = input_array(a + 1, 2, 0); 
    if (baseline) { double out = {0}; int32_t code = core(a[0], (rm_mie_complex){a[1], a[2]}, replay_work, 20400, &out, NULL); const double expected[] = {out}; check(code == 0 && result_matches(udf(a[0], &input), expected, 1, code)); }
    return udf(a[0], &input);
}
typedef int32_t (*Check_WC)(double, rm_mie_complex, rm_mie_complex *, size_t, rm_mie_complex *, rm_mie_error_detail *);
static XLOPER12 *invoke_WC(FARPROC proc, const double *a, size_t n, Check_WC core, int baseline) {
    if (proc == NULL || n < 3) { return NULL; }
    XLOPER12 *(*udf)(double, XLOPER12 *) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    static XLOPER12 input; input = input_array(a + 1, 2, 0); 
    if (baseline) { rm_mie_complex out = {0}; int32_t code = core(a[0], (rm_mie_complex){a[1], a[2]}, replay_work, 20400, &out, NULL); const double expected[] = {out.re, out.im}; check(code == 0 && result_matches(udf(a[0], &input), expected, 2, code)); }
    return udf(a[0], &input);
}
typedef int32_t (*Check_AS)(double, rm_mie_complex, double, rm_mie_complex *, size_t, double *, rm_mie_error_detail *);
static XLOPER12 *invoke_AS(FARPROC proc, const double *a, size_t n, Check_AS core, int baseline) {
    if (proc == NULL || n < 4) { return NULL; }
    XLOPER12 *(*udf)(double, XLOPER12 *, double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    static XLOPER12 input; input = input_array(a + 1, 2, 0); 
    if (baseline) { double out = {0}; int32_t code = core(a[0], (rm_mie_complex){a[1], a[2]}, a[3], replay_work, 20400, &out, NULL); const double expected[] = {out}; check(code == 0 && result_matches(udf(a[0], &input, a[3]), expected, 1, code)); }
    return udf(a[0], &input, a[3]);
}
typedef int32_t (*Check_AC)(double, rm_mie_complex, double, rm_mie_complex *, size_t, rm_mie_complex *, rm_mie_error_detail *);
static XLOPER12 *invoke_AC(FARPROC proc, const double *a, size_t n, Check_AC core, int baseline) {
    if (proc == NULL || n < 4) { return NULL; }
    XLOPER12 *(*udf)(double, XLOPER12 *, double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    static XLOPER12 input; input = input_array(a + 1, 2, 0); 
    if (baseline) { rm_mie_complex out = {0}; int32_t code = core(a[0], (rm_mie_complex){a[1], a[2]}, a[3], replay_work, 20400, &out, NULL); const double expected[] = {out.re, out.im}; check(code == 0 && result_matches(udf(a[0], &input, a[3]), expected, 2, code)); }
    return udf(a[0], &input, a[3]);
}
typedef int32_t (*Check_XM)(double, rm_mie_complex, double *, rm_mie_error_detail *);
static XLOPER12 *invoke_XM(FARPROC proc, const double *a, size_t n, Check_XM core, int baseline) {
    if (proc == NULL || n < 3) { return NULL; }
    XLOPER12 *(*udf)(double, XLOPER12 *) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    static XLOPER12 input; input = input_array(a + 1, 2, 0); 
    if (baseline) { double out = {0}; int32_t code = core(a[0], (rm_mie_complex){a[1], a[2]}, &out, NULL); const double expected[] = {out}; check(code == 0 && result_matches(udf(a[0], &input), expected, 1, code)); }
    return udf(a[0], &input);
}
typedef int32_t (*Check_REL)(rm_mie_complex, double, rm_mie_complex *, rm_mie_error_detail *);
static XLOPER12 *invoke_REL(FARPROC proc, const double *a, size_t n, Check_REL core, int baseline) {
    if (proc == NULL || n < 3) { return NULL; }
    XLOPER12 *(*udf)(XLOPER12 *, double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    static XLOPER12 input; input = input_array(a, 2, 0); 
    if (baseline) { rm_mie_complex out = {0}; int32_t code = core((rm_mie_complex){a[0], a[1]}, a[2], &out, NULL); const double expected[] = {out.re, out.im}; check(code == 0 && result_matches(udf(&input, a[2]), expected, 2, code)); }
    return udf(&input, a[2]);
}
typedef int32_t (*Check_ONE)(double, double *, rm_mie_error_detail *);
static XLOPER12 *invoke_ONE(FARPROC proc, const double *a, size_t n, Check_ONE core, int baseline) {
    if (proc == NULL || n < 1) { return NULL; }
    XLOPER12 *(*udf)(double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    if (baseline) { double out = {0}; int32_t code = core(a[0], &out, NULL); const double expected[] = {out}; check(code == 0 && result_matches(udf(a[0]), expected, 1, code)); }
    return udf(a[0]);
}
typedef int32_t (*Check_TWO)(double, double, double *, rm_mie_error_detail *);
static XLOPER12 *invoke_TWO(FARPROC proc, const double *a, size_t n, Check_TWO core, int baseline) {
    if (proc == NULL || n < 2) { return NULL; }
    XLOPER12 *(*udf)(double, double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    if (baseline) { double out = {0}; int32_t code = core(a[0], a[1], &out, NULL); const double expected[] = {out}; check(code == 0 && result_matches(udf(a[0], a[1]), expected, 1, code)); }
    return udf(a[0], a[1]);
}
typedef int32_t (*Check_THREE)(double, double, double, double *, rm_mie_error_detail *);
static XLOPER12 *invoke_THREE(FARPROC proc, const double *a, size_t n, Check_THREE core, int baseline) {
    if (proc == NULL || n < 3) { return NULL; }
    XLOPER12 *(*udf)(double, double, double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    if (baseline) { double out = {0}; int32_t code = core(a[0], a[1], a[2], &out, NULL); const double expected[] = {out}; check(code == 0 && result_matches(udf(a[0], a[1], a[2]), expected, 1, code)); }
    return udf(a[0], a[1], a[2]);
}
typedef int32_t (*Check_MEAN)(const double *, size_t, const double *, size_t, rm_mie_complex, rm_mie_complex *, size_t, double *, rm_mie_error_detail *);
static XLOPER12 *invoke_MEAN(FARPROC proc, const double *a, size_t n, Check_MEAN core, int baseline) {
    if (proc == NULL || n < 5) { return NULL; }
    XLOPER12 *(*udf)(XLOPER12 *, XLOPER12 *, XLOPER12 *) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    size_t nx = (n - 3) / 2; if (nx > 1024 || a[2] != (double)nx) { return NULL; } static XLOPER12 input; input = input_array(a, 2, 0); static XLOPER12 xs; xs = input_array(a + 3, nx, 2); static XLOPER12 weights; weights = input_array(a + 3 + nx, n - 3 - nx, 2 + nx); 
    if (baseline) { double out = {0}; int32_t code = core(a + 3, nx, a + 3 + nx, n - 3 - nx, (rm_mie_complex){a[0], a[1]}, replay_work, 20400, &out, NULL); const double expected[] = {out}; check(code == 0 && result_matches(udf(&xs, &weights, &input), expected, 1, code)); }
    return udf(&xs, &weights, &input);
}
/* Uncertain forms: the result has `rows` rows of {value, std_dev, note}; an error maps as for a plain form. */
static int measured_matches(const XLOPER12 *out, const rm_measured_out *expected, size_t rows, int32_t code) {
    if (code != 0) { return result_matches(out, NULL, 0, code); }
    if (out == NULL || out->xltype != xltypeMulti || out->val.array.rows != (int32_t)rows || out->val.array.columns != 3 || out->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < rows; ++i) {
        const XLOPER12 *c = out->val.array.lparray + 3 * i;
        if (c[0].xltype != xltypeNum || c[1].xltype != xltypeNum || c[2].xltype != xltypeNum) { return 0; }
        if (!same_bits(c[0].val.num, expected[i].value) || !same_bits(c[1].val.num, expected[i].std_dev) || !same_bits(c[2].val.num, (double)expected[i].note)) { return 0; }
    }
    return 1;
}
typedef int32_t (*Check_UONE)(rm_measured, rm_measured_out *, rm_mie_error_detail *);
static XLOPER12 *invoke_UONE(FARPROC proc, const double *a, size_t n, Check_UONE core, int baseline) {
    if (proc == NULL || n < 2) { return NULL; }
    XLOPER12 *(*udf)(double, double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    if (baseline) { rm_measured_out out = {0}; int32_t code = core((rm_measured){a[0], a[1]}, &out, NULL); check(measured_matches(udf(a[0], a[1]), &out, 1, code)); }
    return udf(a[0], a[1]);
}
typedef int32_t (*Check_UTWO)(rm_measured, rm_measured, rm_measured_out *, rm_mie_error_detail *);
static XLOPER12 *invoke_UTWO(FARPROC proc, const double *a, size_t n, Check_UTWO core, int baseline) {
    if (proc == NULL || n < 4) { return NULL; }
    XLOPER12 *(*udf)(double, double, double, double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    if (baseline) { rm_measured_out out = {0}; int32_t code = core((rm_measured){a[0], a[1]}, (rm_measured){a[2], a[3]}, &out, NULL); check(measured_matches(udf(a[0], a[1], a[2], a[3]), &out, 1, code)); }
    return udf(a[0], a[1], a[2], a[3]);
}
typedef int32_t (*Check_UTHREE)(rm_measured, rm_measured, rm_measured, rm_measured_out *, rm_mie_error_detail *);
static XLOPER12 *invoke_UTHREE(FARPROC proc, const double *a, size_t n, Check_UTHREE core, int baseline) {
    if (proc == NULL || n < 6) { return NULL; }
    XLOPER12 *(*udf)(double, double, double, double, double, double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    if (baseline) { rm_measured_out out = {0}; int32_t code = core((rm_measured){a[0], a[1]}, (rm_measured){a[2], a[3]}, (rm_measured){a[4], a[5]}, &out, NULL); check(measured_matches(udf(a[0], a[1], a[2], a[3], a[4], a[5]), &out, 1, code)); }
    return udf(a[0], a[1], a[2], a[3], a[4], a[5]);
}
typedef int32_t (*Check_UXM)(rm_measured, rm_measured_complex, rm_measured_out *, rm_mie_error_detail *);
static XLOPER12 *invoke_UXM(FARPROC proc, const double *a, size_t n, Check_UXM core, int baseline) {
    if (proc == NULL || n < 6) { return NULL; }
    XLOPER12 *(*udf)(double, double, double, double, double, double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    if (baseline) { rm_measured_out out = {0}; int32_t code = core((rm_measured){a[0], a[1]}, (rm_measured_complex){{a[2], a[3]}, {a[4], a[5]}}, &out, NULL); check(measured_matches(udf(a[0], a[1], a[2], a[3], a[4], a[5]), &out, 1, code)); }
    return udf(a[0], a[1], a[2], a[3], a[4], a[5]);
}
typedef int32_t (*Check_UREL)(rm_measured_complex, rm_measured, rm_measured_complex_out *, rm_mie_error_detail *);
static XLOPER12 *invoke_UREL(FARPROC proc, const double *a, size_t n, Check_UREL core, int baseline) {
    if (proc == NULL || n < 6) { return NULL; }
    XLOPER12 *(*udf)(double, double, double, double, double, double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf));
    if (baseline) { rm_measured_complex_out out = {{0, 0, 0}, {0, 0, 0}}; int32_t code = core((rm_measured_complex){{a[0], a[1]}, {a[2], a[3]}}, (rm_measured){a[4], a[5]}, &out, NULL); const rm_measured_out rows[2] = {out.re, out.im}; check(measured_matches(udf(a[0], a[1], a[2], a[3], a[4], a[5]), rows, 2, code)); }
    return udf(a[0], a[1], a[2], a[3], a[4], a[5]);
}
static XLOPER12 *invoke_COUNT(FARPROC proc, const double *a, size_t n) {
    if (proc == NULL || n != 1) { return NULL; }
    XLOPER12 *(*udf)(double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf)); return udf(a[0]);
}
static XLOPER12 *invoke_COEFF(FARPROC proc, const double *a, size_t n) {
    if (proc == NULL || n != 3) { return NULL; }
    static XLOPER12 input; input = input_array(a + 1, 2, 0);
    XLOPER12 *(*udf)(double, XLOPER12 *) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf)); return udf(a[0], &input);
}
#define CALL_COUNT(func) invoke_COUNT(GetProcAddress(module, "xll_" #func), a, n)
#define CALL_COEFF(func) invoke_COEFF(GetProcAddress(module, "xll_" #func), a, n)
#define CALL_WS(func) invoke_WS(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define CALL_WC(func) invoke_WC(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define CALL_AS(func) invoke_AS(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define CALL_AC(func) invoke_AC(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define CALL_XM(func) invoke_XM(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define CALL_REL(func) invoke_REL(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define CALL_ONE(func) invoke_ONE(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define CALL_TWO(func) invoke_TWO(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define CALL_THREE(func) invoke_THREE(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define CALL_UONE(func) invoke_UONE(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define CALL_UTWO(func) invoke_UTWO(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define CALL_UTHREE(func) invoke_UTHREE(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define CALL_UXM(func) invoke_UXM(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define CALL_UREL(func) invoke_UREL(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define CALL_MEAN(func) invoke_MEAN(GetProcAddress(module, "xll_" #func), a, n, rm_mie_##func, baseline)
#define UDF(func, id, shape, help) \
    static XLOPER12 *call_##func(HMODULE module, const double *a, size_t n, int baseline) { (void)baseline; return CALL_##shape(func); }
#include "../src/udf_list.h"
#undef UDF
static XLOPER12 *invoke(HMODULE module, const char *name, const double *a, size_t n, int baseline) {
    static const struct { const char *name; XLOPER12 *(*call)(HMODULE, const double *, size_t, int); } entries[] = {
#define UDF(func, id, shape, help) {#func, call_##func},
#include "../src/udf_list.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) { if (strcmp(name, entries[i].name) == 0) { return entries[i].call(module, a, n, baseline); } }
    return NULL;
}
static int decode(char *field, double *values, size_t capacity, size_t *n) {
    *n = 0;
    if (strcmp(field, "-") == 0) { return 1; }
    char *context = NULL;
    for (const char *part = split_field(field, ",", &context); part != NULL; part = split_field(NULL, ",", &context)) {
        if (*n >= capacity || strlen(part) != 16 || strspn(part, "0123456789abcdefABCDEF") != 16) { return 0; }
        uint64_t bits = strtoull(part, NULL, 16); memcpy(&values[(*n)++], &bits, sizeof(bits));
    }
    return *n != 0;
}
static int selected_matches(const XLOPER12 *out, const double *expected, size_t n, int32_t code, const char *selection) {
    if (code != 0 || strcmp(selection, "-") == 0) { return result_matches(out, expected, n, code); }
    char *tail = NULL; unsigned long order = strtoul(selection, &tail, 10); char part = 0;
    if (*tail != ':' || strlen(tail) != 2) { return 0; } part = tail[1];
    if (order == 0 || order > INT32_MAX ||
        (part != 'a' && part != 'b') || out == NULL || out->xltype != xltypeMulti ||
        out->val.array.lparray == NULL || out->val.array.rows < (int64_t)order ||
        out->val.array.columns != 4 || n != 3) { return 0; }
    size_t offset = 4 * ((size_t)order - 1) + (part == 'b' ? 2U : 0U);
    const XLOPER12 *cells = out->val.array.lparray;
    return same_bits((double)out->val.array.rows, expected[0]) &&
        cells[offset].xltype == xltypeNum && cells[offset + 1].xltype == xltypeNum &&
        same_bits(cells[offset].val.num, expected[1]) && same_bits(cells[offset + 1].val.num, expected[2]);
}
static int replay_line(HMODULE module, char *line, size_t *skipped) {
    char *fields[9]; char *context = NULL; size_t count = 0;
    for (char *part = split_field(line, "\t\r\n", &context); part != NULL && count < 9; part = split_field(NULL, "\t\r\n", &context)) { fields[count++] = part; }
    if (count != 9 || strcmp(fields[0], "R") != 0) { return 0; }
    if (strcmp(fields[1], "f32") == 0) { ++*skipped; return 1; }
    if (strcmp(fields[1], "f64") != 0) { return 0; }
    char symbol_name[128]; (void)snprintf(symbol_name, sizeof(symbol_name), "xll_%s", fields[2]);
    if (GetProcAddress(module, symbol_name) == NULL) { ++*skipped; return 1; }
    double args[2048]; double expected[4096]; size_t na = 0; size_t ne = 0;
    if (!decode(fields[4], args, 2048, &na) || !decode(fields[7], expected, 4096, &ne)) { return 0; }
    char *end = NULL; long long code = strtoll(fields[6], &end, 10);
    if (*end != 0 || code < 0 || code > INT32_MAX) { return 0; }
    return selected_matches(invoke(module, fields[2], args, na, 0), expected, ne, (int32_t)code, fields[5]);
}
static int replay(HMODULE module, const char *path) {
    FILE *input = fopen(path, "r");
    if (input == NULL) { fprintf(stderr, "Missing results file: %s\n", path); return 1; }
    static char line[65536]; size_t rows = 0; size_t skipped = 0; size_t differences = 0; size_t end = 0; int ended = 0;
    while (fgets(line, sizeof(line), input) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { char *tail = NULL; end = strtoull(line + 4, &tail, 10); if (ended || tail == line + 4 || strspn(tail, "\r\n") != strlen(tail)) { ++differences; } ended = 1; continue; }
        ++rows;
        if (ended || !replay_line(module, line, &skipped)) { if (differences < 10) { fprintf(stderr, "Replay difference at line %llu\n", (unsigned long long)rows); } ++differences; }
    }
    if (ferror(input) || !ended || end != rows || rows == skipped) { ++differences; }
    (void)fclose(input);
    printf("XLL replay: %llu replayed, %llu skipped, %llu differences (%llu R lines)\n", (unsigned long long)(rows - skipped), (unsigned long long)skipped, (unsigned long long)differences, (unsigned long long)rows);
    return differences != 0;
}
static void uncertain_coverage(HMODULE module) {
    /* Independent list of the uncertain forms (the C names without the prefix). Each must be
     * exported, equal the C result bit for bit, and map an invalid input to an Excel error. */
    static const char *const names[] = {
        "anomalous_diffraction_q_abs_u", "anomalous_diffraction_q_ext_u", "cross_section_u", "efficiency_from_cross_section_u",
        "henyey_greenstein_phase_u", "henyey_greenstein_sample_u", "mass_extinction_coefficient_u", "radius_from_size_parameter_u",
        "rayleigh_phase_u", "rayleigh_phase_sample_u", "rayleigh_q_abs_u", "rayleigh_q_back_u", "rayleigh_q_ext_u",
        "rayleigh_q_ext_second_order_u", "rayleigh_q_sca_u", "relative_index_u", "size_parameter_u", "wavelength_from_size_parameter_u",
    };
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        /* Inputs in call order, each followed by a standard deviation. */
        double a[6] = {0.5, 0.01, 1.5, 0.01, 0.1, 0.01}; size_t n = 6;
        if (strncmp(names[i], "henyey_", 7) == 0) { a[0] = 0.3; a[2] = 0.5; }
        if (strncmp(names[i], "rayleigh_phase", 14) == 0) { a[0] = 0.4; n = 2; }
        if (strcmp(names[i], "relative_index_u") == 0) { a[0] = 1.5; a[2] = 0.1; a[4] = 1; }
        if (strstr(names[i], "size_parameter") != NULL || strcmp(names[i], "mass_extinction_coefficient_u") == 0) { a[2] = 0.55; a[4] = 1; }
        int before = failures; const XLOPER12 *out = invoke(module, names[i], a, n, 1);
        if (failures != before) { fprintf(stderr, "C bits differ: rm_mie_%s\n", names[i]); }
        if (out == NULL) { fprintf(stderr, "Missing C export UDF: rm_mie_%s\n", names[i]); ++failures; continue; }
        a[1] = -1; /* A negative standard deviation is invalid for every form. */
        before = failures; out = invoke(module, names[i], a, n, 1);
        if (out == NULL || out->xltype != xltypeErr || failures != before) { fprintf(stderr, "Bad std_dev not an Excel error: rm_mie_%s\n", names[i]); ++failures; }
    }
}
static void scoped_coverage(HMODULE module) {
    /* Independent scope list: deleting a registration row must fail by name. */
    static const char *const names[] = {
        "terms", "work_len", "coefficients", "internal_coefficients", "forward_amplitude", "back_amplitude", "q_ext_optical_theorem", "asymmetry", "q_pr", "q_back", "lidar_ratio", "q_ext", "q_sca", "q_abs", "single_scattering_albedo",
        "amplitude_s1", "amplitude_s2", "mueller_s11", "mueller_s12", "mueller_s33", "mueller_s34", "phase_function", "linear_polarization", "mean_q_ext", "mean_q_sca", "mean_q_abs", "anomalous_diffraction_q_ext",
        "anomalous_diffraction_q_abs", "rayleigh_q_sca", "rayleigh_q_abs", "rayleigh_q_ext", "rayleigh_q_back", "rayleigh_q_ext_second_order", "henyey_greenstein_phase", "henyey_greenstein_sample", "cross_section",
        "efficiency_from_cross_section", "rayleigh_phase", "rayleigh_phase_sample", "size_parameter", "radius_from_size_parameter", "wavelength_from_size_parameter", "mass_extinction_coefficient", "relative_index",
    };
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        double a[] = {0.1, 1.5, 0.01, 0.3, 1}; size_t n = 4;
        if (strcmp(names[i], "relative_index") == 0) { a[0] = 1.5; a[1] = 0.01; a[2] = 1; }
        if (strncmp(names[i], "mean_", 5) == 0) { a[0] = 1.5; a[1] = 0.01; a[2] = 1; a[3] = 0.1; n = 5; }
        if (strncmp(names[i], "henyey_", 7) == 0) { a[1] = 0.3; }
        int before = failures; const XLOPER12 *out = invoke(module, names[i], a, n, 1);
        if (i < 4) { continue; } /* Counts and coefficients have separate tests. */
        if (failures != before) { fprintf(stderr, "C bits differ: rm_mie_%s\n", names[i]); }
        if (out == NULL) { fprintf(stderr, "Missing C export UDF: rm_mie_%s\n", names[i]); ++failures; }
    }
    uncertain_coverage(module);
}
static void range_edges(HMODULE module) {
    XLOPER12 *(*udf)(XLOPER12 *, XLOPER12 *, XLOPER12 *) = NULL; FARPROC proc = symbol(module, "xll_mean_q_ext");
    memcpy((void *)&udf, (const void *)&proc, sizeof(udf)); if (udf == NULL) { return; }
    const double a[] = {0.1, 0.2, 0.3, 0.4}; const double w[] = {1, 2, 3, 4}; const double z[] = {1.5, 0.01};
    XLOPER12 xs = input_array(a, 4, 0); XLOPER12 weights = input_array(w, 4, 4); XLOPER12 m = input_array(z, 2, 8);
    xs.val.array.rows = 2; xs.val.array.columns = 2; double expected = 0;
    check(rm_mie_mean_q_ext(a, 4, w, 4, (rm_mie_complex){1.5, 0.01}, replay_work, 20400, &expected, NULL) == 0);
    check(result_matches(udf(&xs, &weights, &m), &expected, 1, 0));
    weights.val.array.columns = 3; check(result_matches(udf(&xs, &weights, &m), NULL, 0, RM_MIE_INVALID_INPUT));
    check(result_matches(udf(NULL, &weights, &m), NULL, 0, RM_MIE_NULL_POINTER));
}
#if !defined(__MINGW32__) && !defined(_MSC_VER)
/* Host lint has no harness main. Referencing the entry points keeps them live. */
void replay_lint_keep(int (**replay_fn)(HMODULE, const char *),
                      void (**coverage_fn)(HMODULE),
                      void (**edges_fn)(HMODULE));
void replay_lint_keep(int (**replay_fn)(HMODULE, const char *),
                      void (**coverage_fn)(HMODULE),
                      void (**edges_fn)(HMODULE)) {
    if (replay_fn != NULL) { *replay_fn = replay; }
    if (coverage_fn != NULL) { *coverage_fn = scoped_coverage; }
    if (edges_fn != NULL) { *edges_fn = range_edges; }
}
#endif
