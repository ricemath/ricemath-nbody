#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include <stddef.h>
#include <stdint.h>
#include "ricemath_nbody.h"
#include "ricemath_nbody_uncertain.h"
#include "ricemath_nbody_hybrid.h"
#include "ricemath_nbody_x13.h"
#include <float.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static Excel12v excel;
static _Thread_local XLOPER12 result, *cells;
static _Thread_local size_t capacity;
typedef int32_t (*Stage)(double *, size_t, const double *, size_t, double, rm_nbody_error_detail *);
typedef int32_t (*Vector)(const double *, const double *, double *, rm_nbody_error_detail *);
static XLOPER12 *error(int code) { result.xltype = xltypeErr; result.val.err = code; return &result; }
static int read_range(XLOPER12 *input, double **values, size_t *count) {
    XLOPER12 multi = {0};
    XLOPER12 type = {0};
    XLOPER12 *args[] = {input, &type};
    int code = xlerrNum;
    type.xltype = xltypeInt; type.val.w = xltypeMulti;
    if (input == NULL || excel == NULL || excel(xlCoerce, &multi, 2, args) != xlretSuccess) { return xlerrValue; }
    if ((multi.xltype & ~(uint32_t)xlbitXLFree) == xltypeMulti && multi.val.array.rows > 0 && multi.val.array.columns > 0 && multi.val.array.lparray != NULL) {
        *count = (size_t)multi.val.array.rows * (size_t)multi.val.array.columns;
        if (*count <= SIZE_MAX / sizeof(double)) { *values = malloc(*count * sizeof(double)); }
        if (*values == NULL) { code = xlerrValue; }
        else {
            code = 0;
            for (size_t i = 0; i < *count; ++i) {
                const XLOPER12 *cell = &multi.val.array.lparray[i];
                if (cell->xltype != xltypeNum || !(cell->val.num >= -DBL_MAX && cell->val.num <= DBL_MAX)) { code = xlerrNum; break; }
                (*values)[i] = cell->val.num;
            }
        }
    }
    XLOPER12 *release[] = {&multi};
    (void)excel(xlFree, NULL, 1, release);
    return code;
}
static XLOPER12 *output(const double *values, size_t count, int32_t status) {
    if (status != 0) { int32_t kind = rm_nbody_error_kind(status); return error(kind == RM_NBODY_INVALID_INPUT || kind == RM_NBODY_NO_VALUE ? xlerrNum : xlerrValue); }
    if (count > INT32_MAX || count > SIZE_MAX / sizeof(XLOPER12)) { return error(xlerrNum); }
    if (count > capacity) {
        XLOPER12 *grown = realloc(cells, count * sizeof(XLOPER12));
        if (grown == NULL) { return error(xlerrValue); }
        cells = grown; capacity = count;
    }
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)count;
    return &result;
}
static XLOPER12 *calculate(XLOPER12 *a, XLOPER12 *b, double h, Stage stage, Vector vector) {
    double *left = NULL;
    double *right = NULL;
    double out[3] = {0};
    size_t n = 0;
    size_t m = 0;
    int code = read_range(a, &left, &n);
    if (code == 0) { code = read_range(b, &right, &m); }
    if (code == 0 && (n % 3 != 0 || n != m || (vector != NULL && n != 3) || !(h >= -DBL_MAX && h <= DBL_MAX))) { code = xlerrNum; }
    XLOPER12 *answer;
    if (code != 0) { answer = error(code); }
    else if (stage != NULL) { int32_t status = stage(left, n / 3, right, m / 3, h, NULL); answer = output(left, n, status); }
    else { int32_t status = vector(left, right, out, NULL); answer = output(out, 3, status); }
    free(left); free(right); return answer;
}
/* Each call owns its coerced ranges and workspace; only the returned cells are TLS. */
typedef struct { double *p[6]; size_t n[6]; double *s, *out; size_t count; } Call;
static void collect(Call *c, size_t index) {
    size_t count = c->n[index] * 3;
    memcpy(c->out + c->count, c->p[index], count * sizeof(double)); c->count += count;
}
static int call_range(Call *c, size_t i, XLOPER12 *range, char kind, size_t *largest) {
    int code;
        size_t length = 0; code = read_range(range, &c->p[i], &length);
        size_t width = kind == 'm' ? 1 : 3;
        if (code == 0 && (length % width != 0 || (kind == 'f' && length != 3))) { code = xlerrNum; }
        c->n[i] = length / width; if (length > *largest) { *largest = length; }
    return code;
}
static XLOPER12 *evaluate(XLOPER12 **ranges, double *scalars, const char *layout, int step, int32_t (*core)(Call *)) {
    Call c = {0}; c.s = scalars;
    size_t largest = 3; size_t count = strlen(layout); int code = 0;
    if (step >= 0 && !(scalars[step] >= 0 && scalars[step] <= UINT32_MAX && (double)(uint32_t)scalars[step] == scalars[step])) { return error(xlerrNum); }
    for (size_t i = 0; i < count && code == 0; ++i) { code = call_range(&c, i, ranges[i], layout[i], &largest); }
    if (code == 0 && largest <= (SIZE_MAX / sizeof(double) - 16) / 6) { c.out = calloc(largest * 6 + 16, sizeof(double)); }
    XLOPER12 *answer;
    if (code != 0 || c.out == NULL) { answer = error(code != 0 ? code : xlerrValue); }
    else {
        int32_t status = core(&c);
        if (status == 0 && c.count == 1) { result.xltype = xltypeNum; result.val.num = c.out[0]; answer = &result; }
        else { answer = output(c.out, c.count, status); }
    }
    for (size_t i = 0; i < count; ++i) { free(c.p[i]); }
    free(c.out); return answer;
}
#define SHAPE1(name) \
static int32_t core_##name(Call *c) {  c->count = 0; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->s[0], c->p[2], c->n[2], NULL);  collect(c, 2); return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, double softening, XLOPER12 *acc); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, double softening, XLOPER12 *acc) { return evaluate(((XLOPER12 *[]) {mu, pos, acc}), ((double[]) {softening}), "mvv", -1, core_##name); }
#define SHAPE2(name) \
static int32_t core_##name(Call *c) {  c->count = 1; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->p[2], c->n[2], c->s[0], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel, double softening); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel, double softening) { return evaluate(((XLOPER12 *[]) {mu, pos, vel}), ((double[]) {softening}), "mvv", -1, core_##name); }
#define SHAPE3(name) \
static int32_t core_##name(Call *c) {  c->count = 3; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *vel); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *vel) { return evaluate(((XLOPER12 *[]) {mu, vel}), ((double[]) {0}), "mv", -1, core_##name); }
#define SHAPE4(name) \
static int32_t core_##name(Call *c) {  c->count = 3; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->p[2], c->n[2], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel) { return evaluate(((XLOPER12 *[]) {mu, pos, vel}), ((double[]) {0}), "mvv", -1, core_##name); }
#define SHAPE5(name) \
static int32_t core_##name(Call *c) { c->count = 6; return rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->p[2], c->n[2], c->out, c->out + 3, NULL); } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel) { return evaluate(((XLOPER12 *[]) {mu, pos, vel}), ((double[]) {0}), "mvv", -1, core_##name); }
#define SHAPE6(name) \
static int32_t core_##name(Call *c) {  c->count = 0; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->p[2], c->n[2], NULL);  collect(c, 1); collect(c, 2); return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel) { return evaluate(((XLOPER12 *[]) {mu, pos, vel}), ((double[]) {0}), "mvv", -1, core_##name); }
#define SHAPE7(name) \
static int32_t core_##name(Call *c) {  c->count = 1; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos) { return evaluate(((XLOPER12 *[]) {mu, pos}), ((double[]) {0}), "mv", -1, core_##name); }
#define SHAPE8(name) \
static int32_t core_##name(Call *c) {  c->count = 1; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *pos, XLOPER12 *vel); XLOPER12 *WINAPI xll_##name(XLOPER12 *pos, XLOPER12 *vel) { return evaluate(((XLOPER12 *[]) {pos, vel}), ((double[]) {0}), "vv", -1, core_##name); }
#define SHAPE9(name) \
static int32_t core_##name(Call *c) {  c->count = 1; int32_t status = rm_nbody_##name(c->s[0], c->s[1], c->s[2], c->s[3], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double e, double mu_body, double mu_central); XLOPER12 *WINAPI xll_##name(double a, double e, double mu_body, double mu_central) { return evaluate(((XLOPER12 *[]) {NULL}), ((double[]) {a, e, mu_body, mu_central}), "", -1, core_##name); }
#define SHAPE10(name) \
static int32_t core_##name(Call *c) {  c->count = 0; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->p[2], c->n[2], c->p[3], c->n[3], c->s[0], c->s[1], (uint32_t)c->s[2], NULL);  collect(c, 1); collect(c, 2); collect(c, 3); return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel, XLOPER12 *acc, double softening, double dt, double steps); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel, XLOPER12 *acc, double softening, double dt, double steps) { return evaluate(((XLOPER12 *[]) {mu, pos, vel, acc}), ((double[]) {softening, dt, steps}), "mvvv", 2, core_##name); }
#define SHAPE11(name) \
static int32_t core_##name(Call *c) {  c->count = 0; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->p[2], c->n[2], c->p[3], c->n[3], c->p[4], c->n[4], NULL);  collect(c, 3); collect(c, 4); return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel, XLOPER12 *out_pos, XLOPER12 *out_vel); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel, XLOPER12 *out_pos, XLOPER12 *out_vel) { return evaluate(((XLOPER12 *[]) {mu, pos, vel, out_pos, out_vel}), ((double[]) {0}), "mvvvv", -1, core_##name); }
#define SHAPE12(name) \
static int32_t core_##name(Call *c) { size_t i = 0; size_t j = 0; c->count = 3; int32_t status = rm_nbody_##name(c->p[0], c->n[0], &i, &j, c->out + 2, NULL); c->out[0] = (double)i; c->out[1] = (double)j; return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *pos); XLOPER12 *WINAPI xll_##name(XLOPER12 *pos) { return evaluate(((XLOPER12 *[]) {pos}), ((double[]) {0}), "v", -1, core_##name); }
#define SHAPE13(name) \
static int32_t core_##name(Call *c) {  c->count = 2; int32_t status = rm_nbody_##name(c->p[0], c->p[1], c->p[2], c->p[3], c->s[0], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *r1, XLOPER12 *v1, XLOPER12 *r2, XLOPER12 *v2, double dt); XLOPER12 *WINAPI xll_##name(XLOPER12 *r1, XLOPER12 *v1, XLOPER12 *r2, XLOPER12 *v2, double dt) { return evaluate(((XLOPER12 *[]) {r1, v1, r2, v2}), ((double[]) {dt}), "ffff", -1, core_##name); }
#define SHAPE14(name) \
static int32_t core_##name(Call *c) {  c->count = 3; int32_t status = rm_nbody_##name(c->s[0], c->p[0], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double s, XLOPER12 *a); XLOPER12 *WINAPI xll_##name(double s, XLOPER12 *a) { return evaluate(((XLOPER12 *[]) {a}), ((double[]) {s}), "f", -1, core_##name); }
#define SHAPE15(name) \
static int32_t core_##name(Call *c) {  c->count = 1; int32_t status = rm_nbody_##name(c->p[0], c->p[1], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b); XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b) { return evaluate(((XLOPER12 *[]) {a, b}), ((double[]) {0}), "ff", -1, core_##name); }
#define SHAPE16(name) \
static int32_t core_##name(Call *c) {  c->count = 3; int32_t status = rm_nbody_##name(c->p[0], c->p[1], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b); XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b) { return evaluate(((XLOPER12 *[]) {a, b}), ((double[]) {0}), "ff", -1, core_##name); }
#define SHAPE17(name) \
static int32_t core_##name(Call *c) {  c->count = 1; int32_t status = rm_nbody_##name(c->p[0], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a); XLOPER12 *WINAPI xll_##name(XLOPER12 *a) { return evaluate(((XLOPER12 *[]) {a}), ((double[]) {0}), "f", -1, core_##name); }
#define SHAPE18(name) \
static int32_t core_##name(Call *c) {  c->count = 1; int32_t status = rm_nbody_##name(c->s[0], c->s[1], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double r, double r_crit); XLOPER12 *WINAPI xll_##name(double r, double r_crit) { return evaluate(((XLOPER12 *[]) {NULL}), ((double[]) {r, r_crit}), "", -1, core_##name); }
#define SHAPE19(name) \
static int32_t core_##name(Call *c) {  c->count = 1; int32_t status = rm_nbody_##name(c->s[0], c->s[1], c->s[2], c->s[3], c->s[4], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a1, double a2, double mu1, double mu2, double mu_central); XLOPER12 *WINAPI xll_##name(double a1, double a2, double mu1, double mu2, double mu_central) { return evaluate(((XLOPER12 *[]) {NULL}), ((double[]) {a1, a2, mu1, mu2, mu_central}), "", -1, core_##name); }
#define SHAPE20(name) \
static int32_t core_##name(Call *c) { size_t present = 0; c->count = 1; int32_t status = rm_nbody_##name(c->p[0], c->p[1], c->p[2], c->p[3], c->s[0], c->s[1], &present, c->out, NULL); if (status == 0 && present == 0) { return RM_NBODY_NO_VALUE; } return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *r1, XLOPER12 *v1, XLOPER12 *r2, XLOPER12 *v2, double radius_sum, double dt); XLOPER12 *WINAPI xll_##name(XLOPER12 *r1, XLOPER12 *v1, XLOPER12 *r2, XLOPER12 *v2, double radius_sum, double dt) { return evaluate(((XLOPER12 *[]) {r1, v1, r2, v2}), ((double[]) {radius_sum, dt}), "ffff", -1, core_##name); }
#define SHAPE21(name) \
static int32_t core_##name(Call *c) {  c->count = 7; int32_t status = rm_nbody_##name(c->s[0], c->p[0], c->p[1], c->s[1], c->p[2], c->p[3], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double mu1, XLOPER12 *r1, XLOPER12 *v1, double mu2, XLOPER12 *r2, XLOPER12 *v2); XLOPER12 *WINAPI xll_##name(double mu1, XLOPER12 *r1, XLOPER12 *v1, double mu2, XLOPER12 *r2, XLOPER12 *v2) { return evaluate(((XLOPER12 *[]) {r1, v1, r2, v2}), ((double[]) {mu1, mu2}), "ffff", -1, core_##name); }
#define SHAPE22(name) \
static int32_t core_##name(Call *c) {  c->count = 1; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->p[2], c->n[2], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel) { return evaluate(((XLOPER12 *[]) {mu, pos, vel}), ((double[]) {0}), "mvv", -1, core_##name); }
#define SHAPE23(name) \
static int32_t core_##name(Call *c) {  c->count = 9; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos) { return evaluate(((XLOPER12 *[]) {mu, pos}), ((double[]) {0}), "mv", -1, core_##name); }
#define SHAPE24(name) \
static int32_t core_##name(Call *c) {  c->count = 1; int32_t status = rm_nbody_##name(c->s[0], c->p[0], c->p[1], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double mu_pair, XLOPER12 *dr, XLOPER12 *dv); XLOPER12 *WINAPI xll_##name(double mu_pair, XLOPER12 *dr, XLOPER12 *dv) { return evaluate(((XLOPER12 *[]) {dr, dv}), ((double[]) {mu_pair}), "ff", -1, core_##name); }
#define SHAPE25(name) \
static int32_t core_##name(Call *c) {  c->count = 6; int32_t status = rm_nbody_##name(c->s[0], c->p[0], c->p[1], c->s[1], c->out, NULL);  return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double gm, XLOPER12 *pos, XLOPER12 *vel, double dt); XLOPER12 *WINAPI xll_##name(double gm, XLOPER12 *pos, XLOPER12 *vel, double dt) { return evaluate(((XLOPER12 *[]) {pos, vel}), ((double[]) {gm, dt}), "ff", -1, core_##name); }
#define SHAPE26(name) \
static int32_t core_##name(Call *c) {  c->count = 0; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->p[2], c->n[2], c->p[3], c->n[3], c->p[4], c->n[4], c->p[5], c->n[5], c->s[0], (uint32_t)c->s[1], NULL);  collect(c, 1); collect(c, 2); collect(c, 3); collect(c, 4); collect(c, 5); return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel, XLOPER12 *acc, XLOPER12 *jpos, XLOPER12 *jvel, double dt, double steps); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel, XLOPER12 *acc, XLOPER12 *jpos, XLOPER12 *jvel, double dt, double steps) { return evaluate(((XLOPER12 *[]) {mu, pos, vel, acc, jpos, jvel}), ((double[]) {dt, steps}), "mvvvvv", 1, core_##name); }
#define SHAPE27(name) \
static int32_t core_##name(Call *c) {  c->count = 0; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->p[2], c->n[2], c->p[3], c->n[3], c->p[4], c->n[4], c->p[5], c->n[5], c->s[0], c->s[1], (uint32_t)c->s[2], NULL);  collect(c, 1); collect(c, 2); collect(c, 3); collect(c, 4); collect(c, 5); return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel, XLOPER12 *acc, XLOPER12 *pos_c, XLOPER12 *vel_c, double softening, double dt, double steps); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel, XLOPER12 *acc, XLOPER12 *pos_c, XLOPER12 *vel_c, double softening, double dt, double steps) { return evaluate(((XLOPER12 *[]) {mu, pos, vel, acc, pos_c, vel_c}), ((double[]) {softening, dt, steps}), "mvvvvv", 2, core_##name); }
/* Tree, tiled, Henon-unit, physical-unit and hybrid forms. Work arrays belong to the call. */
/* The tree node geometry comes from the C library; a plain function keeps the header use visible to the linter. */
static size_t tree_node_size(void) { return rm_nbody_tree_node_size(); }
static size_t tree_node_align(void) { return rm_nbody_tree_node_align(); }
static int whole(double value, double limit) { return value >= 0 && value <= limit && (double)(uint64_t)value == value; }
#define SHAPE28(name) \
static int32_t core_##name(Call *c) { \
    if (!whole(c->s[1], 4294967295.0)) { return RM_NBODY_INVALID_INPUT; } \
    c->count = 0; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->s[0], (size_t)c->s[1], c->out, c->n[1], NULL); \
    if (status == 0) { c->count = c->n[1] * 3; } return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, double softening, double tile); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, double softening, double tile) { return evaluate(((XLOPER12 *[]) {mu, pos}), ((double[]) {softening, tile}), "mv", -1, core_##name); }
#define SHAPE29(name) \
static int32_t core_##name(Call *c) { \
    size_t bodies = c->n[0]; size_t size = tree_node_size(); size_t align = tree_node_align(); \
    size_t slots = 65 * (bodies > 0 ? bodies : 1); \
    if (size == 0 || slots > (SIZE_MAX / 2 - align) / size) { return RM_NBODY_INVALID_INPUT; } \
    unsigned char *raw = malloc(slots * size + align); size_t *order = calloc(bodies + 1, sizeof(size_t)); int32_t status = RM_NBODY_NO_VALUE; \
    if (raw != NULL && order != NULL) { \
        size_t shift = (align - ((uintptr_t)raw % align)) % align; \
        status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->s[0], c->s[1], raw + shift, slots, order, bodies, c->out, c->n[1], NULL); \
        c->count = status == 0 ? c->n[1] * 3 : 0; } \
    free(raw); free(order); return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, double softening, double theta); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, double softening, double theta) { return evaluate(((XLOPER12 *[]) {mu, pos}), ((double[]) {softening, theta}), "mv", -1, core_##name); }
#define SHAPE30(name) \
static int32_t core_##name(Call *c) { \
    c->count = 0; int32_t status = rm_nbody_##name(c->p[0], c->n[0], c->p[1], c->n[1], c->p[2], c->n[2], c->out, NULL); \
    if (status != 0) { return status; } \
    memcpy(c->out + 3, c->p[0], c->n[0] * sizeof(double)); c->count = 3 + c->n[0]; collect(c, 1); collect(c, 2); return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel) { return evaluate(((XLOPER12 *[]) {mu, pos, vel}), ((double[]) {0}), "mvv", -1, core_##name); }
#define SHAPE31(name) \
static int32_t core_##name(Call *c) { \
    c->count = 0; int32_t status = rm_nbody_##name(c->s[0], c->s[1], c->s[2], c->p[0], c->n[0], c->p[1], c->n[1], NULL); \
    if (status == 0) { collect(c, 0); collect(c, 1); } return status; } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double length, double mass, double time, XLOPER12 *pos, XLOPER12 *vel); XLOPER12 *WINAPI xll_##name(double length, double mass, double time, XLOPER12 *pos, XLOPER12 *vel) { return evaluate(((XLOPER12 *[]) {pos, vel}), ((double[]) {length, mass, time}), "vv", -1, core_##name); }
static int hybrid_counts_ok(const Call *c, int shells) {
    if (!whole(c->s[1], 4294967295.0)) { return 0; }
    if (shells == 0) { return whole(c->s[2], 4294967295.0); }
    return whole(c->s[2], 255.0) && whole(c->s[3], 255.0);
}
/* The hybrid work arrays q, v and close belong to the call. */
static int32_t hybrid_run(Call *c, int shells) {
    size_t bodies = c->n[0]; uint8_t *close = calloc(bodies + 1, 1); int32_t status = RM_NBODY_NO_VALUE;
    double *q = calloc(c->n[1] * 3 + 1, sizeof(double)); double *v = calloc(c->n[2] * 3 + 1, sizeof(double)); c->count = 0;
    if (q == NULL || v == NULL) { free(q); free(v); free(close); return status; }
    if (close != NULL && !hybrid_counts_ok(c, shells)) { status = RM_NBODY_INVALID_INPUT; }
    else if (close != NULL && shells == 0) { status = rm_nbody_hybrid_c99(c->p[0], c->n[0], c->p[1], c->n[1], c->p[2], c->n[2], c->p[3], c->n[3], q, c->n[1], v, c->n[2], close, bodies, c->s[0], (uint32_t)c->s[1], (uint32_t)c->s[2], NULL); }
    else if (close != NULL) { status = rm_nbody_hybrid_dll98(c->p[0], c->n[0], c->p[1], c->n[1], c->p[2], c->n[2], c->p[3], c->n[3], q, c->n[1], v, c->n[2], close, bodies, c->s[0], (uint32_t)c->s[1], (uint8_t)c->s[2], (uint8_t)c->s[3], c->s[4], NULL); }
    if (status == 0) { collect(c, 1); collect(c, 2); }
    free(close); free(q); free(v); return status;
}
#define SHAPE32(name) \
static int32_t core_##name(Call *c) { return hybrid_run(c, 0); } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel, XLOPER12 *r_crit, double dt, double steps, double substeps); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel, XLOPER12 *r_crit, double dt, double steps, double substeps) { return evaluate(((XLOPER12 *[]) {mu, pos, vel, r_crit}), ((double[]) {dt, steps, substeps}), "mvvm", -1, core_##name); }
#define SHAPE33(name) \
static int32_t core_##name(Call *c) { return hybrid_run(c, 1); } \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel, XLOPER12 *r_crit, double dt, double steps, double levels, double substeps, double ratio); XLOPER12 *WINAPI xll_##name(XLOPER12 *mu, XLOPER12 *pos, XLOPER12 *vel, XLOPER12 *r_crit, double dt, double steps, double levels, double substeps, double ratio) { return evaluate(((XLOPER12 *[]) {mu, pos, vel, r_crit}), ((double[]) {dt, steps, levels, substeps, ratio}), "mvvm", -1, core_##name); }
/* Uncertain forms: one row of value, std_dev and note. An empty std_dev cell is 0 for Excel. */
static _Thread_local XCHAR note_buffer[96];
static XLOPER12 *status_error(int32_t status) {
    int32_t kind = rm_nbody_error_kind(status);
    if (kind == RM_NBODY_UNAVAILABLE) { return error(xlerrNA); }
    if (kind == RM_NBODY_BAD_STD_DEV || kind == RM_NBODY_BAD_CORRELATION) { return error(xlerrNum); }
    return error(kind == RM_NBODY_INVALID_INPUT || kind == RM_NBODY_NO_VALUE ? xlerrNum : xlerrValue);
}
static void note_text(const rm_measured_out *out, const char *const *inputs) {
    char message[90] = {0};
    int32_t kind = out->note % 256;
    if (kind == RM_NBODY_NOTE_NEAR_LIMIT) { (void)snprintf(message, sizeof(message), "near_limit: %s", inputs[out->note / 256 - 1]); }
    if (kind == RM_NBODY_NOTE_UNAVAILABLE) { (void)snprintf(message, sizeof(message), "%s", rm_nbody_note_text(out->note)); }
    size_t len = strlen(message);
    note_buffer[0] = (XCHAR)len;
    for (size_t i = 0; i < len; ++i) { note_buffer[i + 1] = (unsigned char)message[i]; }
}
static XLOPER12 *measured_row(int32_t status, const rm_measured_out *out, const char *const *inputs) {
    if (status != 0) { return status_error(status); }
    if (capacity < 3) {
        XLOPER12 *grown = realloc(cells, 3 * sizeof(XLOPER12));
        if (grown == NULL) { return error(xlerrValue); }
        cells = grown; capacity = 3;
    }
    note_text(out, inputs);
    int unavailable = out->note % 256 == RM_NBODY_NOTE_UNAVAILABLE;
    cells[0].xltype = unavailable ? xltypeErr : xltypeNum; cells[1].xltype = cells[0].xltype;
    if (unavailable) { cells[0].val.err = xlerrNA; cells[1].val.err = xlerrNA; }
    else { cells[0].val.num = out->value; cells[1].val.num = out->std_dev; }
    cells[2].xltype = xltypeStr; cells[2].val.str = note_buffer;
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = 3;
    return &result;
}
#define UNC_WEIGHT(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double r, double r_crit, double u_r, double u_r_crit); XLOPER12 *WINAPI xll_##name(double r, double r_crit, double u_r, double u_r_crit) { \
    static const char *const inputs[] = {"r", "r_crit"}; rm_measured_out out = {0}; \
    int32_t status = rm_nbody_##name((rm_measured){r, u_r}, (rm_measured){r_crit, u_r_crit}, &out, NULL); return measured_row(status, &out, inputs); }
#define UNC_HILL(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double e, double mu_body, double mu_central, double u_a, double u_e, double u_mu_body, double u_mu_central); \
XLOPER12 *WINAPI xll_##name(double a, double e, double mu_body, double mu_central, double u_a, double u_e, double u_mu_body, double u_mu_central) { \
    static const char *const inputs[] = {"a", "e", "mu_body", "mu_central"}; rm_measured_out out = {0}; \
    int32_t status = rm_nbody_##name((rm_measured){a, u_a}, (rm_measured){e, u_e}, (rm_measured){mu_body, u_mu_body}, (rm_measured){mu_central, u_mu_central}, &out, NULL); return measured_row(status, &out, inputs); }
#define UNC_MUTUAL(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a1, double a2, double mu1, double mu2, double mu_central, double u_a1, double u_a2, double u_mu1, double u_mu2, double u_mu_central); \
XLOPER12 *WINAPI xll_##name(double a1, double a2, double mu1, double mu2, double mu_central, double u_a1, double u_a2, double u_mu1, double u_mu2, double u_mu_central) { \
    static const char *const inputs[] = {"a1", "a2", "mu1", "mu2", "mu_central"}; rm_measured_out out = {0}; \
    int32_t status = rm_nbody_##name((rm_measured){a1, u_a1}, (rm_measured){a2, u_a2}, (rm_measured){mu1, u_mu1}, (rm_measured){mu2, u_mu2}, (rm_measured){mu_central, u_mu_central}, &out, NULL); return measured_row(status, &out, inputs); }
#define STAGE(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, double h); XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, double h) { return calculate(a, b, h, rm_nbody_##name, NULL); }
#define VECTOR(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b); XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b) { return calculate(a, b, 0, NULL, rm_nbody_##name); }
#define HENON(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double total_mass, double virial_radius, double g); \
XLOPER12 *WINAPI xll_##name(double total_mass, double virial_radius, double g) { \
    double units[3] = {0}; int32_t status = rm_nbody_henon_units_hm86(total_mass, virial_radius, g, units, NULL); return output(units, 3, status); }
#define VERSION(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(void); \
XLOPER12 *WINAPI xll_##name(void) { \
    static _Thread_local XCHAR buffer[256]; const char *value = rm_nbody_version(); size_t len = strlen(value); \
    if (len > 255) { return error(xlerrValue); } buffer[0] = (XCHAR)len; \
    for (size_t i = 0; i < len; ++i) { buffer[i + 1] = (unsigned char)value[i]; } \
    result.xltype = xltypeStr; result.val.str = buffer; return &result; }
#define UDF(name, id, shape, help, args) shape(name)
#include "udf_list.h"
#undef UDF
#undef STAGE
#undef VECTOR
static void text(XLOPER12 *value, XCHAR *buffer, const char *source) {
    size_t len = strlen(source);
    if (len > 255) { len = 255; }
    buffer[0] = (XCHAR)len;
    for (size_t i = 0; i < len; ++i) { buffer[i + 1] = (unsigned char)source[i]; }
    value->xltype = xltypeStr; value->val.str = buffer;
}
static int register_udf(XLOPER12 *module, const char *function, const char *type, const char *name, const char *help, const char *arguments) {
    const char *strings[] = {function, type, name, arguments, "1", "ricemath nbody", "", "", help};
    XLOPER12 values[9] = {0};
    XLOPER12 registered = {0}; XCHAR buffers[9][256];
    XLOPER12 *args[11] = {module};
    for (size_t i = 0; i < 9; ++i) { text(&values[i], buffers[i], strings[i]); args[i + 1] = &values[i]; }
    /* An empty argument help ensures the function help is not truncated by Excel. */
    args[10] = &values[7];
    return excel(xlfRegister, &registered, 11, args) == xlretSuccess && registered.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    union { FARPROC raw; Excel12v callback; } address;
    address.raw = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12"); excel = address.callback;
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define SHAPE1_TYPE "QQQBQ$"
#define SHAPE2_TYPE "QQQQB$"
#define SHAPE3_TYPE "QQQ$"
#define SHAPE4_TYPE "QQQQ$"
#define SHAPE5_TYPE "QQQQ$"
#define SHAPE6_TYPE "QQQQ$"
#define SHAPE7_TYPE "QQQ$"
#define SHAPE8_TYPE "QQQ$"
#define SHAPE9_TYPE "QBBBB$"
#define SHAPE10_TYPE "QQQQQBBB$"
#define SHAPE11_TYPE "QQQQQQ$"
#define SHAPE12_TYPE "QQ$"
#define SHAPE13_TYPE "QQQQQB$"
#define SHAPE14_TYPE "QBQ$"
#define SHAPE15_TYPE "QQQ$"
#define SHAPE16_TYPE "QQQ$"
#define SHAPE17_TYPE "QQ$"
#define SHAPE18_TYPE "QBB$"
#define SHAPE19_TYPE "QBBBBB$"
#define SHAPE20_TYPE "QQQQQBB$"
#define SHAPE21_TYPE "QBQQBQQ$"
#define SHAPE22_TYPE "QQQQ$"
#define SHAPE23_TYPE "QQQ$"
#define SHAPE24_TYPE "QBQQ$"
#define SHAPE25_TYPE "QBQQB$"
#define SHAPE26_TYPE "QQQQQQQBB$"
#define SHAPE27_TYPE "QQQQQQQBBB$"
#define SHAPE28_TYPE "QQQBB$"
#define SHAPE29_TYPE "QQQBB$"
#define SHAPE30_TYPE "QQQQ$"
#define SHAPE31_TYPE "QBBBQQ$"
#define SHAPE32_TYPE "QQQQQBBB$"
#define SHAPE33_TYPE "QQQQQBBBBB$"
#define HENON_TYPE "QBBB$"
#define VERSION_TYPE "Q$"
#define UNC_WEIGHT_TYPE "QBBBB$"
#define UNC_HILL_TYPE "QBBBBBBBB$"
#define UNC_MUTUAL_TYPE "QBBBBBBBBBB$"
#define STAGE_TYPE "QQQB$"
#define VECTOR_TYPE "QQQ$"
#define UDF(name, id, shape, help, args) ok &= register_udf(&module, "xll_" #name, shape##_TYPE, "NBODY." #id, help, args);
#define UDF_TABLE "udf_list.h"
#include UDF_TABLE
#undef UDF_TABLE

#undef UDF
#undef STAGE
#undef VECTOR
    XLOPER12 *release[] = {&module}; (void)excel(xlFree, NULL, 1, release); return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { free(cells); cells = NULL; capacity = 0; return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR title[] = {14, 'r', 'i', 'c', 'e', 'm', 'a', 't', 'h', ' ', 'n', 'b', 'o', 'd', 'y'};
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error(xlerrValue); }
    result.xltype = xltypeStr; result.val.str = title; return &result;
}
