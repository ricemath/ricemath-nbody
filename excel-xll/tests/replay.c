/* Standalone fixture replay: the same replay as harness.c, in its own translation unit. */
#include <minwindef.h>
#include <errhandlingapi.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_nbody.h"
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <errno.h>
static const char *const functions[] = {
#define UDF(name, id, shape, help, args) "xll_" #name,
#include "udf_list.h"
#undef UDF
};
const char *replay_type(const char *name);
int replay(HMODULE library, const char *path);
typedef XLOPER12 *(*Invoke)(FARPROC, XLOPER12 *, const double *);
static XLOPER12 *invoke_SHAPE1(FARPROC address, XLOPER12 *r, const double *s) { union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double, XLOPER12 *); } entry; entry.raw = address; return entry.call(&r[0], &r[1], s[0], &r[2]); }
static XLOPER12 *invoke_SHAPE2(FARPROC address, XLOPER12 *r, const double *s) { union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double); } entry; entry.raw = address; return entry.call(&r[0], &r[1], &r[2], s[0]); }
static XLOPER12 *invoke_SHAPE3(FARPROC address, XLOPER12 *r, const double *s) { (void)s; union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *); } entry; entry.raw = address; return entry.call(&r[0], &r[1]); }
static XLOPER12 *invoke_SHAPE4(FARPROC address, XLOPER12 *r, const double *s) { (void)s; union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, XLOPER12 *); } entry; entry.raw = address; return entry.call(&r[0], &r[1], &r[2]); }
static XLOPER12 *invoke_SHAPE5(FARPROC address, XLOPER12 *r, const double *s) { return invoke_SHAPE4(address, r, s); }
static XLOPER12 *invoke_SHAPE6(FARPROC address, XLOPER12 *r, const double *s) { (void)s; union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, XLOPER12 *); } entry; entry.raw = address; return entry.call(&r[0], &r[1], &r[2]); }
static XLOPER12 *invoke_SHAPE7(FARPROC address, XLOPER12 *r, const double *s) { (void)s; union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *); } entry; entry.raw = address; return entry.call(&r[0], &r[1]); }
static XLOPER12 *invoke_SHAPE8(FARPROC address, XLOPER12 *r, const double *s) { (void)s; union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *); } entry; entry.raw = address; return entry.call(&r[0], &r[1]); }
static XLOPER12 *invoke_SHAPE9(FARPROC address, XLOPER12 *r, const double *s) { (void)r; union { FARPROC raw; XLOPER12 *(WINAPI *call)(double, double, double, double); } entry; entry.raw = address; return entry.call(s[0], s[1], s[2], s[3]); }
static XLOPER12 *invoke_SHAPE10(FARPROC address, XLOPER12 *r, const double *s) { union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double); } entry; entry.raw = address; return entry.call(&r[0], &r[1], &r[2], &r[3], s[0], s[1], s[2]); }
static XLOPER12 *invoke_SHAPE11(FARPROC address, XLOPER12 *r, const double *s) { (void)s; union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *); } entry; entry.raw = address; return entry.call(&r[0], &r[1], &r[2], &r[3], &r[4]); }
static XLOPER12 *invoke_SHAPE12(FARPROC address, XLOPER12 *r, const double *s) { (void)s; union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *); } entry; entry.raw = address; return entry.call(&r[0]); }
static XLOPER12 *invoke_SHAPE13(FARPROC address, XLOPER12 *r, const double *s) { union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double); } entry; entry.raw = address; return entry.call(&r[0], &r[1], &r[2], &r[3], s[0]); }
static XLOPER12 *invoke_SHAPE14(FARPROC address, XLOPER12 *r, const double *s) { union { FARPROC raw; XLOPER12 *(WINAPI *call)(double, XLOPER12 *); } entry; entry.raw = address; return entry.call(s[0], &r[0]); }
static XLOPER12 *invoke_SHAPE15(FARPROC address, XLOPER12 *r, const double *s) { (void)s; union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *); } entry; entry.raw = address; return entry.call(&r[0], &r[1]); }
static XLOPER12 *invoke_SHAPE16(FARPROC address, XLOPER12 *r, const double *s) { (void)s; union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *); } entry; entry.raw = address; return entry.call(&r[0], &r[1]); }
static XLOPER12 *invoke_SHAPE17(FARPROC address, XLOPER12 *r, const double *s) { (void)s; union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *); } entry; entry.raw = address; return entry.call(&r[0]); }
static XLOPER12 *invoke_SHAPE18(FARPROC address, XLOPER12 *r, const double *s) { (void)r; union { FARPROC raw; XLOPER12 *(WINAPI *call)(double, double); } entry; entry.raw = address; return entry.call(s[0], s[1]); }
static XLOPER12 *invoke_SHAPE19(FARPROC address, XLOPER12 *r, const double *s) { (void)r; union { FARPROC raw; XLOPER12 *(WINAPI *call)(double, double, double, double, double); } entry; entry.raw = address; return entry.call(s[0], s[1], s[2], s[3], s[4]); }
static XLOPER12 *invoke_SHAPE20(FARPROC address, XLOPER12 *r, const double *s) { union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double); } entry; entry.raw = address; return entry.call(&r[0], &r[1], &r[2], &r[3], s[0], s[1]); }
static XLOPER12 *invoke_SHAPE21(FARPROC address, XLOPER12 *r, const double *s) { union { FARPROC raw; XLOPER12 *(WINAPI *call)(double, XLOPER12 *, XLOPER12 *, double, XLOPER12 *, XLOPER12 *); } entry; entry.raw = address; return entry.call(s[0], &r[0], &r[1], s[1], &r[2], &r[3]); }
static XLOPER12 *invoke_SHAPE22(FARPROC address, XLOPER12 *r, const double *s) { (void)s; union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, XLOPER12 *); } entry; entry.raw = address; return entry.call(&r[0], &r[1], &r[2]); }
static XLOPER12 *invoke_SHAPE23(FARPROC address, XLOPER12 *r, const double *s) { (void)s; union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *); } entry; entry.raw = address; return entry.call(&r[0], &r[1]); }
static XLOPER12 *invoke_SHAPE24(FARPROC address, XLOPER12 *r, const double *s) { union { FARPROC raw; XLOPER12 *(WINAPI *call)(double, XLOPER12 *, XLOPER12 *); } entry; entry.raw = address; return entry.call(s[0], &r[0], &r[1]); }
static XLOPER12 *invoke_SHAPE25(FARPROC address, XLOPER12 *r, const double *s) { union { FARPROC raw; XLOPER12 *(WINAPI *call)(double, XLOPER12 *, XLOPER12 *, double); } entry; entry.raw = address; return entry.call(s[0], &r[0], &r[1], s[1]); }
static XLOPER12 *invoke_SHAPE26(FARPROC address, XLOPER12 *r, const double *s) { union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double); } entry; entry.raw = address; return entry.call(&r[0], &r[1], &r[2], &r[3], &r[4], &r[5], s[0], s[1]); }
static XLOPER12 *invoke_SHAPE27(FARPROC address, XLOPER12 *r, const double *s) { union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double); } entry; entry.raw = address; return entry.call(&r[0], &r[1], &r[2], &r[3], &r[4], &r[5], s[0], s[1], s[2]); }
static XLOPER12 *invoke_STAGE(FARPROC address, XLOPER12 *r, const double *s) { union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double); } entry; entry.raw = address; return entry.call(&r[0], &r[1], s[0]); }
static XLOPER12 *invoke_VECTOR(FARPROC address, XLOPER12 *r, const double *s) { (void)s; union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *); } entry; entry.raw = address; return entry.call(&r[0], &r[1]); }
typedef struct { const char *name, *layout, *type; Invoke invoke; unsigned valid; } Replay;
/* Wire descriptors: N body count, s scalar, m mass range, v body vectors,
 * f fixed vector. Digits select formal array/scalar slots, z supplies zero work. */
static Replay replays[] = {
    {"accelerations", "Ns0m0v1z2", "QQQBQ$", invoke_SHAPE1, 0},     {"energy", "Ns0m0v1v2", "QQQQB$", invoke_SHAPE2, 0},     {"momentum", "Nm0v1", "QQQ$", invoke_SHAPE3, 0},     {"angular_momentum", "Nm0v1v2", "QQQQ$", invoke_SHAPE4, 0},
    {"center_of_mass", "Nm0v1v2", "QQQQ$", invoke_SHAPE5, 0},     {"to_center_of_mass_frame", "Nm0v1v2", "QQQQ$", invoke_SHAPE6, 0},     {"min_free_fall_time", "Nm0v1", "QQQ$", invoke_SHAPE7, 0},     {"min_crossing_time", "Nv0v1", "QQQ$", invoke_SHAPE8, 0},
    {"hill_radius", "s0s1s2s3", "QBBBB$", invoke_SHAPE9, 0},     {"virial_ratio", "Ns0m0v1v2", "QQQQB$", invoke_SHAPE2, 0},     {"leapfrog_kdk", "Ns0s1s2m0v1v2v3", "QQQQQBBB$", invoke_SHAPE10, 0},     {"leapfrog_dkd", "Ns0s1s2m0v1v2v3", "QQQQQBBB$", invoke_SHAPE10, 0},
    {"yoshida4", "Ns0s1s2m0v1v2v3", "QQQQQBBB$", invoke_SHAPE10, 0},     {"yoshida6", "Ns0s1s2m0v1v2v3", "QQQQQBBB$", invoke_SHAPE10, 0},     {"triple_jump6", "Ns0s1s2m0v1v2v3", "QQQQQBBB$", invoke_SHAPE10, 0},     {"triple_jump8", "Ns0s1s2m0v1v2v3", "QQQQQBBB$", invoke_SHAPE10, 0},     {"to_jacobi", "Nm0v1v2z3z4", "QQQQQQ$", invoke_SHAPE11, 0},
    {"from_jacobi", "Nm0v1v2z3z4", "QQQQQQ$", invoke_SHAPE11, 0},     {"closest_pair", "Nv0", "QQ$", invoke_SHAPE12, 0},     {"linear_closest_approach", "f0f1f2f3s0", "QQQQQB$", invoke_SHAPE13, 0},     {"scale", "s0f0", "QBQ$", invoke_SHAPE14, 0},
    {"dot", "f0f1", "QQQ$", invoke_SHAPE15, 0},     {"cross", "f0f1", "QQQ$", invoke_SHAPE16, 0},     {"norm", "f0", "QQ$", invoke_SHAPE17, 0},     {"changeover_weight", "s0s1", "QBB$", invoke_SHAPE18, 0},
    {"changeover_weight_derivative", "s0s1", "QBB$", invoke_SHAPE18, 0},     {"mutual_hill_radius", "s0s1s2s3s4", "QBBBBB$", invoke_SHAPE19, 0},     {"linear_collision_time", "f0f1f2f3s0s1", "QQQQQBB$", invoke_SHAPE20, 0},     {"merge_pair", "s0f0f1s1f2f3", "QBQQBQQ$", invoke_SHAPE21, 0},
    {"suzuki4", "Ns0s1s2m0v1v2v3", "QQQQQBBB$", invoke_SHAPE10, 0},     {"suzuki6", "Ns0s1s2m0v1v2v3", "QQQQQBBB$", invoke_SHAPE10, 0},     {"moment_of_inertia", "Nm0v1", "QQQ$", invoke_SHAPE7, 0},     {"moment_of_inertia_rate", "Nm0v1v2", "QQQQ$", invoke_SHAPE22, 0},
    {"inertia_tensor", "Nm0v1", "QQQ$", invoke_SHAPE23, 0},     {"pair_semi_major_axis", "s0f0f1", "QBQQ$", invoke_SHAPE24, 0},     {"pair_eccentricity", "s0f0f1", "QBQQ$", invoke_SHAPE24, 0},     {"min_pair_period", "Nm0v1v2", "QQQQ$", invoke_SHAPE22, 0},
    {"kepler_drift", "s0s1f0f1", "QBQQB$", invoke_SHAPE25, 0},     {"wisdom_holman", "Ns0s1m0v1v2v3v4v5", "QQQQQQQBB$", invoke_SHAPE26, 0},     {"leapfrog_kdk_compensated", "Ns0s1s2m0v1v2v3v4v5", "QQQQQQQBBB$", invoke_SHAPE27, 0},     {"kick", "Ns0v0v1", "QQQB$", invoke_STAGE, 0},
    {"drift", "Ns0v0v1", "QQQB$", invoke_STAGE, 0},     {"add", "f0f1", "QQQ$", invoke_VECTOR, 0},     {"sub", "f0f1", "QQQ$", invoke_VECTOR, 0},
};
const char *replay_type(const char *name) { for (size_t i = 0; i < sizeof(replays) / sizeof(*replays); ++i) { if (strcmp(name, replays[i].name) == 0) { return replays[i].type; } } return ""; }
static int hex_values(char *field, double *values, size_t *count) {
    *count = 0;
    if (strcmp(field, "-") == 0) { return 1; }
    for (char *part = field; part != NULL;) {
        char *next = strchr(part, ','); if (next != NULL) { *next++ = '\0'; }
        if (strlen(part) != 16 || *count >= 2048 || strspn(part, "0123456789abcdefABCDEF") != 16) { return 0; }
        char *end = NULL; errno = 0; uint64_t bits = strtoull(part, &end, 16);
        if (errno != 0 || end == NULL || *end != '\0') { return 0; }
        memcpy(&values[*count], &bits, sizeof(bits)); ++*count; part = next;
    }
    return 1;
}
static size_t replay_count(char kind, size_t bodies) { if (kind == 'f') { return 3; } return kind == 'm' ? bodies : bodies * 3; }
static void replay_range(XLOPER12 *range, XLOPER12 *cells, size_t count, const double *input) {
    range->xltype = xltypeMulti; range->val.array.rows = 1; range->val.array.columns = (int32_t)count; range->val.array.lparray = cells;
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = input == NULL ? 0 : input[i]; }
}
static int replay_body_count(double value) { return value >= 0 && value <= 256 && (double)(size_t)value == value; }
static int replay_scalar(double *out, const double *input, size_t *offset, size_t length) { if (*offset >= length) { return 0; } *out = input[(*offset)++]; return 1; }
static XLOPER12 *replay_call(Replay *row, FARPROC address, const double *input, size_t length) {
    XLOPER12 ranges[6] = {0}; XLOPER12 cells[4096] = {0}; double scalars[5] = {0};
    size_t offset = 0; size_t used = 0; size_t bodies = 0;
    const char *layout = row->layout;
    if (*layout == 'N') { if (length == 0 || !replay_body_count(input[0])) { return NULL; } bodies = (size_t)input[offset++]; ++layout; }
    for (const char *p = layout; *p != '\0'; ++p) {
        char kind = *p++; size_t slot = (size_t)(*p - '0');
        if (kind == 's') { if (!replay_scalar(&scalars[slot], input, &offset, length)) { return NULL; } continue; }
        size_t count = replay_count(kind, bodies);
        if (used + count > 4096 || (kind != 'z' && offset + count > length)) { return NULL; }
        replay_range(&ranges[slot], cells + used, count, kind == 'z' ? NULL : input + offset);
        used += count; if (kind != 'z') { offset += count; }
    }
    return offset == length ? row->invoke(address, ranges, scalars) : NULL;
}
static uint64_t replay_bits(double value) { uint64_t bits = 0; memcpy(&bits, &value, sizeof(bits)); return bits; }
static int same_result(const XLOPER12 *got, const double *want, size_t count, int32_t status) {
    if (got == NULL) { return 0; }
    if (status != 0 || count == 0) {
        int32_t kind = rm_nbody_error_kind(status);
        int code = status == 0 || kind == RM_NBODY_INVALID_INPUT || kind == RM_NBODY_NO_VALUE ? xlerrNum : xlerrValue;
        return got->xltype == xltypeErr && got->val.err == code;
    }
    if (count == 1) { return got->xltype == xltypeNum && replay_bits(got->val.num) == replay_bits(*want); }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != (int32_t)count || got->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        const XLOPER12 *cell = &got->val.array.lparray[i];
        if (cell->xltype != xltypeNum || replay_bits(cell->val.num) != replay_bits(want[i])) { return 0; }
    }
    return 1;
}
static unsigned replay_line(HMODULE library, char **f, unsigned *skipped) {
    if (strcmp(f[1], "f64") != 0) { return 0; }
    for (size_t i = 0; i < sizeof(replays) / sizeof(*replays); ++i) {
        Replay *row = &replays[i]; if (strcmp(row->name, f[2]) != 0) { continue; }
        char symbol[96]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", row->name);
        FARPROC address = GetProcAddress(library, symbol);
        if (address == NULL) { ++*skipped; return 0; }
        double input[2048] = {0}; double want[2048] = {0}; size_t length = 0; size_t count = 0;
        if (!hex_values(f[4], input, &length) || !hex_values(f[5], want, &count)) { return 1; }
        char *end = NULL; errno = 0; long status = strtol(f[6], &end, 10);
        if (end == NULL || *end != '\0' || errno != 0 || status < 0) { return 1; }
        int equal = same_result(replay_call(row, address, input, length), want, count, (int32_t)status);
        if (equal && status == 0 && count > 0) { ++row->valid; }
        return equal ? 0 : 1;
    }
    ++*skipped; return 0;
}
static unsigned replay_coverage(HMODULE library) {
    unsigned differences = 0;
    for (size_t i = 0; i < sizeof(replays) / sizeof(*replays); ++i) {
        char symbol[96]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", replays[i].name); int registered = 0;
        for (size_t j = 0; j < sizeof(functions) / sizeof(*functions); ++j) { if (strcmp(symbol, functions[j]) == 0) { registered = 1; } }
        if (!registered || GetProcAddress(library, symbol) == NULL || replays[i].valid == 0) { fprintf(stderr, "missing C export UDF or valid replay: rm_nbody_%s\n", replays[i].name); ++differences; }
    }
    return differences;
}
static int replay_fields(char *line, char **fields) {
    char *part = line; size_t count = 0;
    while (part != NULL && count < 8) { fields[count++] = part; char *next = strchr(part, '\t'); if (next != NULL) { *next++ = '\0'; } part = next; }
    return count == 8 && part == NULL && strcmp(fields[0], "R") == 0;
}
int replay(HMODULE library, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { fprintf(stderr, "missing results file: %s\n", path); return 1; }
    char line[65536]; unsigned differences = 0; unsigned skipped = 0; unsigned rows = 0; unsigned f64 = 0; unsigned long expected = 0; int ended = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (ended) { ++differences; break; }
        line[strcspn(line, "\r\n")] = '\0';
        if (strncmp(line, "END ", 4) == 0) { char *end = NULL; errno = 0; expected = strtoul(line + 4, &end, 10); ended = end != line + 4 && *end == '\0' && errno == 0; continue; }
        char *fields[8];
        if (!replay_fields(line, fields)) { ++differences; continue; }
        ++rows; if (strcmp(fields[1], "f64") == 0) { ++f64; }
        unsigned bad = replay_line(library, fields, &skipped);
        if (bad != 0 && differences < 10) { fprintf(stderr, "replay difference: %s %s %s\n", fields[1], fields[2], fields[3]); }
        differences += bad;
    }
    if (ferror(file) || !ended || expected != rows) { ++differences; }
    (void)fclose(file);
    differences += replay_coverage(library);
    printf("XLL replay: %u f64 lines, %u unregistered lines, %u differences (%u total rows)\n", f64, skipped, differences, rows);
    return differences == 0 ? 0 : 1;
}
