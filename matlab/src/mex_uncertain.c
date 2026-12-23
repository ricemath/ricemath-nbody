/* MEX gateway for the uncertain forms (rm_nbody_*_propagate), double precision only.
   [value, std_dev, note, grad] = ricemath_nbody_uncertain_mex(name, values, std_devs)
   The inputs are independent (no correlation matrix). The .m wrapper checks the arguments. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "mex.h"
#include "ricemath_nbody_uncertain.h"

typedef int32_t (*propagate_fn)(const double *, const double *, const double *, double *, double *,
                                int32_t *, double *, rm_nbody_error_detail *);

typedef struct {
    const char *name;
    size_t inputs;
    size_t outputs;
    propagate_fn call;
} entry;

static const entry TABLE[] = {
    {"hill_radius", 4u, 1u, rm_nbody_hill_radius_propagate},
    {"changeover_weight", 2u, 1u, rm_nbody_changeover_weight_propagate},
    {"changeover_weight_derivative", 2u, 1u, rm_nbody_changeover_weight_derivative_propagate},
    {"mutual_hill_radius", 5u, 1u, rm_nbody_mutual_hill_radius_propagate},
    {"henon_units_hm86", 3u, 3u, rm_nbody_henon_units_hm86_propagate},
};

static const char *kind_name(int32_t code)
{
    switch (code & 255) {
    case 6:
        return "bad_std_dev";
    case 7:
        return "bad_correlation";
    case 8:
        return "unavailable";
    default: {
        const char *kind = rm_nbody_error_kind_name(code);
        return kind != NULL ? kind : "unknown_error";
    }
    }
}

static void raise(const char *name, int32_t code, const rm_nbody_error_detail *det)
{
    char id[64];
    char text[320];
    (void)snprintf(id, sizeof id, "ricemath:nbody:%s", kind_name(code));
    (void)snprintf(text, sizeof text, "%s: %s (field %s, status %d)", name, det->reason, det->field,
                   (int)code);
    mxArray *args[] = {mxCreateString(id), mxCreateString("%s"), mxCreateString(text)};
    (void)mexCallMATLAB(0, NULL, 3, args, "error");
    for (size_t i = 0; i < 3u; i++) {
        mxDestroyArray(args[i]);
    }
}

static void bad_call(const char *text)
{
    raise(text, 1, &(rm_nbody_error_detail){0});
}

static const entry *find_entry(const char *name)
{
    const entry *e = NULL;
    for (size_t i = 0; i < sizeof TABLE / sizeof TABLE[0]; i++) {
        if (strcmp(TABLE[i].name, name) == 0) {
            e = &TABLE[i];
        }
    }
    return e;
}

static int arrays_ok(const entry *e, const mxArray *prhs[])
{
    int ok = 1;
    for (int k = 1; k <= 2; k++) {
        ok = ok && mxIsDouble(prhs[k]) && !mxIsComplex(prhs[k]) && !mxIsSparse(prhs[k]) &&
             mxGetNumberOfElements(prhs[k]) == e->inputs;
    }
    return ok;
}

/* Keep the output at position pos when the caller asked for it; free it otherwise. */
static void give(mxArray *plhs[], int nlhs, int pos, mxArray *out)
{
    if (nlhs > pos) {
        plhs[pos] = out;
    } else {
        mxDestroyArray(out);
    }
}

static void run(const entry *e, const char *name, int nlhs, mxArray *plhs[], const mxArray *prhs[])
{
    rm_nbody_error_detail det;
    mxArray *value = mxCreateDoubleMatrix(1, (mwSize)e->outputs, mxREAL);
    mxArray *sd = mxCreateDoubleMatrix(1, (mwSize)e->outputs, mxREAL);
    mxArray *note = mxCreateDoubleMatrix(1, (mwSize)e->outputs, mxREAL);
    mxArray *grad = mxCreateDoubleMatrix((mwSize)e->outputs, (mwSize)e->inputs, mxREAL);
    int32_t raw[3] = {0, 0, 0};
    /* The library writes the gradient row-major (outputs x inputs). */
    double rows[15] = {0.0};
    int32_t code;
    (void)memset(&det, 0, sizeof det);
    code = e->call(mxGetPr(prhs[1]), mxGetPr(prhs[2]), NULL, mxGetPr(value), mxGetPr(sd), raw, rows,
                   &det);
    if (code != 0) {
        mxDestroyArray(value);
        mxDestroyArray(sd);
        mxDestroyArray(note);
        mxDestroyArray(grad);
        raise(name, code, &det);
        return;
    }
    for (size_t i = 0; i < e->outputs; i++) {
        mxGetPr(note)[i] = (double)raw[i];
        for (size_t j = 0; j < e->inputs; j++) {
            mxGetPr(grad)[i + j * e->outputs] = rows[i * e->inputs + j];
        }
    }
    plhs[0] = value;
    give(plhs, nlhs, 1, sd);
    give(plhs, nlhs, 2, note);
    give(plhs, nlhs, 3, grad);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    const entry *e = NULL;
    if (nrhs != 3 || nlhs > 4 || !mxIsChar(prhs[0])) {
        bad_call("expected (name, values, std_devs)");
        return;
    }
    if (mxGetString(prhs[0], name, sizeof name) != 0) {
        bad_call("the function name is too long");
        return;
    }
    e = find_entry(name);
    if (e == NULL) {
        bad_call("unknown uncertain function");
        return;
    }
    if (!arrays_ok(e, prhs)) {
        bad_call("values and std_devs must be real double arrays with one entry per input");
        return;
    }
    run(e, name, nlhs, plhs, prhs);
}
