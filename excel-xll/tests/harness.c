#include <minwindef.h>
#include <errhandlingapi.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_nbody.h"
#include <windows.h>
#include <winnt.h>
#include <winnls.h>
#include <stringapiset.h>
#include <stddef.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
static unsigned registrations, frees, coerces, failures;
static int reject_registration, reject_coercion;
static const char *const functions[] = {
#define UDF(name, id, shape, help, args) "xll_" #name,
#include "udf_list.h"
#undef UDF
};
static const char *const names[] = {
#define UDF(name, id, shape, help, args) "NBODY." #id,
#include "udf_list.h"
#undef UDF
};
#include "replay.c" // NOLINT(bugprone-suspicious-include): replay tests share the gate translation unit.
#include "docs.c" // NOLINT(bugprone-suspicious-include): document tests share the gate translation unit.
static int text_equal(const XLOPER12 *value, const char *text) {
    size_t len = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != len) { return 0; }
    for (size_t i = 0; i < len; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
static void check(int passed, int line, const char *test) { if (!passed) { ++failures; fprintf(stderr, "FAIL line %d: %s\n", line, test); } }
#define CHECK(test) check((test), __LINE__, #test)
__declspec(dllexport) int WINAPI MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args);
int WINAPI MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args) {
    static XCHAR module[] = {7, 'h', 'a', 'r', 'n', 'e', 's', 's'};
    if (function == xlGetName) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (function == xlFree) { ++frees; return xlretSuccess; }
    if (function == xlCoerce) {
        if (reject_coercion || count != 2 || args[0]->xltype != xltypeMulti) { return 1; }
        ++coerces;
        CHECK(args[1]->xltype == xltypeInt && args[1]->val.w == xltypeMulti);
        *result = *args[0]; return xlretSuccess;
    }
    if (function == xlfRegister) {
        unsigned index = registrations++;
        CHECK(count == 11);
        if (count != 11 || index >= sizeof(functions) / sizeof(*functions)) { return 1; }
        CHECK(text_equal(args[1], functions[index]));
        CHECK(text_equal(args[3], names[index]));
        CHECK(text_equal(args[2], replay_type(functions[index] + 4)));
        CHECK(text_equal(args[6], "ricemath nbody"));
        CHECK(args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0);
        result->xltype = reject_registration ? xltypeErr : xltypeNum;
        result->val.num = 1; return xlretSuccess;
    }
    return 1;
}
static void check_result(const XLOPER12 *result, const double *expected, size_t count) {
    CHECK(result != NULL);
    if (result == NULL) { return; }
    CHECK(result->xltype == xltypeMulti);
    CHECK(result->val.array.rows == 1);
    if (result->xltype != xltypeMulti) { return; }
    CHECK((size_t)result->val.array.rows * (size_t)result->val.array.columns == count);
    if (result->val.array.rows < 1 || result->val.array.columns < 1 || (size_t)result->val.array.rows * (size_t)result->val.array.columns != count || result->val.array.lparray == NULL) { return; }
    for (size_t i = 0; i < count; ++i) {
        CHECK(result->val.array.lparray[i].xltype == xltypeNum);
        uint64_t actual_bits = 0; uint64_t expected_bits = 0;
        memcpy(&actual_bits, &result->val.array.lparray[i].val.num, sizeof(actual_bits));
        memcpy(&expected_bits, &expected[i], sizeof(expected_bits)); CHECK(actual_bits == expected_bits);
    }
}
int main(int argc, char **argv) {
    WCHAR path[1024];
    if (argc < 3 || MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE library = LoadLibraryW(path);
    DWORD load_error = library == NULL ? GetLastError() : 0;
    union { FARPROC raw; int (WINAPI *lifecycle)(void); XLOPER12 *(WINAPI *stage)(XLOPER12 *, XLOPER12 *, double); XLOPER12 *(WINAPI *vector)(XLOPER12 *, XLOPER12 *); } entry;
    XLOPER12 cells[6] = {0};
    XLOPER12 other[6] = {0};
    XLOPER12 a = {0};
    XLOPER12 b = {0};
    double input[6] = {1, -2, 3, 4, 5, -6};
    const double rhs[6] = {2, 3, -4, 5, -6, 7};
    double expected[6];
    CHECK(library != NULL);
    if (library == NULL) {
        fprintf(stderr, "LoadLibraryW failed: Windows error %lu\n", load_error);
        return 1;
    }
    entry.raw = GetProcAddress(library, "xlAutoOpen"); CHECK(entry.raw != NULL);
    if (entry.raw == NULL) { return 1; }
    CHECK(entry.lifecycle() == 1); CHECK(registrations == 43); CHECK(frees == 1);
    for (size_t i = 0; i < 6; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = input[i]; other[i].xltype = xltypeNum; other[i].val.num = rhs[i]; }
    a.xltype = xltypeMulti; a.val.array.lparray = cells; a.val.array.rows = 2; a.val.array.columns = 3;
    b = a; b.val.array.lparray = other;
#define STAGE(name, core) do { entry.raw = GetProcAddress(library, "xll_" #name); CHECK(entry.raw != NULL); if (entry.raw != NULL) { memcpy(expected, input, sizeof(input)); CHECK(core(expected, 2, rhs, 2, -0.25, NULL) == 0); check_result(entry.stage(&a, &b, -0.25), expected, 6); CHECK(entry.stage(&a, &b, NAN)->val.err == xlerrNum); } } while (0)
    STAGE(kick, rm_nbody_kick); STAGE(drift, rm_nbody_drift);
    a.val.array.rows = 1; b.val.array.rows = 1;
#define VECTOR(name, core) do { entry.raw = GetProcAddress(library, "xll_" #name); CHECK(entry.raw != NULL); if (entry.raw != NULL) { CHECK(core(input, rhs, expected, NULL) == 0); check_result(entry.vector(&a, &b), expected, 3); cells[0].val.num = NAN; CHECK(entry.vector(&a, &b)->val.err == xlerrNum); CHECK(isnan(cells[0].val.num)); cells[0].val.num = input[0]; a.val.array.columns = 2; CHECK(entry.vector(&a, &b)->val.err == xlerrNum); a.val.array.columns = 3; reject_coercion = 1; CHECK(entry.vector(&a, &b)->val.err == xlerrValue); reject_coercion = 0; } } while (0)
    VECTOR(add, rm_nbody_add); VECTOR(sub, rm_nbody_sub);
    CHECK(replay(library, argv[2]) == 0);
    CHECK(docs_check(library));
    CHECK(coerces > 0); CHECK(frees > coerces);
    entry.raw = GetProcAddress(library, "xlAutoOpen"); CHECK(entry.raw != NULL); registrations = 0; reject_registration = 1; CHECK(entry.lifecycle() == 0);
    entry.raw = GetProcAddress(library, "xlAutoClose"); CHECK(entry.raw != NULL); if (entry.raw != NULL) { CHECK(entry.lifecycle() == 1); }
    CHECK(FreeLibrary(library) != 0);
    printf("XLL harness: %u failures, 43 UDFs checked\n", failures);
    return failures == 0 ? 0 : 1;
}
