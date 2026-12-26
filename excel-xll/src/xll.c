#include <stddef.h>
#ifdef __clang__
#include <__stddef_size_t.h>
#endif
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdint.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_mie.h"
#include "ricemath_mie_uncertain.h"
/* excel-xll/tests/replay.c is a test-harness change only. A host compile of that
 * file has no Windows headers, so the test defines its own XLOPER12 stubs.
 * This translation unit keeps the same signatures and the same results. */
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
static _Thread_local rm_mie_complex work[2 * CAPACITY];
static _Thread_local double sizes[CAPACITY], weights_data[CAPACITY];
static int32_t numbers(XLOPER12 *input, double *out, size_t capacity, size_t *n) {
    if (input == NULL || excel == NULL) { return RM_MIE_NULL_POINTER; }
    XLOPER12 multi = {0}; XLOPER12 type = {.val.num = xltypeMulti, .xltype = xltypeNum};
    XLOPER12 *args[] = {input, &type};
    if (excel(xlCoerce, 2, args, &multi) != xlretSuccess) { return RM_MIE_INVALID_INPUT; }
    int32_t code = RM_MIE_INVALID_INPUT;
    if ((multi.xltype & xltypeMask) == xltypeMulti && multi.val.array.rows > 0 && multi.val.array.columns > 0 && multi.val.array.lparray != NULL) {
        size_t count = (size_t)multi.val.array.rows * (size_t)multi.val.array.columns;
        if (count <= capacity) {
            code = 0; *n = count;
            for (size_t i = 0; i < count; ++i) {
                if ((multi.val.array.lparray[i].xltype & xltypeMask) != xltypeNum) { code = RM_MIE_INVALID_INPUT; break; }
                out[i] = multi.val.array.lparray[i].val.num;
            }
        }
    }
    XLOPER12 *free_args[] = {&multi}; (void)excel(xlFree, 1, free_args, NULL); return code;
}
static int32_t index_input(XLOPER12 *input, rm_mie_complex *m) {
    double values[2] = {0}; size_t n = 0; int32_t code = numbers(input, values, 2, &n);
    if (code != 0) { return code; }
    if (n != 2) { return RM_MIE_INVALID_INPUT; }
    *m = (rm_mie_complex){values[0], values[1]}; return 0;
}
static XLOPER12 *scalar_result(int32_t code, double out) {
    if (code != 0) { return failure(code); }
    result.xltype = xltypeNum; result.val.num = out; return &result;
}
static XLOPER12 *complex_result(int32_t code, rm_mie_complex out) {
    if (code != 0) { return failure(code); }
    cells[0].xltype = xltypeNum; cells[0].val.num = out.re;
    cells[1].xltype = xltypeNum; cells[1].val.num = out.im;
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = 2; return &result;
}
typedef int32_t (*Core_WS)(double, rm_mie_complex, rm_mie_complex *, size_t, double *, rm_mie_error_detail *);
static XLOPER12 *result_WS(double x, XLOPER12 *input, Core_WS core) {
    rm_mie_complex m = {0}; int32_t code = index_input(input, &m); if (code != 0) { return failure(code); }
    double out = {0}; int32_t status = core(x, m, work, (size_t)2 * CAPACITY, &out, NULL); return scalar_result(status, out);
}
#define WS(func) __declspec(dllexport) XLOPER12 *xll_##func(double x, XLOPER12 *input); \
    XLOPER12 *xll_##func(double x, XLOPER12 *input) { return result_WS(x, input, rm_mie_##func); }
typedef int32_t (*Core_WC)(double, rm_mie_complex, rm_mie_complex *, size_t, rm_mie_complex *, rm_mie_error_detail *);
static XLOPER12 *result_WC(double x, XLOPER12 *input, Core_WC core) {
    rm_mie_complex m = {0}; int32_t code = index_input(input, &m); if (code != 0) { return failure(code); }
    rm_mie_complex out = {0}; int32_t status = core(x, m, work, (size_t)2 * CAPACITY, &out, NULL); return complex_result(status, out);
}
#define WC(func) __declspec(dllexport) XLOPER12 *xll_##func(double x, XLOPER12 *input); \
    XLOPER12 *xll_##func(double x, XLOPER12 *input) { return result_WC(x, input, rm_mie_##func); }
typedef int32_t (*Core_AS)(double, rm_mie_complex, double, rm_mie_complex *, size_t, double *, rm_mie_error_detail *);
static XLOPER12 *result_AS(double x, XLOPER12 *input, double mu, Core_AS core) {
    rm_mie_complex m = {0}; int32_t code = index_input(input, &m); if (code != 0) { return failure(code); }
    double out = {0}; int32_t status = core(x, m, mu, work, (size_t)2 * CAPACITY, &out, NULL); return scalar_result(status, out);
}
#define AS(func) __declspec(dllexport) XLOPER12 *xll_##func(double x, XLOPER12 *input, double mu); \
    XLOPER12 *xll_##func(double x, XLOPER12 *input, double mu) { return result_AS(x, input, mu, rm_mie_##func); }
typedef int32_t (*Core_AC)(double, rm_mie_complex, double, rm_mie_complex *, size_t, rm_mie_complex *, rm_mie_error_detail *);
static XLOPER12 *result_AC(double x, XLOPER12 *input, double mu, Core_AC core) {
    rm_mie_complex m = {0}; int32_t code = index_input(input, &m); if (code != 0) { return failure(code); }
    rm_mie_complex out = {0}; int32_t status = core(x, m, mu, work, (size_t)2 * CAPACITY, &out, NULL); return complex_result(status, out);
}
#define AC(func) __declspec(dllexport) XLOPER12 *xll_##func(double x, XLOPER12 *input, double mu); \
    XLOPER12 *xll_##func(double x, XLOPER12 *input, double mu) { return result_AC(x, input, mu, rm_mie_##func); }
typedef int32_t (*Core_XM)(double, rm_mie_complex, double *, rm_mie_error_detail *);
static XLOPER12 *result_XM(double x, XLOPER12 *input, Core_XM core) {
    rm_mie_complex m = {0}; int32_t code = index_input(input, &m); if (code != 0) { return failure(code); }
    double out = {0}; int32_t status = core(x, m, &out, NULL); return scalar_result(status, out);
}
#define XM(func) __declspec(dllexport) XLOPER12 *xll_##func(double x, XLOPER12 *input); \
    XLOPER12 *xll_##func(double x, XLOPER12 *input) { return result_XM(x, input, rm_mie_##func); }
typedef int32_t (*Core_REL)(rm_mie_complex, double, rm_mie_complex *, rm_mie_error_detail *);
static XLOPER12 *result_REL(XLOPER12 *input, double n, Core_REL core) {
    rm_mie_complex m = {0}; int32_t code = index_input(input, &m); if (code != 0) { return failure(code); }
    rm_mie_complex out = {0}; int32_t status = core(m, n, &out, NULL); return complex_result(status, out);
}
#define REL(func) __declspec(dllexport) XLOPER12 *xll_##func(XLOPER12 *input, double n); \
    XLOPER12 *xll_##func(XLOPER12 *input, double n) { return result_REL(input, n, rm_mie_##func); }
typedef int32_t (*Core_ONE)(double, double *, rm_mie_error_detail *);
static XLOPER12 *result_ONE(double x, Core_ONE core) {
    double out = {0}; int32_t status = core(x, &out, NULL); return scalar_result(status, out);
}
#define ONE(func) __declspec(dllexport) XLOPER12 *xll_##func(double x); \
    XLOPER12 *xll_##func(double x) { return result_ONE(x, rm_mie_##func); }
typedef int32_t (*Core_TWO)(double, double, double *, rm_mie_error_detail *);
static XLOPER12 *result_TWO(double x, double y, Core_TWO core) {
    double out = {0}; int32_t status = core(x, y, &out, NULL); return scalar_result(status, out);
}
#define TWO(func) __declspec(dllexport) XLOPER12 *xll_##func(double x, double y); \
    XLOPER12 *xll_##func(double x, double y) { return result_TWO(x, y, rm_mie_##func); }
typedef int32_t (*Core_THREE)(double, double, double, double *, rm_mie_error_detail *);
static XLOPER12 *result_THREE(double x, double y, double z, Core_THREE core) {
    double out = {0}; int32_t status = core(x, y, z, &out, NULL); return scalar_result(status, out);
}
#define THREE(func) __declspec(dllexport) XLOPER12 *xll_##func(double x, double y, double z); \
    XLOPER12 *xll_##func(double x, double y, double z) { return result_THREE(x, y, z, rm_mie_##func); }
typedef int32_t (*Core_MEAN)(const double *, size_t, const double *, size_t, rm_mie_complex, rm_mie_complex *, size_t, double *, rm_mie_error_detail *);
static XLOPER12 *result_MEAN(XLOPER12 *xs, XLOPER12 *weights, XLOPER12 *input, Core_MEAN core) {
    rm_mie_complex m = {0}; int32_t code = index_input(input, &m); if (code != 0) { return failure(code); }
    size_t nx = 0; size_t nw = 0; code = numbers(xs, sizes, CAPACITY, &nx); if (code == 0) { code = numbers(weights, weights_data, CAPACITY, &nw); }
    if (code != 0) { return failure(code); }
    double out = {0}; int32_t status = core(sizes, nx, weights_data, nw, m, work, (size_t)2 * CAPACITY, &out, NULL); return scalar_result(status, out);
}
#define MEAN(func) __declspec(dllexport) XLOPER12 *xll_##func(XLOPER12 *xs, XLOPER12 *weights, XLOPER12 *input); \
    XLOPER12 *xll_##func(XLOPER12 *xs, XLOPER12 *weights, XLOPER12 *input) { return result_MEAN(xs, weights, input, rm_mie_##func); }
#define COUNT(func) __declspec(dllexport) XLOPER12 *xll_##func(double x); \
    XLOPER12 *xll_##func(double x) { return count_result(x, rm_mie_##func); }
#define COEFF(func) __declspec(dllexport) XLOPER12 *xll_##func(double x, XLOPER12 *m); \
    XLOPER12 *xll_##func(double x, XLOPER12 *m) { return coefficient_result(x, m, rm_mie_##func); }
/* Uncertain forms: every real input is a value and a standard deviation (two doubles); a complex
 * input is re, re_sd, im, im_sd. The result is one row {value, std_dev, note}; a complex result is
 * two rows (re, im). The note is the C note number; 0 means nothing to report. */
static void measured_row(size_t row, rm_measured_out v) {
    cells[3 * row].xltype = xltypeNum; cells[3 * row].val.num = v.value;
    cells[3 * row + 1].xltype = xltypeNum; cells[3 * row + 1].val.num = v.std_dev;
    cells[3 * row + 2].xltype = xltypeNum; cells[3 * row + 2].val.num = (double)v.note;
}
static XLOPER12 *measured_result(int32_t code, size_t rows) {
    if (code != 0) { return failure(code); }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)rows; result.val.array.columns = 3; return &result;
}
static rm_measured_complex measured_complex(double re, double re_sd, double im, double im_sd) {
    return (rm_measured_complex){{re, re_sd}, {im, im_sd}};
}
typedef int32_t (*Core_UONE)(rm_measured, rm_measured_out *, rm_mie_error_detail *);
static XLOPER12 *result_UONE(double a, double sa, Core_UONE core) {
    rm_measured_out out = {0}; int32_t code = core((rm_measured){a, sa}, &out, NULL);
    if (code == 0) { measured_row(0, out); } return measured_result(code, 1);
}
#define UONE(func) __declspec(dllexport) XLOPER12 *xll_##func(double a, double sa); \
    XLOPER12 *xll_##func(double a, double sa) { return result_UONE(a, sa, rm_mie_##func); }
typedef int32_t (*Core_UTWO)(rm_measured, rm_measured, rm_measured_out *, rm_mie_error_detail *);
static XLOPER12 *result_UTWO(double a, double sa, double b, double sb, Core_UTWO core) {
    rm_measured_out out = {0}; int32_t code = core((rm_measured){a, sa}, (rm_measured){b, sb}, &out, NULL);
    if (code == 0) { measured_row(0, out); } return measured_result(code, 1);
}
#define UTWO(func) __declspec(dllexport) XLOPER12 *xll_##func(double a, double sa, double b, double sb); \
    XLOPER12 *xll_##func(double a, double sa, double b, double sb) { return result_UTWO(a, sa, b, sb, rm_mie_##func); }
typedef int32_t (*Core_UTHREE)(rm_measured, rm_measured, rm_measured, rm_measured_out *, rm_mie_error_detail *);
static XLOPER12 *result_UTHREE(double a, double sa, double b, double sb, double c, double sc, Core_UTHREE core) {
    rm_measured_out out = {0}; int32_t code = core((rm_measured){a, sa}, (rm_measured){b, sb}, (rm_measured){c, sc}, &out, NULL);
    if (code == 0) { measured_row(0, out); } return measured_result(code, 1);
}
#define UTHREE(func) __declspec(dllexport) XLOPER12 *xll_##func(double a, double sa, double b, double sb, double c, double sc); \
    XLOPER12 *xll_##func(double a, double sa, double b, double sb, double c, double sc) { return result_UTHREE(a, sa, b, sb, c, sc, rm_mie_##func); }
typedef int32_t (*Core_UXM)(rm_measured, rm_measured_complex, rm_measured_out *, rm_mie_error_detail *);
static XLOPER12 *result_UXM(double x, double sx, rm_measured_complex m, Core_UXM core) {
    rm_measured_out out = {0}; int32_t code = core((rm_measured){x, sx}, m, &out, NULL);
    if (code == 0) { measured_row(0, out); } return measured_result(code, 1);
}
#define UXM(func) __declspec(dllexport) XLOPER12 *xll_##func(double x, double sx, double re, double sre, double im, double sim); \
    XLOPER12 *xll_##func(double x, double sx, double re, double sre, double im, double sim) { return result_UXM(x, sx, measured_complex(re, sre, im, sim), rm_mie_##func); }
typedef int32_t (*Core_UREL)(rm_measured_complex, rm_measured, rm_measured_complex_out *, rm_mie_error_detail *);
static XLOPER12 *result_UREL(rm_measured_complex m, double n, double sn, Core_UREL core) {
    rm_measured_complex_out out = {0}; int32_t code = core(m, (rm_measured){n, sn}, &out, NULL);
    if (code == 0) { measured_row(0, out.re); measured_row(1, out.im); } return measured_result(code, 2);
}
#define UREL(func) __declspec(dllexport) XLOPER12 *xll_##func(double re, double sre, double im, double sim, double n, double sn); \
    XLOPER12 *xll_##func(double re, double sre, double im, double sim, double n, double sn) { return result_UREL(measured_complex(re, sre, im, sim), n, sn, rm_mie_##func); }
#define UDF(func, id, shape, help) shape(func)
#include "udf_list.h"
#undef UDF
/* Functions with a standard deviation for each input. The result is rows of value, std_dev, note. */
typedef int32_t (*Propagate)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_mie_error_detail *);
enum { NOTE_CHARS = 64 };
static _Thread_local XCHAR note_cells[2][NOTE_CHARS];
static void note_string(XLOPER12 *cell, XCHAR *buffer, const char *source) {
    size_t n = source == NULL ? 0 : strlen(source);
    if (n > NOTE_CHARS - 1) { n = NOTE_CHARS - 1; }
    buffer[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)source[i]; }
    cell->xltype = xltypeStr; cell->val.str = buffer;
}
static XLOPER12 *uncertain_rows(int32_t code, size_t rows, const double *value, const double *spread, const int32_t *note) {
    if (code != 0) { return failure(code); }
    for (size_t r = 0; r < rows; ++r) {
        const int unavailable = (note[r] & 255) == RM_MIE_NOTE_UNAVAILABLE;
        for (size_t j = 0; j < 2; ++j) {
            XLOPER12 *cell = &cells[3 * r + j];
            if (unavailable) { cell->xltype = xltypeErr; cell->val.err = xlerrNA; }
            else { cell->xltype = xltypeNum; cell->val.num = j == 0 ? value[r] : spread[r]; }
        }
        note_string(&cells[3 * r + 2], note_cells[r], note[r] == 0 ? NULL : rm_mie_note_text(note[r]));
    }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)rows; result.val.array.columns = 3; return &result;
}
static XLOPER12 *run_uncertain(Propagate core, size_t rows, const double *value, const double *spread) {
    double out_value[2] = {0}; double out_spread[2] = {0}; int32_t out_note[2] = {0};
    int32_t code = core(value, spread, NULL, out_value, out_spread, out_note, NULL, NULL);
    return uncertain_rows(code, rows, out_value, out_spread, out_note);
}
/* A row of one or two standard deviations; an empty cell counts as 0. */
static int32_t spread_input(XLOPER12 *input, double *out) {
    if (input == NULL || excel == NULL) { return RM_MIE_NULL_POINTER; }
    XLOPER12 multi = {0}; XLOPER12 type = {.val.num = xltypeMulti, .xltype = xltypeNum};
    XLOPER12 *args[] = {input, &type};
    if (excel(xlCoerce, 2, args, &multi) != xlretSuccess) { return RM_MIE_INVALID_INPUT; }
    int32_t code = RM_MIE_INVALID_INPUT;
    if ((multi.xltype & xltypeMask) == xltypeMulti && multi.val.array.rows == 1 && multi.val.array.columns >= 1 && multi.val.array.columns <= 2 && multi.val.array.lparray != NULL) {
        code = 0; out[0] = 0; out[1] = 0;
        for (int32_t i = 0; i < multi.val.array.columns; ++i) {
            const uint32_t kind = multi.val.array.lparray[i].xltype & xltypeMask;
            if (kind == xltypeNum) { out[i] = multi.val.array.lparray[i].val.num; }
            else if (kind != xltypeNil && kind != xltypeMissing) { code = RM_MIE_INVALID_INPUT; }
        }
    }
    XLOPER12 *free_args[] = {&multi}; (void)excel(xlFree, 1, free_args, NULL); return code;
}
#define UXM(func) __declspec(dllexport) XLOPER12 *xll_##func##_u(double x, XLOPER12 *input, double ux, XLOPER12 *spread_row); \
    XLOPER12 *xll_##func##_u(double x, XLOPER12 *input, double ux, XLOPER12 *spread_row) { \
        rm_mie_complex m = {0}; double us[2] = {0}; int32_t code = index_input(input, &m); \
        if (code == 0) { code = spread_input(spread_row, us); } if (code != 0) { return failure(code); } \
        const double v[3] = {x, m.re, m.im}; const double s[3] = {ux, us[0], us[1]}; \
        return run_uncertain(rm_mie_##func##_propagate, 1, v, s); }
#define UREL(func) __declspec(dllexport) XLOPER12 *xll_##func##_u(XLOPER12 *input, double n, XLOPER12 *spread_row, double un); \
    XLOPER12 *xll_##func##_u(XLOPER12 *input, double n, XLOPER12 *spread_row, double un) { \
        rm_mie_complex m = {0}; double us[2] = {0}; int32_t code = index_input(input, &m); \
        if (code == 0) { code = spread_input(spread_row, us); } if (code != 0) { return failure(code); } \
        const double v[3] = {m.re, m.im, n}; const double s[3] = {us[0], us[1], un}; \
        return run_uncertain(rm_mie_##func##_propagate, 2, v, s); }
#define U1(func) __declspec(dllexport) XLOPER12 *xll_##func##_u(double a, double ua); \
    XLOPER12 *xll_##func##_u(double a, double ua) { \
        const double v[1] = {a}; const double s[1] = {ua}; return run_uncertain(rm_mie_##func##_propagate, 1, v, s); }
#define U2(func) __declspec(dllexport) XLOPER12 *xll_##func##_u(double a, double b, double ua, double ub); \
    XLOPER12 *xll_##func##_u(double a, double b, double ua, double ub) { \
        const double v[2] = {a, b}; const double s[2] = {ua, ub}; return run_uncertain(rm_mie_##func##_propagate, 1, v, s); }
#define U3(func) __declspec(dllexport) XLOPER12 *xll_##func##_u(double a, double b, double c, double ua, double ub, double uc); \
    XLOPER12 *xll_##func##_u(double a, double b, double c, double ua, double ub, double uc) { \
        const double v[3] = {a, b, c}; const double s[3] = {ua, ub, uc}; return run_uncertain(rm_mie_##func##_propagate, 1, v, s); }
#define UDFU(func, id, shape, help) shape(func)
#include "udf_list_u.h"
#undef UDFU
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
    static const struct { const char *procedure; const char *types; const char *name; const char *arguments; const char *help; } rows[] = {
#define UDF(func, id, shape, help) {"xll_" #func, TYPE_##shape, "MIE." #id, ARGS_##shape, help},
#include "udf_list.h"
#undef UDF
#define UDFU(func, id, shape, help) {"xll_" #func "_u", TYPE_##shape, "MIE." #id "_U", ARGS_##shape, help},
#include "udf_list_u.h"
#undef UDFU
    };
    int ok = 1;
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        if (!register_udf(&module, rows[i].procedure, rows[i].types, rows[i].name, rows[i].arguments, rows[i].help)) { ok = 0; }
    }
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
