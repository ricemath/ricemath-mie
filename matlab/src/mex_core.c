/* MEX gateway of the ricemath.mie functions: one translation unit over the C library.
 * Commands: 'version', 'functions', 'call' <name> <args...>. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_mie.h"

#define RMX_MAX_IN 16

typedef int32_t (*rmx_fn)(const double *in, double *out, rm_mie_error_detail *detail);
typedef struct rmx_entry {
    const char *name;
    const char *kinds; /* one letter per argument: r real, c complex */
    int out_complex;
    rmx_fn f64;
    rmx_fn f32;
} rmx_entry;

#include "ricemath_mie_mex_table.h"

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]);

static void fail_text(const char *kind, const char *text)
{
    char id[64];
    (void)snprintf(id, sizeof id, "ricemath:mie:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
}

static const rmx_entry *find_entry(const char *name)
{
    for (size_t i = 0; i < RMX_COUNT; i++) {
        if (strcmp(rmx_table[i].name, name) == 0) {
            return &rmx_table[i];
        }
    }
    return NULL;
}

static double value_at(const mxArray *arr, size_t idx, int imag)
{
    const void *p = imag ? mxGetImagData(arr) : mxGetData(arr);
    if (p == NULL) {
        return 0.0;
    }
    if (mxIsSingle(arr)) {
        const float *f = p;
        return (double)f[idx];
    }
    const double *d = p;
    return d[idx];
}

static void store_at(mxArray *arr, size_t idx, int imag, double v)
{
    void *p = imag ? mxGetImagData(arr) : mxGetData(arr);
    if (mxIsSingle(arr)) {
        float *f = p;
        f[idx] = (float)v;
    } else {
        double *d = p;
        d[idx] = v;
    }
}

static int same_dims(const mxArray *a, const mxArray *b)
{
    const mwSize nd = mxGetNumberOfDimensions(a);
    if (nd != mxGetNumberOfDimensions(b)) {
        return 0;
    }
    return memcmp(mxGetDimensions(a), mxGetDimensions(b), (size_t)nd * sizeof(mwSize)) == 0;
}

/* Checks the arguments; sets the shape source and the single flag. Returns 0 when valid. */
static int check_args(const rmx_entry *e, const mxArray *const *args, const mxArray **shape,
                      int *single)
{
    *shape = args[0];
    *single = 0;
    for (size_t i = 0; e->kinds[i] != '\0'; i++) {
        const mxArray *a = args[i];
        if (!mxIsNumeric(a) || mxIsSparse(a) || !(mxIsDouble(a) || mxIsSingle(a))) {
            fail_text("invalid_input", "arguments must be real double or single arrays");
            return 1;
        }
        if (e->kinds[i] == 'r' && mxIsComplex(a)) {
            fail_text("invalid_input", "a real argument must not be complex");
            return 1;
        }
        *single = *single || mxIsSingle(a);
        if (mxGetNumberOfElements(a) != 1) {
            if (mxGetNumberOfElements(*shape) != 1 && !same_dims(*shape, a)) {
                fail_text("invalid_input", "array arguments must have the same size");
                return 1;
            }
            *shape = a;
        }
    }
    return 0;
}

static void fail_status(const rmx_entry *e, int32_t code, rm_mie_error_detail *d)
{
    char text[256];
    d->field[sizeof d->field - 1U] = '\0';
    d->reason[sizeof d->reason - 1U] = '\0';
    if (d->field[0] != '\0') {
        (void)snprintf(text, sizeof text, "%s: argument %s: %s", e->name, d->field, d->reason);
    } else {
        (void)snprintf(text, sizeof text, "%s: %s", e->name, d->reason);
    }
    fail_text(rm_mie_error_kind_name(code), text);
}

/* Reads element idx of every argument into in[]; a complex argument takes two slots. */
static void gather(const rmx_entry *e, const mxArray *const *args, size_t idx, double *in)
{
    size_t k = 0;
    for (size_t i = 0; e->kinds[i] != '\0'; i++) {
        const mxArray *a = args[i];
        const size_t at = mxGetNumberOfElements(a) == 1 ? 0U : idx;
        in[k++] = value_at(a, at, 0);
        if (e->kinds[i] == 'c') {
            in[k++] = value_at(a, at, 1);
        }
    }
}

static void run_call(const rmx_entry *e, const mxArray *const *args, mxArray **result)
{
    const mxArray *shape = NULL;
    int single = 0;
    if (check_args(e, args, &shape, &single) != 0) {
        return;
    }
    mxArray *out = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                        single ? mxSINGLE_CLASS : mxDOUBLE_CLASS,
                                        e->out_complex ? mxCOMPLEX : mxREAL);
    const size_t count = mxGetNumberOfElements(out);
    const rmx_fn fn = single ? e->f32 : e->f64;
    for (size_t idx = 0; idx < count; idx++) {
        double in[RMX_MAX_IN] = {0.0};
        double res[2] = {0.0, 0.0};
        rm_mie_error_detail detail;
        (void)memset(&detail, 0, sizeof detail);
        gather(e, args, idx, in);
        const int32_t code = fn(in, res, &detail);
        if (code != 0) {
            mxDestroyArray(out);
            fail_status(e, code, &detail);
            return;
        }
        store_at(out, idx, 0, res[0]);
        if (e->out_complex) {
            store_at(out, idx, 1, res[1]);
        }
    }
    *result = out;
}

static void command_call(int nrhs, const mxArray *prhs[], mxArray **result)
{
    char name[96];
    if (nrhs < 2 || !mxIsChar(prhs[1]) || mxGetString(prhs[1], name, sizeof name) != 0) {
        fail_text("invalid_input", "call needs a function name");
        return;
    }
    const rmx_entry *e = find_entry(name);
    if (e == NULL) {
        fail_text("invalid_input", "unknown function name");
        return;
    }
    if ((size_t)(nrhs - 2) != strlen(e->kinds)) {
        fail_text("invalid_input", "wrong number of input arguments");
        return;
    }
    run_call(e, &prhs[2], result);
}

static mxArray *command_functions(void)
{
    mxArray *cells = mxCreateCellMatrix(1, (mwSize)RMX_COUNT);
    for (size_t i = 0; i < RMX_COUNT; i++) {
        mxSetCell(cells, (mwIndex)i, mxCreateString(rmx_table[i].name));
    }
    return cells;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char cmd[16];
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], cmd, sizeof cmd) != 0) {
        fail_text("invalid_input", "the first argument must be a command name");
        return;
    }
    if (nlhs > 1) {
        fail_text("invalid_input", "at most one output argument");
        return;
    }
    plhs[0] = NULL;
    if (strcmp(cmd, "version") == 0) {
        plhs[0] = mxCreateString(rm_mie_version());
    } else if (strcmp(cmd, "functions") == 0) {
        plhs[0] = command_functions();
    } else if (strcmp(cmd, "call") == 0) {
        command_call(nrhs, prhs, &plhs[0]);
    } else {
        fail_text("invalid_input", "unknown command");
    }
}
