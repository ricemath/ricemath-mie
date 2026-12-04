/* MEX gateway of the ricemath.mie functions: one translation unit over the C library.
 * Commands: 'version', 'functions', 'call' <name> <args...>. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_mie.h"

#define RMX_MAX_IN 16

typedef int32_t (*rmx_fn)(const double *in, double *out, const mxArray *const *v,
                          mxArray **buffers, rm_mie_error_detail *detail);
typedef struct rmx_entry {
    const char *name;
    const char *kinds; /* one letter per argument: r real, c complex, v real vector */
    int out_complex;
    int pair;
    rmx_fn f64;
    rmx_fn f32;
} rmx_entry;

static void fail_text(const char *kind, const char *text)
{
    char id[64];
    (void)snprintf(id, sizeof id, "ricemath:mie:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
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

/* Slice conversion also supplies a non-null pointer for an empty vector. */
static void *rmx_vector(const mxArray *arr, size_t width)
{
    const size_t n = mxGetNumberOfElements(arr);
    void *p = mxCalloc(n ? n : 1U, width);
    for (size_t j = 0; j < n; j++) {
        if (width == sizeof(float)) {
            ((float *)p)[j] = (float)value_at(arr, j, 0);
        } else {
            ((double *)p)[j] = value_at(arr, j, 0);
        }
    }
    return p;
}

static mxArray *rmx_column(const void *p, size_t n, int single)
{
    const mwSize dims[2] = {(mwSize)n, 1};
    mxArray *out = mxCreateNumericArray(2, dims, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS,
                                         mxCOMPLEX);
    for (size_t j = 0; j < n; j++) {
        const double re = single ? (double)((const rm_mie_complex_f32 *)p)[j].re
                                 : ((const rm_mie_complex *)p)[j].re;
        const double im = single ? (double)((const rm_mie_complex_f32 *)p)[j].im
                                 : ((const rm_mie_complex *)p)[j].im;
        store_at(out, j, 0, re);
        store_at(out, j, 1, im);
    }
    return out;
}

#include "ricemath_mie_mex_table.h"

static const rmx_entry *find_entry(const char *name)
{
    for (size_t i = 0; i < RMX_COUNT; i++) {
        if (strcmp(rmx_table[i].name, name) == 0) {
            return &rmx_table[i];
        }
    }
    return NULL;
}

static int same_dims(const mxArray *a, const mxArray *b)
{
    const mwSize nd = mxGetNumberOfDimensions(a);
    if (nd != mxGetNumberOfDimensions(b)) {
        return 0;
    }
    return memcmp(mxGetDimensions(a), mxGetDimensions(b), (size_t)nd * sizeof(mwSize)) == 0;
}

static int check_type(const mxArray *a, char kind)
{
    if (!mxIsNumeric(a) || mxIsSparse(a) || !(mxIsDouble(a) || mxIsSingle(a))) {
        fail_text("invalid_input", "arguments must be double or single arrays");
        return 1;
    }
    if (kind != 'c' && mxIsComplex(a)) {
        fail_text("invalid_input", "a real argument must not be complex");
        return 1;
    }
    if (kind == 'v' && (mxGetNumberOfDimensions(a) > 2 ||
        (mxGetNumberOfElements(a) != 0 && mxGetM(a) != 1 && mxGetN(a) != 1))) {
        fail_text("invalid_input", "slice arguments must be vectors");
        return 1;
    }
    return 0;
}

/* Checks the arguments; sets the shape source and the single flag. Returns 0 when valid. */
static int check_args(const rmx_entry *e, const mxArray *const *args, const mxArray **shape,
                      int *single)
{
    const int slices = strchr(e->kinds, 'v') != NULL;
    *shape = args[slices ? 2 : 0];
    *single = 0;
    for (size_t i = 0; e->kinds[i] != '\0'; i++) {
        const mxArray *a = args[i];
        if (check_type(a, e->kinds[i]) != 0) { return 1; }
        *single = *single || mxIsSingle(a);
        if (e->kinds[i] == 'v') { continue; }
        if ((slices || e->pair) && mxGetNumberOfElements(a) != 1) {
            fail_text("invalid_input", "this function requires scalar arguments");
            return 1;
        }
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

/* Only validity-bit-selected numeric fields are exposed. */
static mxArray *status_detail(int32_t code, const rm_mie_error_detail *d)
{
    const char *fields[] = {"status", "kind_name", "field", "reason", "set"};
    const char *numbers[] = {"expected", "found", "index", "expected_value", "found_value"};
    mxArray *out = mxCreateStructMatrix(1, 1, 5, fields);
    mxSetField(out, 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(out, 0, "kind_name", mxCreateString(rm_mie_error_kind_name(code)));
    mxSetField(out, 0, "field", mxCreateString(d->field));
    mxSetField(out, 0, "reason", mxCreateString(d->reason));
    mxSetField(out, 0, "set", mxCreateDoubleScalar((double)d->set));
    for (unsigned int k = 0; k < 5; k++) {
        if ((d->set & (1U << k)) == 0) { continue; }
        mxArray *value;
        if (k < 3) {
            const uint64_t integers[] = {d->expected, d->found, d->index};
            value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
            (void)memcpy(mxGetData(value), &integers[k], sizeof(uint64_t));
        } else {
            value = mxCreateDoubleScalar(k == 3 ? d->expected_value : d->found_value);
        }
        (void)mxAddField(out, numbers[k]);
        mxSetField(out, 0, numbers[k], value);
    }
    return out;
}

/* Reads element idx of every argument into in[]; a complex argument takes two slots. */
static void gather(const rmx_entry *e, const mxArray *const *args, size_t idx, double *in)
{
    size_t k = 0;
    for (size_t i = 0; e->kinds[i] != '\0'; i++) {
        const mxArray *a = args[i];
        if (e->kinds[i] == 'v') { continue; }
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
        const int32_t code = fn(in, res, args, result, &detail);
        if (code != 0) {
            mxDestroyArray(out);
            result[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
            result[1] = mxCreateDoubleMatrix(0, 0, mxREAL);
            result[2] = status_detail(code, &detail);
            return;
        }
        store_at(out, idx, 0, res[0]);
        if (e->out_complex) {
            store_at(out, idx, 1, res[1]);
        }
    }
    if (e->pair) { mxDestroyArray(out); } else { *result = out; }
    if (result[1] == NULL) { result[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
    result[2] = mxCreateDoubleMatrix(0, 0, mxREAL);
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
    mxArray *cells = mxCreateCellMatrix(1, (mwSize)(RMX_COUNT + 1U));
    for (size_t i = 0; i < RMX_COUNT; i++) {
        mxSetCell(cells, (mwIndex)i, mxCreateString(rmx_table[i].name));
    }
    mxSetCell(cells, (mwIndex)RMX_COUNT, mxCreateString("version"));
    return cells;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char cmd[16];
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], cmd, sizeof cmd) != 0) {
        fail_text("invalid_input", "the first argument must be a command name");
        return;
    }
    if (nlhs > 3) {
        fail_text("invalid_input", "at most three output arguments");
        return;
    }
    if (strcmp(cmd, "version") == 0 || strcmp(cmd, "functions") == 0) {
        if (nrhs != 1 || nlhs > 1) {
            fail_text("invalid_input", "this command takes no inputs and returns one output");
            return;
        }
    }
    plhs[0] = NULL;
    if (strcmp(cmd, "version") == 0) {
        plhs[0] = mxCreateString(rm_mie_version());
    } else if (strcmp(cmd, "functions") == 0) {
        plhs[0] = command_functions();
    } else if (strcmp(cmd, "call") == 0) {
        mxArray *outputs[3] = {NULL, NULL, NULL};
        command_call(nrhs, prhs, outputs);
        plhs[0] = outputs[0];
        for (int k = 1; k < 3; k++) {
            if (k < nlhs) { plhs[k] = outputs[k]; }
            else if (outputs[k] != NULL) { mxDestroyArray(outputs[k]); }
        }
    } else {
        fail_text("invalid_input", "unknown command");
    }
}
