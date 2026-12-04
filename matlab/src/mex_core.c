/* MEX gateway over the C library: one entry point, dispatch by name (generated table). */
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_nbody.h"
#include "ricemath_nbody_mex_table.h"

static void fail(const char *kind, const char *text)
{
    char id[64];
    (void)snprintf(id, sizeof id, "ricemath:nbody:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
}

static size_t count_of(char kind, const mxArray *a)
{
    return kind == 'v' ? mxGetN(a) : mxGetNumberOfElements(a);
}

/* Slice calls carry independent lengths; scalars and fixed vectors still broadcast. */
static void slice_args(const rm_entry *e, int nrhs, const mxArray *prhs[], int single,
                       size_t *len)
{
    if ((size_t)nrhs != strlen(e->kinds) + 1u) {
        fail("invalid_input", "wrong number of arguments");
    }
    for (size_t i = 0; e->kinds[i] != '\0'; i++) {
        const mxArray *a = prhs[i + 1u];
        const char k = e->kinds[i];
        len[i] = mxGetNumberOfElements(a);
        if (mxIsComplex(a) || mxIsSparse(a) || (single ? !mxIsSingle(a) : !mxIsDouble(a))) {
            fail("invalid_input", "arguments must be real full arrays of one class");
        }
        if (mxGetNumberOfDimensions(a) != 2 || (mxGetM(a) > 1 && mxGetN(a) > 1) ||
            (k == 'b' && len[i] % 3u != 0u) || (k == 's' && len[i] != 1u)) {
            fail("invalid_input", "expected a vector of complete bodies or a scalar");
        }
        if (k == 'u') {
            const double value = mxGetScalar(a);
            if (len[i] != 1u || !(value >= 0.0 && value < 4294967296.0) ||
                value != (double)(uint32_t)value) {
                fail("invalid_input", "steps must be an integer in [0, 2^32)");
            }
        }
    }
}

static void status(int32_t code, const rm_nbody_error_detail *det)
{
    if (code != 0) {
        char text[200];
        const char *kind = rm_nbody_error_kind_name(code);
        (void)snprintf(text, sizeof text, "%s: %s", det->field, det->reason);
        fail(kind != NULL ? kind : "unknown_error", text);
    }
}

static void slice_call(const rm_entry *e, int nrhs, const mxArray *prhs[], int single,
                       mxArray *plhs[])
{
    size_t len[RM_MAXARGS] = {0};
    const void *in[RM_MAXARGS];
    double empty = 0.0;
    rm_nbody_error_detail det = {0};
    slice_args(e, nrhs, prhs, single, len);
    const size_t count = e->outsize(len);
    for (size_t i = 0; e->kinds[i] != '\0'; i++) {
        in[i] = len[i] == 0u ? &empty : mxGetData(prhs[i + 1u]);
    }
    plhs[0] = mxCreateNumericMatrix((mwSize)count, 1, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS,
                                    mxREAL);
    void *out = count == 0u ? &empty : mxGetData(plhs[0]);
    status((single ? e->call32 : e->call64)(in, len, out, &det), &det);
}

/* Check the arguments and return the number of calls; broadcast of a size 1 argument. */
static size_t check_args(const rm_entry *e, int nrhs, const mxArray *prhs[], int single)
{
    const size_t nargs = strlen(e->kinds);
    size_t n = 1;
    int have = 0;
    if ((size_t)nrhs != nargs + 1u) {
        fail("invalid_input", "wrong number of arguments");
    }
    for (size_t i = 0; i < nargs; i++) {
        const mxArray *a = prhs[i + 1u];
        if (mxIsComplex(a) || mxIsSparse(a) || (single ? !mxIsSingle(a) : !mxIsDouble(a))) {
            fail("invalid_input", "arguments must be real full arrays of one class");
        }
        if (e->kinds[i] == 'v' && (mxGetNumberOfDimensions(a) != 2 || mxGetM(a) != 3)) {
            fail("invalid_input", "a vector argument must be a 3-by-N array");
        }
        const size_t cnt = count_of(e->kinds[i], a);
        if (cnt != 1) {
            if (have && cnt != n) {
                fail("invalid_input", "argument sizes do not match");
            }
            n = cnt;
            have = 1;
        }
    }
    return n;
}

static void run(const rm_entry *e, const mxArray *prhs[], size_t n, int single, void *res)
{
    const size_t size = single ? sizeof(float) : sizeof(double);
    for (size_t j = 0; j < n; j++) {
        const void *in[RM_MAXARGS];
        const size_t len[RM_MAXARGS] = {0};
        rm_nbody_error_detail det;
        (void)memset(&det, 0, sizeof det);
        for (size_t i = 0; e->kinds[i] != '\0'; i++) {
            const mxArray *a = prhs[i + 1u];
            const size_t width = e->kinds[i] == 'v' ? 3u : 1u;
            const size_t step = count_of(e->kinds[i], a) == 1u ? 0u : width;
            in[i] = (const char *)mxGetData(a) + size * step * j;
        }
        char *out = (char *)res + size * e->outlen * j;
        status((single ? e->call32 : e->call64)(in, len, out, &det), &det);
    }
}

static void command_call(const rm_entry *e, int nrhs, const mxArray *prhs[], mxArray *plhs[])
{
    const int single = nrhs > 1 && mxIsSingle(prhs[1]);
    if (e->outlen == 0u) {
        slice_call(e, nrhs, prhs, single, plhs);
        return;
    }
    const size_t n = check_args(e, nrhs, prhs, single);
    plhs[0] = mxCreateNumericMatrix((mwSize)e->outlen, (mwSize)n, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS,
                                    mxREAL);
    run(e, prhs, n, single, mxGetData(plhs[0]));
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nrhs < 1 || !mxIsChar(prhs[0]) || nlhs > 1) {
        fail("invalid_input", "usage: ricemath_nbody_mex(name, arguments...)");
    }
    if (mxGetString(prhs[0], name, sizeof name) != 0) {
        fail("invalid_input", "the name is too long");
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_nbody_version());
        return;
    }
    const int list = strcmp(name, "functions") == 0;
    if (list) {
        plhs[0] = mxCreateCellMatrix(1, (mwSize)RM_COUNT);
    }
    for (size_t i = 0; i < RM_COUNT; i++) {
        if (list) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rm_table[i].name));
        } else if (strcmp(rm_table[i].name, name) == 0) {
            command_call(&rm_table[i], nrhs, prhs, plhs);
            return;
        }
    }
    if (list) {
        return;
    }
    fail("invalid_input", "unknown function name");
}
