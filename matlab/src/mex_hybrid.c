/* MEX gateway for the hybrid integrators (rm_nbody_hybrid_*): the .m wrappers check the classes. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "mex.h"
#include "ricemath_nbody_hybrid.h"

static void raise(int32_t code, const rm_nbody_error_detail *det)
{
    const char *kind = rm_nbody_error_kind_name(code);
    char id[64];
    (void)snprintf(id, sizeof id, "ricemath:nbody:%s", kind != NULL ? kind : "unknown");
    if (det->field[0] != '\0') {
        mexErrMsgIdAndTxt(id, "invalid input %s: %s", det->field, det->reason);
    }
    mexErrMsgIdAndTxt(id, "status %d: %s", (int)code, det->reason);
}

static double scalar(const mxArray *a)
{
    if (mxGetNumberOfElements(a) != 1u || mxIsComplex(a)) {
        mexErrMsgIdAndTxt("ricemath:nbody:invalid_input", "expected a real scalar");
    }
    return mxGetScalar(a);
}

static uint32_t count(const mxArray *a, double max)
{
    const double v = scalar(a);
    if (!(v >= 0.0 && v <= max) || v != (double)(uint32_t)v) {
        mexErrMsgIdAndTxt("ricemath:nbody:invalid_input", "expected an integer in range");
    }
    return (uint32_t)v;
}

/* [pos, vel, close] = ricemath_nbody_hybrid_mex(method, mu, pos, vel, r_crit, dt, steps, p1, p2, p3) */
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    rm_nbody_error_detail det;
    int32_t code;
    if (nrhs != 10 || nlhs > 3) {
        mexErrMsgIdAndTxt("ricemath:nbody:invalid_input", "wrong number of arguments");
    }
    const int dll = scalar(prhs[0]) == 2.0;
    const int single = mxIsSingle(prhs[1]);
    const mxClassID cls = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    const size_t n = mxGetNumberOfElements(prhs[1]);
    const size_t m = 3u * n;
    if (mxGetNumberOfElements(prhs[2]) != m || mxGetNumberOfElements(prhs[3]) != m ||
        mxGetNumberOfElements(prhs[4]) != n) {
        mexErrMsgIdAndTxt("ricemath:nbody:invalid_input", "lengths of mu, pos, vel and r_crit differ");
    }
    const uint32_t steps = count(prhs[6], 4294967295.0);
    const uint32_t p1 = count(prhs[7], dll ? 255.0 : 65535.0);
    const uint32_t p2 = dll ? count(prhs[8], 255.0) : 0u;
    plhs[0] = mxDuplicateArray(prhs[2]);
    plhs[1] = mxDuplicateArray(prhs[3]);
    plhs[2] = mxCreateNumericMatrix(n, 1, mxDOUBLE_CLASS, mxREAL);
    mxArray *q = mxCreateNumericMatrix(m, 1, cls, mxREAL);
    mxArray *v = mxCreateNumericMatrix(m, 1, cls, mxREAL);
    uint8_t *close = (uint8_t *)calloc(n + 1u, 1u);
    if (close == NULL) {
        mexErrMsgIdAndTxt("ricemath:nbody:invalid_input", "out of memory");
    }
    memset(&det, 0, sizeof det);
    if (single) {
        const float dt = (float)scalar(prhs[5]);
        const float *mu = (const float *)mxGetData(prhs[1]);
        const float *rc = (const float *)mxGetData(prhs[4]);
        float *pos = (float *)mxGetData(plhs[0]);
        float *vel = (float *)mxGetData(plhs[1]);
        float *qd = (float *)mxGetData(q);
        float *vd = (float *)mxGetData(v);
        code = dll ? rm_nbody_hybrid_dll98_f32(mu, n, pos, n, vel, n, rc, n, qd, n, vd, n, close, n,
                                               dt, steps, (uint8_t)p1, (uint8_t)p2,
                                               (float)scalar(prhs[9]), &det)
                   : rm_nbody_hybrid_c99_f32(mu, n, pos, n, vel, n, rc, n, qd, n, vd, n, close, n,
                                             dt, steps, p1, &det);
    } else {
        const double dt = scalar(prhs[5]);
        const double *mu = (const double *)mxGetData(prhs[1]);
        const double *rc = (const double *)mxGetData(prhs[4]);
        double *pos = (double *)mxGetData(plhs[0]);
        double *vel = (double *)mxGetData(plhs[1]);
        double *qd = (double *)mxGetData(q);
        double *vd = (double *)mxGetData(v);
        code = dll ? rm_nbody_hybrid_dll98(mu, n, pos, n, vel, n, rc, n, qd, n, vd, n, close, n, dt,
                                           steps, (uint8_t)p1, (uint8_t)p2, scalar(prhs[9]), &det)
                   : rm_nbody_hybrid_c99(mu, n, pos, n, vel, n, rc, n, qd, n, vd, n, close, n, dt,
                                         steps, p1, &det);
    }
    mxDestroyArray(q);
    mxDestroyArray(v);
    if (code != 0) {
        free(close);
        raise(code, &det);
    }
    double *flag = mxGetPr(plhs[2]);
    for (size_t i = 0; i < n; i++) {
        flag[i] = (double)close[i];
    }
    free(close);
}
