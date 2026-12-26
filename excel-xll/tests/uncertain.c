#include <math.h>
/* Checks the _U functions of the XLL against tests/data/uncertain_reference.tsv. */
static XLOPER12 *call_uncertain(HMODULE module, const char *name, const char *shape, const double *v, const double *s) {
    char symbol_name[160]; (void)snprintf(symbol_name, sizeof(symbol_name), "xll_%s_u", name);
    FARPROC proc = GetProcAddress(module, symbol_name); if (proc == NULL) { return NULL; }
    if (strcmp(shape, "U1") == 0) {
        XLOPER12 *(*udf)(double, double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf)); return udf(v[0], s[0]);
    }
    if (strcmp(shape, "U2") == 0) {
        XLOPER12 *(*udf)(double, double, double, double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf)); return udf(v[0], v[1], s[0], s[1]);
    }
    if (strcmp(shape, "U3") == 0) {
        XLOPER12 *(*udf)(double, double, double, double, double, double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf)); return udf(v[0], v[1], v[2], s[0], s[1], s[2]);
    }
    static XLOPER12 value_cells[2] = {{.val.num = 0, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}};
    static XLOPER12 spread_cells[2] = {{.val.num = 0, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}};
    static XLOPER12 row = {.val.array = {value_cells, 1, 2}, .xltype = xltypeMulti};
    static XLOPER12 spread = {.val.array = {spread_cells, 1, 2}, .xltype = xltypeMulti};
    if (strcmp(shape, "UXM") == 0) {
        value_cells[0].val.num = v[1]; value_cells[1].val.num = v[2]; spread_cells[0].val.num = s[1]; spread_cells[1].val.num = s[2];
        XLOPER12 *(*udf)(double, XLOPER12 *, double, XLOPER12 *) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf)); XLOPER12 *result = udf(v[0], &row, s[0], &spread); return result;
    }
    value_cells[0].val.num = v[0]; value_cells[1].val.num = v[1]; spread_cells[0].val.num = s[0]; spread_cells[1].val.num = s[1];
    XLOPER12 *(*udf)(XLOPER12 *, double, XLOPER12 *, double) = NULL; memcpy((void *)&udf, (const void *)&proc, sizeof(udf)); XLOPER12 *result = udf(&row, v[2], &spread, s[2]); return result;
}
static const char *shape_of(const char *name) {
    static const struct { const char *name; const char *shape; } entries[] = {
#define UDFU(func, id, shape, help) {#func, #shape},
#include "udf_list_u.h"
#undef UDFU
    };
    for (size_t i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) { if (strcmp(name, entries[i].name) == 0) { return entries[i].shape; } }
    return NULL;
}
/* One group is the lines of one function at one point; the derivative columns follow the index column. */
static int uncertain_group(HMODULE module, const char *name, const double *v, size_t n, const double *g, size_t ng) {
    char base[96]; (void)snprintf(base, sizeof(base), "%s", name);
    size_t len = strlen(base); int imaginary = 0;
    if (len > 3 && (strcmp(base + len - 3, "_re") == 0 || strcmp(base + len - 3, "_im") == 0)) { imaginary = base[len - 1] == 'm'; base[len - 3] = 0; }
    const char *shape = shape_of(base); if (shape == NULL || n > 3 || ng != n) { return 0; }
    double s[3] = {0}; double expected = 0;
    for (size_t i = 0; i < n; ++i) { s[i] = 0.001 * (fabs(v[i]) + 1.0); expected += (g[i] * s[i]) * (g[i] * s[i]); }
    expected = sqrt(expected);
    const XLOPER12 *out = call_uncertain(module, base, shape, v, s);
    const size_t row = imaginary ? 1U : 0U;
    if (out == NULL || out->xltype != xltypeMulti || out->val.array.columns != 3 || out->val.array.rows <= (int32_t)row) { return 0; }
    const XLOPER12 *cells = &out->val.array.lparray[3 * row];
    return cells[0].xltype == xltypeNum && cells[1].xltype == xltypeNum && cells[2].xltype == xltypeStr &&
        fabs(cells[1].val.num - expected) <= 1e-6 * expected + 1e-12;
}
static void uncertain_reference(HMODULE module) {
    FILE *input = fopen("tests/data/uncertain_reference.tsv", "r");
    if (input == NULL) { fprintf(stderr, "Missing tests/data/uncertain_reference.tsv\n"); ++failures; return; }
    static char line[512]; char previous[512] = ""; char previous_name[96] = ""; double v[3] = {0}; double g[3] = {0}; size_t n = 0; size_t ng = 0; size_t groups = 0;
    while (fgets(line, sizeof(line), input) != NULL) {
        if (line[0] == '#' || line[0] == '\n') { continue; }
        char *context = NULL; const char *name = split_field(line, "\t\r\n", &context); char *inputs = split_field(NULL, "\t\r\n", &context);
        const char *index = split_field(NULL, "\t\r\n", &context); const char *derivative = split_field(NULL, "\t\r\n", &context);
        if (name == NULL || inputs == NULL || index == NULL || derivative == NULL) { ++failures; continue; }
        char key[512]; (void)snprintf(key, sizeof(key), "%s %s", name, inputs);
        if (strcmp(key, previous) != 0) {
            if (previous[0] != 0) { if (!uncertain_group(module, previous_name, v, n, g, ng)) { fprintf(stderr, "XLL uncertain: %s disagrees with the reference\n", previous); ++failures; } ++groups; }
            (void)snprintf(previous, sizeof(previous), "%s", key); (void)snprintf(previous_name, sizeof(previous_name), "%s", name); n = 0; ng = 0;
            char *point = NULL; for (const char *part = split_field(inputs, ";", &point); part != NULL && n < 3; part = split_field(NULL, ";", &point)) { v[n++] = strtod(part, NULL); }
        }
        if (ng < 3) { g[ng++] = strtod(derivative, NULL); }
    }
    if (previous[0] != 0) { if (!uncertain_group(module, previous_name, v, n, g, ng)) { fprintf(stderr, "XLL uncertain: %s disagrees with the reference\n", previous); ++failures; } ++groups; }
    (void)fclose(input); check(groups > 40);
}
