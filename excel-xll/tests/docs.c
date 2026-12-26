/* Checked documentation example; included by the console harness. */
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <minwindef.h>
#include "xll_abi.h"

static int docs_scalar(char *line, size_t capacity, const char *label, const XLOPER12 *out) {
    if (out == NULL || out->xltype != xltypeNum) {
        fprintf(stderr, "XLL example: %s did not return a number\n", label); return 1;
    }
    int n = snprintf(line, capacity, "%s = %.12g", label, out->val.num);
    return n < 0 || (size_t)n >= capacity;
}
static int docs_example(HMODULE module, char lines[4][160]) {
    XLOPER12 *(*extinction)(double, XLOPER12 *) = NULL;
    XLOPER12 *(*asymmetry_udf)(double, XLOPER12 *) = NULL;
    XLOPER12 *(*size_udf)(double, double, double) = NULL;
    FARPROC proc = symbol(module, "xll_q_ext");
    memcpy((void *)&extinction, (const void *)&proc, sizeof(extinction));
    proc = symbol(module, "xll_asymmetry");
    memcpy((void *)&asymmetry_udf, (const void *)&proc, sizeof(asymmetry_udf));
    proc = symbol(module, "xll_size_parameter");
    memcpy((void *)&size_udf, (const void *)&proc, sizeof(size_udf));
    if (extinction == NULL || asymmetry_udf == NULL || size_udf == NULL) { return 1; }
    XLOPER12 cells_m[2] = {{.val.num = 1.5, .xltype = xltypeNum}, {.val.num = 0.1, .xltype = xltypeNum}};
    XLOPER12 m = {.val.array = {cells_m, 1, 2}, .xltype = xltypeMulti};
    int errors = docs_scalar(lines[0], 160, "MIE.Q_EXT(2,{1.5,0.1})", extinction(2, &m));
    errors += docs_scalar(lines[1], 160, "MIE.ASYMMETRY(2,{1.5,0.1})", asymmetry_udf(2, &m));
    errors += docs_scalar(lines[2], 160, "MIE.SIZE_PARAMETER(0.5,0.55,1)", size_udf(0.5, 0.55, 1));
    const XLOPER12 *out = extinction(-1, &m);
    if (out == NULL || out->xltype != xltypeErr || out->val.err != xlerrNum) {
        fprintf(stderr, "XLL example: invalid x did not return #NUM!\n"); return 1;
    }
    (void)snprintf(lines[3], 160, "MIE.Q_EXT(-1,{1.5,0.1}) = #NUM!");
    return errors;
}
static int docs_functions(const char *document) {
    static const char *const names[] = {
#define UDF(func, id, shape, help) "| `MIE." #id "` |",
#include "udf_list.h"
#undef UDF
#define UDFU(func, id, shape, help) "| `MIE." #id "_U` |",
#include "udf_list_u.h"
#undef UDFU
    };
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        const char *found = strstr(document, names[i]);
        if (found == NULL || strstr(found + strlen(names[i]), names[i]) != NULL) {
            fprintf(stderr, "XLL document: expected one function row %s\n", names[i]); return 1;
        }
    }
    return 0;
}
static int docs_policy(const char *document) {
    static const char *const required[] = {
        "64-bit Excel for Windows", "never signed", "D55", "owner steps",
        "Properties", "Unblock", "SmartScreen", "unsigned add-in",
        "no Microsoft SDK", "size checks", "MIT OR Apache-2.0"
    };
    for (size_t i = 0; i < sizeof(required) / sizeof(required[0]); ++i) {
        if (strstr(document, required[i]) == NULL) {
            fprintf(stderr, "XLL document: missing %s\n", required[i]); return 1;
        }
    }
    if (strstr(document, "TODO") != NULL) { fprintf(stderr, "XLL document: unfinished text\n"); return 1; }
    return 0;
}
static int docs_compare(const char *document, const char *const lines[4]) {
    const char *marker = "<!-- expected output of the XLL harness example -->\n```text\n";
    const char *line = strstr(document, marker);
    if (line == NULL) { fprintf(stderr, "XLL document: missing example marker or text block\n"); return 1; }
    line += strlen(marker);
    for (size_t i = 0; i < 4; ++i) {
        const char *end = strchr(line, '\n');
        size_t n = end == NULL ? strlen(line) : (size_t)(end - line);
        if (end == NULL || n != strlen(lines[i]) || memcmp(line, lines[i], n) != 0) {
            fprintf(stderr, "XLL example line %u differs:\n  document: %.*s\n  harness:  %s\n",
                    (unsigned)(i + 1), (int)n, line, lines[i]); return 1;
        }
        line = end + 1;
    }
    if (strncmp(line, "```\n", 4) != 0 && strcmp(line, "```") != 0) {
        fprintf(stderr, "XLL example line 5 differs: expected closing fence, found %.160s\n", line); return 1;
    }
    return 0;
}
static int docs_check(HMODULE module) {
    char lines[4][160] = {{0}};
    if (docs_example(module, lines) != 0) { return 1; }
    for (size_t i = 0; i < 4; ++i) { puts(lines[i]); }
    FILE *file = fopen("docs/excel-xll.md", "rb");
    if (file == NULL) { fprintf(stderr, "XLL document: cannot open docs/excel-xll.md\n"); return 1; }
    char document[65536];
    size_t n = fread(document, 1, sizeof(document) - 1, file);
    int bad = ferror(file) || !feof(file);
    int closed = fclose(file);
    if (bad || closed != 0) { fprintf(stderr, "XLL document: read failed or document too large\n"); return 1; }
    document[n] = '\0';
    const char *const expected[] = {lines[0], lines[1], lines[2], lines[3]};
    return docs_functions(document) + docs_policy(document) + docs_compare(document, expected);
}
