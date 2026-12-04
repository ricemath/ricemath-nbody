#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include <corecrt.h>
#include <stddef.h>
#include <stdint.h>
#include "ricemath_nbody.h"
#include <float.h>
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
#define STAGE(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, double h); XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, double h) { return calculate(a, b, h, rm_nbody_##name, NULL); }
#define VECTOR(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b); XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b) { return calculate(a, b, 0, NULL, rm_nbody_##name); }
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
#define STAGE "QQQB$"
#define VECTOR "QQQ$"
#define UDF(name, id, shape, help, args) if (!register_udf(&module, "xll_" #name, shape, "NBODY." #id, help, args)) { ok = 0; }
#include "udf_list.h" // NOLINT(readability-duplicate-include): X-macro expansion generates registration separately.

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
