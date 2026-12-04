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

static const rm_entry *find_entry(const char *name)
{
    for (size_t i = 0; i < RM_COUNT; i++) {
        if (strcmp(rm_table[i].name, name) == 0) {
            return &rm_table[i];
        }
    }
    return NULL;
}

/* Check the arguments and return the number of calls; broadcast of a size 1 argument. */
static mwSize check_args(const rm_entry *e, int nrhs, const mxArray *prhs[], int single)
{
    const size_t nargs = strlen(e->kinds);
    mwSize n = 1;
    int have = 0;
    if ((size_t)nrhs != nargs + 1u) {
        fail("invalid_input", "wrong number of arguments");
    }
    for (size_t i = 0; i < nargs; i++) {
        const mxArray *a = prhs[i + 1u];
        if (mxIsComplex(a) || mxIsSparse(a) || (single ? !mxIsSingle(a) : !mxIsDouble(a))) {
            fail("invalid_input", "arguments must be real full arrays of one class");
        }
        const int vec = e->kinds[i] == 'v';
        if (vec && (mxGetNumberOfDimensions(a) != 2 || mxGetM(a) != 3)) {
            fail("invalid_input", "a vector argument must be a 3-by-N array");
        }
        const mwSize cnt = vec ? mxGetN(a) : mxGetNumberOfElements(a);
        if (cnt == 1) {
            continue;
        }
        if (have && cnt != n) {
            fail("invalid_input", "argument sizes do not match");
        }
        n = cnt;
        have = 1;
    }
    return n;
}

static void raise_status(int32_t code, const rm_nbody_error_detail *det)
{
    char text[200];
    const char *kind = rm_nbody_error_kind_name(code);
    (void)snprintf(text, sizeof text, "%s: %s", det->field, det->reason);
    fail(kind != NULL ? kind : "unknown_error", text);
}

static mwSize step_of(char kind, mwSize cnt)
{
    return cnt == 1 ? 0 : (kind == 'v' ? 3 : 1);
}

static void run64(const rm_entry *e, const mxArray *prhs[], mwSize n, double *res)
{
    for (mwSize j = 0; j < n; j++) {
        const double *in[RM_MAXARGS];
        rm_nbody_error_detail det;
        (void)memset(&det, 0, sizeof det);
        for (size_t i = 0; e->kinds[i] != '\0'; i++) {
            const mxArray *a = prhs[i + 1u];
            const mwSize cnt = e->kinds[i] == 'v' ? mxGetN(a) : mxGetNumberOfElements(a);
            in[i] = mxGetPr(a) + step_of(e->kinds[i], cnt) * j;
        }
        const int32_t code = e->call64(in, res + (mwSize)e->outlen * j, &det);
        if (code != 0) {
            raise_status(code, &det);
        }
    }
}

static void run32(const rm_entry *e, const mxArray *prhs[], mwSize n, float *res)
{
    for (mwSize j = 0; j < n; j++) {
        const float *in[RM_MAXARGS];
        rm_nbody_error_detail det;
        (void)memset(&det, 0, sizeof det);
        for (size_t i = 0; e->kinds[i] != '\0'; i++) {
            const mxArray *a = prhs[i + 1u];
            const mwSize cnt = e->kinds[i] == 'v' ? mxGetN(a) : mxGetNumberOfElements(a);
            in[i] = (const float *)mxGetData(a) + step_of(e->kinds[i], cnt) * j;
        }
        const int32_t code = e->call32(in, res + (mwSize)e->outlen * j, &det);
        if (code != 0) {
            raise_status(code, &det);
        }
    }
}

static void command_call(const rm_entry *e, int nrhs, const mxArray *prhs[], mxArray *plhs[])
{
    const int single = nrhs > 1 && mxIsSingle(prhs[1]);
    const mwSize n = check_args(e, nrhs, prhs, single);
    plhs[0] = mxCreateNumericMatrix((mwSize)e->outlen, n, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS,
                                    mxREAL);
    if (single) {
        run32(e, prhs, n, (float *)mxGetData(plhs[0]));
    } else {
        run64(e, prhs, n, mxGetPr(plhs[0]));
    }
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
    } else if (strcmp(name, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix(1, (mwSize)RM_COUNT);
        for (size_t i = 0; i < RM_COUNT; i++) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rm_table[i].name));
        }
    } else {
        const rm_entry *e = find_entry(name);
        if (e == NULL) {
            fail("invalid_input", "unknown function name");
        } else {
            command_call(e, nrhs, prhs, plhs);
        }
    }
}
