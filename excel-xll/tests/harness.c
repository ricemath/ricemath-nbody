#include <minwindef.h>
#include <errhandlingapi.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_nbody.h"
#include "ricemath_nbody_x13.h"
#include "ricemath_nbody_hybrid.h"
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
/* Fixture replay shares the harness translation unit with the document check. */
#include <stdlib.h>
#include <errno.h>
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
/* Registration types of the uncertain forms: the inputs, then one standard deviation for each. */
static const char *uncertain_type(const char *name) {
    if (strcmp(name, "changeover_weight_u") == 0 || strcmp(name, "changeover_weight_derivative_u") == 0) { return "QBBBB$"; }
    if (strcmp(name, "hill_radius_u") == 0) { return "QBBBBBBBB$"; }
    if (strcmp(name, "mutual_hill_radius_u") == 0) { return "QBBBBBBBBBB$"; }
    return "";
}
/* Registration types of the tree, tiled, unit and hybrid forms: no fixture rows, checked in check_x13. */
static const char *x13_type(const char *name) {
    if (strcmp(name, "accelerations_tiled_nhp07") == 0 || strcmp(name, "accelerations_tree_bh86") == 0) { return "QQQBB$"; }
    if (strcmp(name, "henon_units_hm86") == 0) { return "QBBB$"; }
    if (strcmp(name, "version") == 0) { return "Q$"; }
    if (strcmp(name, "to_henon_hm86") == 0) { return "QQQQ$"; }
    if (strcmp(name, "to_physical") == 0 || strcmp(name, "from_physical") == 0) { return "QBBBQQ$"; }
    if (strcmp(name, "hybrid_c99") == 0) { return "QQQQQBBB$"; }
    if (strcmp(name, "hybrid_dll98") == 0) { return "QQQQQBBBBB$"; }
    return "";
}
static const char *replay_type(const char *name) { const char *unc = uncertain_type(name); if (unc[0] != '\0') { return unc; } unc = x13_type(name); if (unc[0] != '\0') { return unc; }  for (size_t i = 0; i < sizeof(replays) / sizeof(*replays); ++i) { if (strcmp(name, replays[i].name) == 0) { return replays[i].type; } } return ""; }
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
static int replay(HMODULE library, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { fprintf(stderr, "missing results file: %s\n", path); return 1; }
    char line[65536]; unsigned differences = 0; unsigned skipped = 0; unsigned rows = 0; unsigned f64 = 0; unsigned long expected = 0; int ended = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (ended) { ++differences; break; }
        size_t trim = strcspn(line, "\r\n");
        if (trim >= sizeof(line)) { ++differences; break; }
        line[trim] = '\0';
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
#include "docs.h"

/* Reference rows of tests/data/uncertain_reference.tsv against the _u functions of the XLL. */
typedef XLOPER12 *(WINAPI *Unc2)(double, double, double, double);
typedef XLOPER12 *(WINAPI *Unc4)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Unc5)(double, double, double, double, double, double, double, double, double, double);
static XLOPER12 *unc_invoke(FARPROC plain, FARPROC address, size_t n, const double *v, const double *u, int uncertain) {
    union { FARPROC raw; Unc2 two; Unc4 four; Unc5 five; XLOPER12 *(WINAPI *p2)(double, double); XLOPER12 *(WINAPI *p4)(double, double, double, double); XLOPER12 *(WINAPI *p5)(double, double, double, double, double); } e;
    e.raw = uncertain ? address : plain;
    if (n == 2) { return uncertain ? e.two(v[0], v[1], u[0], u[1]) : e.p2(v[0], v[1]); }
    if (n == 4) { return uncertain ? e.four(v[0], v[1], v[2], v[3], u[0], u[1], u[2], u[3]) : e.p4(v[0], v[1], v[2], v[3]); }
    return uncertain ? e.five(v[0], v[1], v[2], v[3], v[4], u[0], u[1], u[2], u[3], u[4]) : e.p5(v[0], v[1], v[2], v[3], v[4]);
}
static int unc_close(double got, double want) { return fabs(got - want) <= 1e-12 * fmax(1.0, fabs(want)); }
static size_t unc_list(char *field, double *out) { size_t n = 0; for (const char *part = strtok(field, ","); part != NULL && n < 5; part = strtok(NULL, ",")) { out[n++] = strtod(part, NULL); } return n; }
static size_t unc_split(char *line, char **f) {
    size_t count = 0;
    for (char *part = line; part != NULL && count < 7;) { f[count++] = part; char *next = strchr(part, '\t'); if (next != NULL) { *next++ = '\0'; } part = next; }
    return count;
}
/* Returns 0 when the row passes, 1 when it differs, 2 when no Excel function exists for it. */
static int unc_row(HMODULE library, char **f) {
    char symbol[96]; (void)snprintf(symbol, sizeof(symbol), "xll_%s_u", f[0]);
    FARPROC address = GetProcAddress(library, symbol);
    if (address == NULL) { return 2; } /* henon_units_hm86 has no Excel function */
    (void)snprintf(symbol, sizeof(symbol), "xll_%s", f[0]);
    FARPROC plain = GetProcAddress(library, symbol);
    double v[5] = {0}; double u[5] = {0};
    size_t n = unc_list(f[2], v); size_t m = unc_list(f[3], u);
    double want_value = strtod(f[4], NULL); double want_sd = strtod(f[6], NULL);
    if (plain == NULL || n != m || n < 2) { return 1; }
    XLOPER12 *p = unc_invoke(plain, address, n, v, u, 0);
    if (p == NULL || p->xltype != xltypeNum) { return 1; }
    double plain_value = p->val.num;
    XLOPER12 *r = unc_invoke(plain, address, n, v, u, 1);
    if (r == NULL || r->xltype != xltypeMulti || r->val.array.rows != 1 || r->val.array.columns != 3) { return 1; }
    const XLOPER12 *c = r->val.array.lparray;
    int ok = c[0].xltype == xltypeNum && c[1].xltype == xltypeNum && c[2].xltype == xltypeStr && c[2].val.str[0] == 0;
    ok = ok && replay_bits(c[0].val.num) == replay_bits(plain_value) && unc_close(c[0].val.num, want_value) && unc_close(c[1].val.num, want_sd);
    if (!ok) { fprintf(stderr, "uncertain reference difference: %s case %s\n", f[0], f[1]); }
    return ok ? 0 : 1;
}
static unsigned uncertain_reference(HMODULE library, const char *path) {
    FILE *file = fopen(path, "r");
    char line[2048]; unsigned bad = 0; unsigned rows = 0;
    if (file == NULL) { fprintf(stderr, "missing uncertain reference: %s\n", path); return 1; }
    while (fgets(line, sizeof(line), file) != NULL) {
        char *f[7];
        size_t trim = strcspn(line, "\r\n");
        if (trim >= sizeof(line)) { ++bad; continue; }
        line[trim] = '\0';
        if (line[0] == '#' || strncmp(line, "function\t", 9) == 0) { continue; }
        if (unc_split(line, f) != 7) { ++bad; continue; }
        int verdict = unc_row(library, f);
        if (verdict == 2) { continue; }
        bad += (unsigned)verdict; ++rows;
    }
    (void)fclose(file);
    if (rows != 10) { ++bad; }
    printf("XLL uncertain reference: %u rows, %u differences\n", rows, bad);
    return bad;
}
static int text_is(const XLOPER12 *cell, const char *text);
static int text_equal(const XLOPER12 *value, const char *text) {
    size_t len = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != len) { return 0; }
    for (size_t i = 0; i < len; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
static int text_is(const XLOPER12 *cell, const char *text) { return text_equal(cell, text); }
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
static void check_hill_cases(FARPROC plain, FARPROC fn) {
    const double v[4] = {1.0, 0.01, 0.0003, 1.3}; double u[4] = {0, 0.01, 0, 0};
    XLOPER12 *r = unc_invoke(plain, fn, 4, v, u, 1);
    CHECK(r != NULL && r->xltype == xltypeMulti && r->val.array.lparray[2].xltype == xltypeStr);
    if (r != NULL && r->xltype == xltypeMulti) { CHECK(text_is(&r->val.array.lparray[2], "near_limit: e")); }
    u[1] = 0; r = unc_invoke(plain, fn, 4, v, u, 1);
    CHECK(r != NULL && r->xltype == xltypeMulti && r->val.array.lparray[1].xltype == xltypeNum && r->val.array.lparray[1].val.num == 0.0);
    u[1] = -1; r = unc_invoke(plain, fn, 4, v, u, 1);
    CHECK(r != NULL && r->xltype == xltypeErr && r->val.err == xlerrNum);
    u[1] = NAN; r = unc_invoke(plain, fn, 4, v, u, 1);
    CHECK(r != NULL && r->xltype == xltypeErr && r->val.err == xlerrNum);
}
static void check_uncertain(HMODULE library, const char *fixtures) {
    char reference[1100]; (void)snprintf(reference, sizeof(reference), "%s/../data/uncertain_reference.tsv", fixtures);
    CHECK(uncertain_reference(library, reference) == 0);
    FARPROC plain = GetProcAddress(library, "xll_hill_radius"); FARPROC fn = GetProcAddress(library, "xll_hill_radius_u");
    CHECK(fn != NULL && plain != NULL);
    if (fn != NULL && plain != NULL) { check_hill_cases(plain, fn); }
}

/* The tree, tiled, unit and hybrid UDFs against the C exports they wrap: the same bits, and one invalid input each. */
typedef XLOPER12 *(WINAPI *Fn2R2S)(XLOPER12 *, XLOPER12 *, double, double);
typedef XLOPER12 *(WINAPI *Fn3R)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Fn3S2R)(double, double, double, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *FnHybrid99)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double);
typedef XLOPER12 *(WINAPI *FnHybrid98)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double, double, double);
enum { N = 3, N3 = 9, N4 = 12, N6 = 18, N7 = 21, CELLS = 195 };
typedef struct {
    double mu[N]; double pos[N3]; double vel[N3]; double rc[N];
    XLOPER12 cm[N]; XLOPER12 cp[N3]; XLOPER12 cv[N3]; XLOPER12 cr[N];
    XLOPER12 rm; XLOPER12 rp; XLOPER12 rv; XLOPER12 rr;
} X13;
typedef union { FARPROC raw; Fn2R2S two; Fn3R three; Fn3S2R units; FnHybrid99 c99; FnHybrid98 dll98; } X13Entry;
static void x13_init(X13 *x) {
    static const double mu[N] = {1.0, 0.001, 0.0005};
    static const double pos[N3] = {0, 0, 0, 1, 0, 0, 0, 1.6, 0.1};
    static const double vel[N3] = {0, 0, 0, 0, 1, 0, -0.8, 0, 0.05};
    static const double rc[N] = {0.1, 0.1, 0.1};
    memset(x, 0, sizeof(*x));
    memcpy(x->mu, mu, sizeof(mu)); memcpy(x->pos, pos, sizeof(pos)); memcpy(x->vel, vel, sizeof(vel)); memcpy(x->rc, rc, sizeof(rc));
    replay_range(&x->rm, x->cm, N, x->mu); replay_range(&x->rp, x->cp, N3, x->pos); replay_range(&x->rv, x->cv, N3, x->vel); replay_range(&x->rr, x->cr, N, x->rc);
}
static void check_x13_forces(HMODULE library, X13 *x) {
    X13Entry e;
    double a[N3] = {0};
    e.raw = GetProcAddress(library, "xll_accelerations_tiled_nhp07"); CHECK(e.raw != NULL);
    if (e.raw != NULL) {
        CHECK(rm_nbody_accelerations_tiled_nhp07(x->mu, N, x->pos, N, 0.01, 2, a, N, NULL) == 0);
        check_result(e.two(&x->rm, &x->rp, 0.01, 2), a, N3);
        const XLOPER12 *bad = e.two(&x->rm, &x->rp, 0.01, 0); CHECK(bad != NULL && bad->xltype == xltypeErr && bad->val.err == xlerrNum);
        bad = e.two(&x->rm, &x->rp, 0.01, 1.5); CHECK(bad != NULL && bad->xltype == xltypeErr && bad->val.err == xlerrNum);
    }
    e.raw = GetProcAddress(library, "xll_accelerations_tree_bh86"); CHECK(e.raw != NULL);
    if (e.raw != NULL) {
        size_t cells = CELLS; size_t size = rm_nbody_tree_node_size(); size_t align = rm_nbody_tree_node_align();
        unsigned char *raw = malloc(cells * size + align); CHECK(raw != NULL);
        if (raw != NULL) {
            size_t order[N] = {0};
            CHECK(rm_nbody_accelerations_tree_bh86(x->mu, N, x->pos, N, 0.01, 0.5, raw + (align - ((uintptr_t)raw % align)) % align, cells, order, N, a, N, NULL) == 0);
            check_result(e.two(&x->rm, &x->rp, 0.01, 0.5), a, N3); free(raw);
        }
        const XLOPER12 *bad = e.two(&x->rm, &x->rp, 0.01, -1.0); CHECK(bad != NULL && bad->xltype == xltypeErr && bad->val.err == xlerrNum);
    }
}
static void check_x13_units(HMODULE library, X13 *x) {
    X13Entry e;
    double want[3 + N7] = {0};
    e.raw = GetProcAddress(library, "xll_to_henon_hm86"); CHECK(e.raw != NULL);
    if (e.raw != NULL) {
        double m2[N]; double p2[N3]; double v2[N3];
        memcpy(m2, x->mu, sizeof(m2)); memcpy(p2, x->pos, sizeof(p2)); memcpy(v2, x->vel, sizeof(v2));
        CHECK(rm_nbody_to_henon_hm86(m2, N, p2, N, v2, N, want, NULL) == 0);
        memcpy(want + 3, m2, sizeof(m2)); memcpy(want + 3 + N, p2, sizeof(p2)); memcpy(want + 3 + N4, v2, sizeof(v2));
        check_result(e.three(&x->rm, &x->rp, &x->rv), want, 3 + N7);
        x->cm[0].val.num = -1.0; const XLOPER12 *bad = e.three(&x->rm, &x->rp, &x->rv); CHECK(bad != NULL && bad->xltype == xltypeErr && bad->val.err == xlerrNum); x->cm[0].val.num = x->mu[0];
    }
    for (int inverse = 0; inverse < 2; ++inverse) {
        e.raw = GetProcAddress(library, inverse ? "xll_from_physical" : "xll_to_physical"); CHECK(e.raw != NULL);
        if (e.raw == NULL) { continue; }
        double p2[N3]; double v2[N3]; memcpy(p2, x->pos, sizeof(p2)); memcpy(v2, x->vel, sizeof(v2));
        CHECK((inverse ? rm_nbody_from_physical(2.0, 3.0, 5.0, p2, N, v2, N, NULL) : rm_nbody_to_physical(2.0, 3.0, 5.0, p2, N, v2, N, NULL)) == 0);
        memcpy(want, p2, sizeof(p2)); memcpy(want + N3, v2, sizeof(v2));
        check_result(e.units(2.0, 3.0, 5.0, &x->rp, &x->rv), want, N6);
        const XLOPER12 *bad = e.units(0.0, 3.0, 5.0, &x->rp, &x->rv); CHECK(bad != NULL && bad->xltype == xltypeErr && bad->val.err == xlerrNum);
    }
}
static void check_x13_hybrid(HMODULE library, X13 *x) {
    X13Entry e;
    double want[3 + N7] = {0};
    e.raw = GetProcAddress(library, "xll_hybrid_c99"); CHECK(e.raw != NULL);
    if (e.raw != NULL) {
        double p2[N3]; double v2[N3]; double q[N3] = {0}; double w[N3] = {0}; uint8_t close[N] = {0};
        memcpy(p2, x->pos, sizeof(p2)); memcpy(v2, x->vel, sizeof(v2));
        CHECK(rm_nbody_hybrid_c99(x->mu, N, p2, N, v2, N, x->rc, N, q, N, w, N, close, N, 0.01, 20, 2, NULL) == 0);
        memcpy(want, p2, sizeof(p2)); memcpy(want + N3, v2, sizeof(v2));
        check_result(e.c99(&x->rm, &x->rp, &x->rv, &x->rr, 0.01, 20, 2), want, N6);
        const XLOPER12 *bad = e.c99(&x->rm, &x->rp, &x->rv, &x->rr, 0.01, 20, 0); CHECK(bad != NULL && bad->xltype == xltypeErr && bad->val.err == xlerrNum);
        bad = e.c99(&x->rm, &x->rp, &x->rv, &x->rr, 0.01, -1, 2); CHECK(bad != NULL && bad->xltype == xltypeErr && bad->val.err == xlerrNum);
    }
    e.raw = GetProcAddress(library, "xll_hybrid_dll98"); CHECK(e.raw != NULL);
    if (e.raw != NULL) {
        double p2[N3]; double v2[N3]; double q[N3] = {0}; double w[N3] = {0}; uint8_t close[N] = {0};
        memcpy(p2, x->pos, sizeof(p2)); memcpy(v2, x->vel, sizeof(v2));
        CHECK(rm_nbody_hybrid_dll98(x->mu, N, p2, N, v2, N, x->rc, N, q, N, w, N, close, N, 0.01, 20, 2, 2, 0.5, NULL) == 0);
        memcpy(want, p2, sizeof(p2)); memcpy(want + N3, v2, sizeof(v2));
        check_result(e.dll98(&x->rm, &x->rp, &x->rv, &x->rr, 0.01, 20, 2, 2, 0.5), want, N6);
        const XLOPER12 *bad = e.dll98(&x->rm, &x->rp, &x->rv, &x->rr, 0.01, 20, 256, 2, 0.5); CHECK(bad != NULL && bad->xltype == xltypeErr && bad->val.err == xlerrNum);
    }
}
static void check_x13(HMODULE library) {
    X13 x;
    x13_init(&x);
    check_x13_forces(library, &x); check_x13_units(library, &x); check_x13_hybrid(library, &x);
}
static void check_yoshida6(HMODULE library) {
    FARPROC raw = GetProcAddress(library, "xll_yoshida6");
    CHECK(raw != NULL);
    if (raw == NULL) { return; }
    const double mu[2] = {1.0, 0.001};
    double pos[6] = {0.0, 0.0, 0.0, 1.0, 0.0, 0.0};
    double vel[6] = {0.0, 0.0, 0.0, 0.0, 1.0, 0.0};
    double acc[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
    double want[18];
    CHECK(rm_nbody_yoshida6(mu, 2, pos, 2, vel, 2, acc, 2, 0.0, 0.01, 10, NULL) == 0);
    memcpy(want, pos, sizeof(pos)); memcpy(want + 6, vel, sizeof(vel)); memcpy(want + 12, acc, sizeof(acc));
    const double in_pos[6] = {0.0, 0.0, 0.0, 1.0, 0.0, 0.0};
    const double in_vel[6] = {0.0, 0.0, 0.0, 0.0, 1.0, 0.0};
    const double in_acc[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
    XLOPER12 ranges[4] = {0}; XLOPER12 cells[20] = {0};
    replay_range(&ranges[0], cells, 2, mu); replay_range(&ranges[1], cells + 2, 6, in_pos);
    replay_range(&ranges[2], cells + 8, 6, in_vel); replay_range(&ranges[3], cells + 14, 6, in_acc);
    double scalars[3] = {0.0, 0.01, 10.0};
    const XLOPER12 *got = invoke_SHAPE10(raw, ranges, scalars);
    int ok = same_result(got, want, 18, 0);
    CHECK(ok);
    scalars[0] = -1.0;
    const XLOPER12 *bad = invoke_SHAPE10(raw, ranges, scalars);
    CHECK(bad != NULL && bad->xltype == xltypeErr && bad->val.err == xlerrNum);
    if (ok) {
        for (size_t i = 0; i < sizeof(replays) / sizeof(*replays); ++i) {
            if (strcmp(replays[i].name, "yoshida6") == 0) { ++replays[i].valid; }
        }
    }
}
static void check_lifecycle(HMODULE library) {
    union { FARPROC raw; int (WINAPI *lifecycle)(void); } entry;
    entry.raw = GetProcAddress(library, "xlAutoOpen"); CHECK(entry.raw != NULL); registrations = 0; reject_registration = 1;
    if (entry.raw != NULL) { CHECK(entry.lifecycle() == 0); }
    entry.raw = GetProcAddress(library, "xlAutoClose"); CHECK(entry.raw != NULL);
    if (entry.raw != NULL) { CHECK(entry.lifecycle() == 1); }
}
static void check_last_functions(HMODULE library, const char *fixtures) {
    union { FARPROC raw; XLOPER12 *(WINAPI *henon)(double, double, double); XLOPER12 *(WINAPI *version)(void); } e;
    e.raw = GetProcAddress(library, "xll_version"); CHECK(e.raw != NULL);
    if (e.raw != NULL) {
        const XLOPER12 *r = e.version(); const char *v = rm_nbody_version();
        CHECK(r != NULL && r->xltype == xltypeStr);
        if (r != NULL && r->xltype == xltypeStr) {
            CHECK((size_t)r->val.str[0] == strlen(v));
            for (size_t i = 0; i < strlen(v); ++i) { CHECK(r->val.str[i + 1] == (unsigned char)v[i]); }
        }
    }
    e.raw = GetProcAddress(library, "xll_henon_units_hm86"); CHECK(e.raw != NULL);
    if (e.raw == NULL) { return; }
    char path[1100]; (void)snprintf(path, sizeof(path), "%s/../data/uncertain_reference.tsv", fixtures);
    FILE *file = fopen(path, "r"); CHECK(file != NULL); if (file == NULL) { return; }
    char line[2048]; unsigned rows = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        char *f[7]; if (unc_split(line, f) != 7 || strcmp(f[0], "henon_units_hm86_time") != 0) { continue; }
        double v[5] = {0}; CHECK(unc_list(f[2], v) == 3);
        const double want[3] = {v[1], v[0], strtod(f[4], NULL)};
        check_result(e.henon(v[0], v[1], v[2]), want, 3); ++rows;
    }
    (void)fclose(file); CHECK(rows == 2);
    const XLOPER12 *r = e.henon(0, 1, 1); CHECK(r != NULL && r->xltype == xltypeErr && r->val.err == xlerrNum);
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
    CHECK(entry.lifecycle() == 1); CHECK(registrations == 57); CHECK(frees == 1);
    for (size_t i = 0; i < 6; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = input[i]; other[i].xltype = xltypeNum; other[i].val.num = rhs[i]; }
    a.xltype = xltypeMulti; a.val.array.lparray = cells; a.val.array.rows = 2; a.val.array.columns = 3;
    b = a; b.val.array.lparray = other;
#define STAGE(name, core) do { entry.raw = GetProcAddress(library, "xll_" #name); CHECK(entry.raw != NULL); if (entry.raw != NULL) { memcpy(expected, input, sizeof(input)); CHECK(core(expected, 2, rhs, 2, -0.25, NULL) == 0); check_result(entry.stage(&a, &b, -0.25), expected, 6); CHECK(entry.stage(&a, &b, NAN)->val.err == xlerrNum); } } while (0)
    STAGE(kick, rm_nbody_kick); STAGE(drift, rm_nbody_drift);
    a.val.array.rows = 1; b.val.array.rows = 1;
#define VECTOR(name, core) do { entry.raw = GetProcAddress(library, "xll_" #name); CHECK(entry.raw != NULL); if (entry.raw != NULL) { CHECK(core(input, rhs, expected, NULL) == 0); check_result(entry.vector(&a, &b), expected, 3); cells[0].val.num = NAN; CHECK(entry.vector(&a, &b)->val.err == xlerrNum); CHECK(isnan(cells[0].val.num)); cells[0].val.num = input[0]; a.val.array.columns = 2; CHECK(entry.vector(&a, &b)->val.err == xlerrNum); a.val.array.columns = 3; reject_coercion = 1; CHECK(entry.vector(&a, &b)->val.err == xlerrValue); reject_coercion = 0; } } while (0)
    VECTOR(add, rm_nbody_add); VECTOR(sub, rm_nbody_sub);
    check_yoshida6(library);
    CHECK(replay(library, argv[2]) == 0);
    CHECK(docs_check(library));
    const char *fixtures = argc > 3 ? argv[3] : "../../tests/fixtures";
    check_uncertain(library, fixtures);
    check_x13(library);
    check_last_functions(library, fixtures);
    CHECK(coerces > 0); CHECK(frees > coerces);
    check_lifecycle(library);
    CHECK(FreeLibrary(library) != 0);
    printf("XLL harness: %u failures, 57 UDFs checked\n", failures);
    return failures == 0 ? 0 : 1;
}
