/* MEX gateway for the tree, tiled and unit functions (rm_nbody_*, ricemath_nbody_x13.h): the .m wrappers check the classes. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "mex.h"
#include "ricemath_nbody_x13.h"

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

static size_t tile_count(const mxArray *a)
{
    const double v = scalar(a);
    if (!(v >= 0.0 && v <= 4294967295.0) || v != (double)(uint32_t)v) {
        mexErrMsgIdAndTxt("ricemath:nbody:invalid_input", "tile must be an integer in range");
    }
    return (size_t)v;
}

static mxArray *column(size_t len, mxClassID cls, const mxArray *copy)
{
    return copy != NULL ? mxDuplicateArray(copy) : mxCreateNumericMatrix((mwSize)len, 1, cls, mxREAL);
}

/* Forces: kind 0 tiled (p1 softening, p2 tile), kind 1 Barnes-Hut (p1 softening, p2 theta). */
static int32_t forces(int kind, const mxArray *const *prhs, mxArray **out, int single, rm_nbody_error_detail *det)
{
    const size_t n = mxGetNumberOfElements(prhs[1]);
    const size_t m = 3u * n;
    int32_t code;
    *out = mxCreateNumericMatrix((mwSize)m, 1, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    if (kind == 0) {
        const size_t tile = tile_count(prhs[5]);
        code = single ? rm_nbody_accelerations_tiled_nhp07_f32((const float *)mxGetData(prhs[1]), n, (const float *)mxGetData(prhs[2]), n, (float)scalar(prhs[4]), tile, (float *)mxGetData(*out), n, det)
                      : rm_nbody_accelerations_tiled_nhp07((const double *)mxGetData(prhs[1]), n, (const double *)mxGetData(prhs[2]), n, scalar(prhs[4]), tile, (double *)mxGetData(*out), n, det);
        return code;
    }
    const size_t cells = 16u * n + 128u;
    const size_t node_size = single ? rm_nbody_tree_node_size_f32() : rm_nbody_tree_node_size();
    const size_t node_align = single ? rm_nbody_tree_node_align_f32() : rm_nbody_tree_node_align();
    void *nodes = malloc(cells * node_size);
    size_t *order = (size_t *)malloc((n + 1u) * sizeof(size_t));
    if (nodes == NULL || order == NULL || node_align > 16u) {
        free(nodes);
        free(order);
        (void)snprintf(det->reason, sizeof det->reason, "out of memory");
        return -1;
    }
    memset(nodes, 0, cells * node_size);
    code = single ? rm_nbody_accelerations_tree_bh86_f32((const float *)mxGetData(prhs[1]), n, (const float *)mxGetData(prhs[2]), n, (float)scalar(prhs[4]), (float)scalar(prhs[5]), nodes, cells, order, n, (float *)mxGetData(*out), n, det)
                  : rm_nbody_accelerations_tree_bh86((const double *)mxGetData(prhs[1]), n, (const double *)mxGetData(prhs[2]), n, scalar(prhs[4]), scalar(prhs[5]), nodes, cells, order, n, (double *)mxGetData(*out), n, det);
    free(nodes);
    free(order);
    return code;
}

/* Units: kind 2 henon (p1..p3 = total_mass, virial_radius, g), kind 3 to_henon, kind 4 to_physical, kind 5 from_physical. */
static int32_t units(int kind, const mxArray *const *prhs, mxArray **plhs, int single, rm_nbody_error_detail *det)
{
    const mxClassID cls = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    const size_t n = mxGetNumberOfElements(prhs[1]);
    const size_t m = 3u * n;
    plhs[0] = mxCreateNumericMatrix(3, 1, cls, mxREAL);
    if (kind == 2) {
        return single ? rm_nbody_henon_units_hm86_f32((float)scalar(prhs[4]), (float)scalar(prhs[5]), (float)scalar(prhs[6]), (float *)mxGetData(plhs[0]), det)
                      : rm_nbody_henon_units_hm86(scalar(prhs[4]), scalar(prhs[5]), scalar(prhs[6]), (double *)mxGetData(plhs[0]), det);
    }
    plhs[1] = column(m, cls, prhs[2]);
    plhs[2] = column(m, cls, prhs[3]);
    if (kind == 3) {
        plhs[3] = column(n, cls, prhs[1]);
        const int32_t code = single ? rm_nbody_to_henon_hm86_f32((float *)mxGetData(plhs[3]), n, (float *)mxGetData(plhs[1]), n, (float *)mxGetData(plhs[2]), n, (float *)mxGetData(plhs[0]), det)
                      : rm_nbody_to_henon_hm86((double *)mxGetData(plhs[3]), n, (double *)mxGetData(plhs[1]), n, (double *)mxGetData(plhs[2]), n, (double *)mxGetData(plhs[0]), det);
        return code;
    }
    if (kind == 4) {
        return single ? rm_nbody_to_physical_f32((float)scalar(prhs[4]), (float)scalar(prhs[5]), (float)scalar(prhs[6]), (float *)mxGetData(plhs[1]), n, (float *)mxGetData(plhs[2]), n, det)
                      : rm_nbody_to_physical(scalar(prhs[4]), scalar(prhs[5]), scalar(prhs[6]), (double *)mxGetData(plhs[1]), n, (double *)mxGetData(plhs[2]), n, det);
    }
    return single ? rm_nbody_from_physical_f32((float)scalar(prhs[4]), (float)scalar(prhs[5]), (float)scalar(prhs[6]), (float *)mxGetData(plhs[1]), n, (float *)mxGetData(plhs[2]), n, det)
                  : rm_nbody_from_physical(scalar(prhs[4]), scalar(prhs[5]), scalar(prhs[6]), (double *)mxGetData(plhs[1]), n, (double *)mxGetData(plhs[2]), n, det);
}

/* outs = ricemath_nbody_x13_mex(kind, mu, pos, vel, p1, p2, p3); kind 0 and 1 take p1 and p2 only. */
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    rm_nbody_error_detail det;
    if (nrhs != 7 || nlhs > 4) {
        mexErrMsgIdAndTxt("ricemath:nbody:invalid_input", "wrong number of arguments");
    }
    const double kd = scalar(prhs[0]);
    if (!(kd >= 0.0 && kd <= 5.0) || kd != (double)(int)kd) {
        mexErrMsgIdAndTxt("ricemath:nbody:invalid_input", "unknown function");
    }
    const int kind = (int)kd;
    const int single = mxIsSingle(prhs[1]);
    const size_t n = mxGetNumberOfElements(prhs[1]);
    if (mxGetNumberOfElements(prhs[2]) != 3u * n ||
        (kind >= 3 && mxGetNumberOfElements(prhs[3]) != 3u * n)) {
        mexErrMsgIdAndTxt("ricemath:nbody:invalid_input", "lengths of mu, pos and vel differ");
    }
    memset(&det, 0, sizeof det);
    const int32_t code = kind < 2 ? forces(kind, prhs, &plhs[0], single, &det)
                                  : units(kind, prhs, plhs, single, &det);
    if (code != 0) {
        raise(code, &det);
    }
}
