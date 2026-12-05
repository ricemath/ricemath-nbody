/* MEX gateway over the C library: one entry point, dispatch by name (generated table). */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "mex.h"
#include "ricemath_nbody.h"
#include "ricemath_nbody_mex_table.h"

static void fail(const char *kind, const char *text)
{
    char id[64];
    (void)snprintf(id, sizeof id, "ricemath:nbody:%s", kind);
    mxArray *args[] = {mxCreateString(id), mxCreateString("%s"), mxCreateString(text)};
    (void)mexCallMATLAB(0, NULL, 3, args, "error");
    for (size_t i = 0; i < 3u; i++) {
        mxDestroyArray(args[i]);
    }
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

/* Shortest %g text in 1..17 digits whose strtod bits match value; %.17g remains.
   Each format is a literal so -Wformat can check the argument. */
static void format_number(char *dst, size_t n, double value)
{
    int prec;
    for (prec = 1; prec <= 17; prec++) {
        double back;
        uint64_t bits;
        uint64_t got;
        switch (prec) {
        case 1: (void)snprintf(dst, n, "%.1g", value); break;
        case 2: (void)snprintf(dst, n, "%.2g", value); break;
        case 3: (void)snprintf(dst, n, "%.3g", value); break;
        case 4: (void)snprintf(dst, n, "%.4g", value); break;
        case 5: (void)snprintf(dst, n, "%.5g", value); break;
        case 6: (void)snprintf(dst, n, "%.6g", value); break;
        case 7: (void)snprintf(dst, n, "%.7g", value); break;
        case 8: (void)snprintf(dst, n, "%.8g", value); break;
        case 9: (void)snprintf(dst, n, "%.9g", value); break;
        case 10: (void)snprintf(dst, n, "%.10g", value); break;
        case 11: (void)snprintf(dst, n, "%.11g", value); break;
        case 12: (void)snprintf(dst, n, "%.12g", value); break;
        case 13: (void)snprintf(dst, n, "%.13g", value); break;
        case 14: (void)snprintf(dst, n, "%.14g", value); break;
        case 15: (void)snprintf(dst, n, "%.15g", value); break;
        case 16: (void)snprintf(dst, n, "%.16g", value); break;
        default: (void)snprintf(dst, n, "%.17g", value); break;
        }
        back = strtod(dst, NULL);
        memcpy(&bits, &value, sizeof bits);
        memcpy(&got, &back, sizeof got);
        if (bits == got) {
            return;
        }
    }
}

static void append_number(char *text, size_t n, const char *label, double value)
{
    char num[64];
    const size_t used = strlen(text);
    format_number(num, sizeof num, value);
    if (used < n) {
        (void)snprintf(text + used, n - used, " %s %s", label, num);
    }
}

/* Display wording: "invalid input <field>: <reason>" and "no value: <reason>". */
static void format_message(int32_t code, const rm_nbody_error_detail *det, char *text, size_t n)
{
    const int kind = code & 255;
    if (kind == 1 && det->field[0] != '\0') {
        (void)snprintf(text, n, "invalid input %s: %s", det->field, det->reason);
        return;
    }
    if (kind == 1) {
        (void)snprintf(text, n, "invalid input: %s", det->reason);
        return;
    }
    if (kind == 2) {
        (void)snprintf(text, n, "no value: %s", det->reason);
        return;
    }
    if (det->field[0] != '\0') {
        (void)snprintf(text, n, "%s: %s", det->field, det->reason);
    } else {
        const char *name = rm_nbody_error_kind_name(code);
        (void)snprintf(text, n, "%s: %s", name != NULL ? name : "unknown_error", det->reason);
    }
    if ((det->set & 8u) != 0u) {
        append_number(text, n, "expected_value", det->expected_value);
    }
    if ((det->set & 16u) != 0u) {
        append_number(text, n, "found_value", det->found_value);
    }
}

static mxArray *f64_scalar(double value)
{
    mxArray *a = mxCreateDoubleMatrix(1, 1, mxREAL);
    memcpy(mxGetData(a), &value, sizeof value);
    return a;
}

static mxArray *u64_scalar(uint64_t value)
{
    mxArray *a = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
    memcpy(mxGetData(a), &value, sizeof value);
    return a;
}

static void add_field(mxArray *s, const char *name, mxArray *value)
{
    const int field = mxAddField(s, name);
    if (field < 0) {
        mxDestroyArray(value);
        fail("unknown_error", "the error struct could not be built");
    }
    mxSetFieldByNumber(s, 0, field, value);
}

static mxArray *detail_array(int32_t code, const rm_nbody_error_detail *det)
{
    const char *names[] = {"status", "kind_name", "message", "field", "reason"};
    const char *kind = rm_nbody_error_kind_name(code);
    char text[256];
    mxArray *s = mxCreateStructMatrix(1, 1, 5, names);
    format_message(code, det, text, sizeof text);
    mxSetField(s, 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(s, 0, "kind_name", mxCreateString(kind != NULL ? kind : "unknown"));
    mxSetField(s, 0, "message", mxCreateString(text));
    mxSetField(s, 0, "field", mxCreateString(det->field));
    mxSetField(s, 0, "reason", mxCreateString(det->reason));
    if ((det->set & 1u) != 0u) {
        add_field(s, "expected", u64_scalar(det->expected));
    }
    if ((det->set & 2u) != 0u) {
        add_field(s, "found", u64_scalar(det->found));
    }
    if ((det->set & 4u) != 0u) {
        add_field(s, "index", u64_scalar(det->index));
    }
    if ((det->set & 8u) != 0u) {
        add_field(s, "expected_value", f64_scalar(det->expected_value));
    }
    if ((det->set & 16u) != 0u) {
        add_field(s, "found_value", f64_scalar(det->found_value));
    }
    return s;
}

static void status(int32_t code, const rm_nbody_error_detail *det)
{
    if (code != 0) {
        char text[256];
        const char *kind = rm_nbody_error_kind_name(code);
        format_message(code, det, text, sizeof text);
        fail(kind != NULL ? kind : "unknown_error", text);
    }
}

/* One output throws. Two outputs return [] and the detail, or [] for err. */
static void deliver(int nlhs, mxArray *plhs[], int32_t code, const rm_nbody_error_detail *det)
{
    if (code == 0) {
        if (nlhs > 1) {
            plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        return;
    }
    if (nlhs > 1) {
        if (plhs[0] != NULL) {
            mxDestroyArray(plhs[0]);
        }
        plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
        plhs[1] = detail_array(code, det);
        return;
    }
    status(code, det);
}

static void slice_call(const rm_entry *e, int nlhs, int nrhs, const mxArray *prhs[], int single,
                       mxArray *plhs[])
{
    size_t len[RM_MAXARGS] = {0};
    const void *in[RM_MAXARGS] = {0};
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
    deliver(nlhs, plhs, (single ? e->call32 : e->call64)(in, len, out, &det), &det);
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

static int32_t run(const rm_entry *e, const mxArray *prhs[], size_t n, int single, void *res,
                   rm_nbody_error_detail *det_out)
{
    const size_t size = single ? sizeof(float) : sizeof(double);
    for (size_t j = 0; j < n; j++) {
        const void *in[RM_MAXARGS] = {0};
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
        const int32_t code = (single ? e->call32 : e->call64)(in, len, out, &det);
        if (code != 0) {
            *det_out = det;
            return code;
        }
    }
    return 0;
}

static void command_call(const rm_entry *e, int nlhs, int nrhs, const mxArray *prhs[],
                         mxArray *plhs[])
{
    const int single = nrhs > 1 && mxIsSingle(prhs[1]);
    rm_nbody_error_detail det;
    if (e->outlen == 0u) {
        slice_call(e, nlhs, nrhs, prhs, single, plhs);
        return;
    }
    const size_t n = check_args(e, nrhs, prhs, single);
    (void)memset(&det, 0, sizeof det);
    plhs[0] = mxCreateNumericMatrix((mwSize)e->outlen, (mwSize)n, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS,
                                    mxREAL);
    deliver(nlhs, plhs, run(e, prhs, n, single, mxGetData(plhs[0]), &det), &det);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nrhs < 1 || !mxIsChar(prhs[0]) || nlhs > 2) {
        fail("invalid_input", "usage: ricemath_nbody_mex(name, arguments...)");
    }
    if (mxGetString(prhs[0], name, sizeof name) != 0) {
        fail("invalid_input", "the name is too long");
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_nbody_version());
        if (nlhs > 1) {
            plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL);
        }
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
            command_call(&rm_table[i], nlhs, nrhs, prhs, plhs);
            return;
        }
    }
    if (list) {
        return;
    }
    fail("invalid_input", "unknown function name");
}
