/* .Call layer of the R package ricemathnbody:one entry point that calls a function of the C library. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_nbody.h"
#include "ricemath_nbody_uncertain.h"
#include "ricemath_nbody_x13.h"
#include "ricemath_nbody_hybrid.h"

#define MAXARG 12

typedef int32_t (*wrapper)(double **a, const size_t *n, double *out, size_t *outn,
                           rm_nbody_error_detail *d);

#define W(name)                                                                              \
    static int32_t w_##name(double **a, const size_t *n, double *out, size_t *outn,          \
                            rm_nbody_error_detail *d)

/* Append the list src (three numbers for each of the bodies) to the output. */
static void put(double *out, size_t *outn, const double *src, size_t bodies)
{
    memcpy(out + *outn, src, 3 * bodies * sizeof(double));
    *outn += 3 * bodies;
}

/* nb_run has checked that the step count is a whole number in range. */
static uint32_t steps_of(double x)
{
    return (uint32_t)x;
}

W(accelerations)
{
    *outn = 3 * n[1];
    return rm_nbody_accelerations(a[0], n[0], a[1], n[1], a[2][0], out, n[1], d);
}
W(energy)
{
    *outn = 1;
    return rm_nbody_energy(a[0], n[0], a[1], n[1], a[2], n[2], a[3][0], out, d);
}
W(virial_ratio)
{
    *outn = 1;
    return rm_nbody_virial_ratio(a[0], n[0], a[1], n[1], a[2], n[2], a[3][0], out, d);
}
W(momentum)
{
    *outn = 3;
    return rm_nbody_momentum(a[0], n[0], a[1], n[1], out, d);
}
W(angular_momentum)
{
    *outn = 3;
    return rm_nbody_angular_momentum(a[0], n[0], a[1], n[1], a[2], n[2], out, d);
}
W(center_of_mass)
{
    *outn = 6;
    return rm_nbody_center_of_mass(a[0], n[0], a[1], n[1], a[2], n[2], out, out + 3, d);
}
W(to_center_of_mass_frame)
{
    int32_t s = rm_nbody_to_center_of_mass_frame(a[0], n[0], a[1], n[1], a[2], n[2], d);
    put(out, outn, a[1], n[1]);
    put(out, outn, a[2], n[2]);
    return s;
}
W(min_free_fall_time)
{
    *outn = 1;
    return rm_nbody_min_free_fall_time(a[0], n[0], a[1], n[1], out, d);
}
W(min_crossing_time)
{
    *outn = 1;
    return rm_nbody_min_crossing_time(a[0], n[0], a[1], n[1], out, d);
}
W(moment_of_inertia)
{
    *outn = 1;
    return rm_nbody_moment_of_inertia(a[0], n[0], a[1], n[1], out, d);
}
W(moment_of_inertia_rate)
{
    *outn = 1;
    return rm_nbody_moment_of_inertia_rate(a[0], n[0], a[1], n[1], a[2], n[2], out, d);
}
W(inertia_tensor)
{
    *outn = 9;
    return rm_nbody_inertia_tensor(a[0], n[0], a[1], n[1], out, d);
}
W(min_pair_period)
{
    *outn = 1;
    return rm_nbody_min_pair_period(a[0], n[0], a[1], n[1], a[2], n[2], out, d);
}
W(hill_radius)
{
    *outn = 1;
    return rm_nbody_hill_radius(a[0][0], a[1][0], a[2][0], a[3][0], out, d);
}
W(mutual_hill_radius)
{
    *outn = 1;
    return rm_nbody_mutual_hill_radius(a[0][0], a[1][0], a[2][0], a[3][0], a[4][0], out, d);
}
W(changeover_weight)
{
    *outn = 1;
    return rm_nbody_changeover_weight(a[0][0], a[1][0], out, d);
}
W(changeover_weight_derivative)
{
    *outn = 1;
    return rm_nbody_changeover_weight_derivative(a[0][0], a[1][0], out, d);
}

#define INTEGRATOR(fn)                                                                       \
    W(fn)                                                                                    \
    {                                                                                        \
        int32_t s = rm_nbody_##fn(a[0], n[0], a[1], n[1], a[2], n[2], a[3], n[3], a[4][0],   \
                                  a[5][0], steps_of(a[6][0]), d);                            \
        put(out, outn, a[1], n[1]);                                                          \
        put(out, outn, a[2], n[2]);                                                          \
        put(out, outn, a[3], n[3]);                                                          \
        return s;                                                                            \
    }
INTEGRATOR(leapfrog_kdk)
INTEGRATOR(leapfrog_dkd)
INTEGRATOR(yoshida4)
INTEGRATOR(yoshida6)
INTEGRATOR(triple_jump6)
INTEGRATOR(triple_jump8)
INTEGRATOR(suzuki4)
INTEGRATOR(suzuki6)

W(leapfrog_kdk_compensated)
{
    int32_t s = rm_nbody_leapfrog_kdk_compensated(a[0], n[0], a[1], n[1], a[2], n[2], a[3], n[3],
                                                  a[4], n[4], a[5], n[5], a[6][0], a[7][0],
                                                  steps_of(a[8][0]), d);
    for (int k = 1; k <= 5; k++) {
        put(out, outn, a[k], n[k]);
    }
    return s;
}
W(wisdom_holman)
{
    int32_t s = rm_nbody_wisdom_holman(a[0], n[0], a[1], n[1], a[2], n[2], a[3], n[3], a[4], n[4],
                                       a[5], n[5], a[6][0], steps_of(a[7][0]), d);
    for (int k = 1; k <= 5; k++) {
        put(out, outn, a[k], n[k]);
    }
    return s;
}
W(to_jacobi)
{
    *outn = 3 * (n[1] + n[2]);
    return rm_nbody_to_jacobi(a[0], n[0], a[1], n[1], a[2], n[2], out, n[1], out + 3 * n[1], n[2],
                              d);
}
W(from_jacobi)
{
    *outn = 3 * (n[1] + n[2]);
    return rm_nbody_from_jacobi(a[0], n[0], a[1], n[1], a[2], n[2], out, n[1], out + 3 * n[1],
                                n[2], d);
}
W(closest_pair)
{
    size_t i = 0;
    size_t j = 0;
    double dist = 0.0;
    int32_t s = rm_nbody_closest_pair(a[0], n[0], &i, &j, &dist, d);
    out[0] = (double)i;
    out[1] = (double)j;
    out[2] = dist;
    *outn = 3;
    return s;
}
W(linear_closest_approach)
{
    *outn = 2;
    return rm_nbody_linear_closest_approach(a[0], a[1], a[2], a[3], a[4][0], out, d);
}
W(linear_collision_time)
{
    size_t present = 0;
    int32_t s = rm_nbody_linear_collision_time(a[0], a[1], a[2], a[3], a[4][0], a[5][0], &present,
                                               out + 1, d);
    out[0] = (double)present;
    *outn = 2;
    return s;
}
W(merge_pair)
{
    *outn = 7;
    return rm_nbody_merge_pair(a[0][0], a[1], a[2], a[3][0], a[4], a[5], out, d);
}
W(pair_semi_major_axis)
{
    *outn = 1;
    return rm_nbody_pair_semi_major_axis(a[0][0], a[1], a[2], out, d);
}
W(pair_eccentricity)
{
    *outn = 1;
    return rm_nbody_pair_eccentricity(a[0][0], a[1], a[2], out, d);
}
W(kepler_drift)
{
    *outn = 6;
    return rm_nbody_kepler_drift(a[0][0], a[1], a[2], a[3][0], out, d);
}
W(add)
{
    *outn = 3;
    return rm_nbody_add(a[0], a[1], out, d);
}
W(sub)
{
    *outn = 3;
    return rm_nbody_sub(a[0], a[1], out, d);
}
W(scale)
{
    *outn = 3;
    return rm_nbody_scale(a[0][0], a[1], out, d);
}
W(dot)
{
    *outn = 1;
    return rm_nbody_dot(a[0], a[1], out, d);
}
W(cross)
{
    *outn = 3;
    return rm_nbody_cross(a[0], a[1], out, d);
}
W(norm)
{
    *outn = 1;
    return rm_nbody_norm(a[0], out, d);
}
W(kick)
{
    int32_t s = rm_nbody_kick(a[0], n[0], a[1], n[1], a[2][0], d);
    put(out, outn, a[0], n[0]);
    return s;
}
W(drift)
{
    int32_t s = rm_nbody_drift(a[0], n[0], a[1], n[1], a[2][0], d);
    put(out, outn, a[0], n[0]);
    return s;
}

W(accelerations_tiled_nhp07)
{
    *outn = 3 * n[1];
    return rm_nbody_accelerations_tiled_nhp07(a[0], n[0], a[1], n[1], a[2][0], (size_t)a[3][0], out,
                                              n[1], d);
}
/* The tree needs work cells: 8 per body and 64 more serve a close pair (see the module doc). */
W(accelerations_tree_bh86)
{
    size_t cells = 8 * n[1] + 64;
    size_t size = rm_nbody_tree_node_size();
    size_t align = rm_nbody_tree_node_align();
    char *raw = (char *)R_alloc(cells * size + align, 1);
    void *nodes = (void *)(((uintptr_t)raw + align - 1) / align * align);
    size_t *order = (size_t *)R_alloc(n[1] + 1, sizeof(size_t));
    *outn = 3 * n[1];
    return rm_nbody_accelerations_tree_bh86(a[0], n[0], a[1], n[1], a[2][0], a[3][0], nodes, cells,
                                            order, n[1], out, n[1], d);
}
W(henon_units_hm86)
{
    *outn = 3;
    return rm_nbody_henon_units_hm86(a[0][0], a[1][0], a[2][0], out, d);
}
/* Answer: the three unit sizes (length, mass, time), then mu, pos, vel as changed. */
W(to_henon_hm86)
{
    int32_t s = rm_nbody_to_henon_hm86(a[0], n[0], a[1], n[1], a[2], n[2], out, d);
    *outn = 3;
    memcpy(out + 3, a[0], n[0] * sizeof(double));
    *outn += n[0];
    put(out, outn, a[1], n[1]);
    put(out, outn, a[2], n[2]);
    return s;
}
W(to_physical)
{
    int32_t s = rm_nbody_to_physical(a[0][0], a[1][0], a[2][0], a[3], n[3], a[4], n[4], d);
    put(out, outn, a[3], n[3]);
    put(out, outn, a[4], n[4]);
    return s;
}
W(from_physical)
{
    int32_t s = rm_nbody_from_physical(a[0][0], a[1][0], a[2][0], a[3], n[3], a[4], n[4], d);
    put(out, outn, a[3], n[3]);
    put(out, outn, a[4], n[4]);
    return s;
}
/* Work lists of the hybrid integrators; the answer is pos, then vel. */
W(hybrid_c99)
{
    double *q = (double *)R_alloc(3 * n[1] + 1, sizeof(double));
    double *v = (double *)R_alloc(3 * n[1] + 1, sizeof(double));
    uint8_t *close = (uint8_t *)R_alloc(n[1] + 1, 1);
    int32_t s = rm_nbody_hybrid_c99(a[0], n[0], a[1], n[1], a[2], n[2], a[3], n[3], q, n[1], v,
                                    n[1], close, n[1], a[4][0], steps_of(a[5][0]),
                                    steps_of(a[6][0]), d);
    put(out, outn, a[1], n[1]);
    put(out, outn, a[2], n[2]);
    return s;
}
W(hybrid_dll98)
{
    double *q = (double *)R_alloc(3 * n[1] + 1, sizeof(double));
    double *v = (double *)R_alloc(3 * n[1] + 1, sizeof(double));
    uint8_t *close = (uint8_t *)R_alloc(n[1] + 1, 1);
    int32_t s = rm_nbody_hybrid_dll98(a[0], n[0], a[1], n[1], a[2], n[2], a[3], n[3], q, n[1], v,
                                      n[1], close, n[1], a[4][0], steps_of(a[5][0]),
                                      (uint8_t)a[6][0], (uint8_t)a[7][0], a[8][0], d);
    put(out, outn, a[1], n[1]);
    put(out, outn, a[2], n[2]);
    return s;
}

/* mask: one letter per argument: m one number for each body, p three numbers for each body,
 * s one number, n one whole number of steps, b one whole number from 0 to 255, 3 three numbers.
 * The C library takes the length of a list in bodies. */
typedef struct {
    const char *name;
    const char *mask;
    wrapper fn;
} entry;

#define E(name, mask) {#name, mask, w_##name}
static const entry TABLE[] = {
    E(accelerations, "mps"), E(energy, "mpps"), E(virial_ratio, "mpps"), E(momentum, "mp"),
    E(angular_momentum, "mpp"), E(center_of_mass, "mpp"), E(to_center_of_mass_frame, "mpp"),
    E(min_free_fall_time, "mp"), E(min_crossing_time, "pp"), E(moment_of_inertia, "mp"),
    E(moment_of_inertia_rate, "mpp"), E(inertia_tensor, "mp"), E(min_pair_period, "mpp"),
    E(hill_radius, "ssss"), E(mutual_hill_radius, "sssss"), E(changeover_weight, "ss"),
    E(changeover_weight_derivative, "ss"), E(leapfrog_kdk, "mpppssn"),
    E(leapfrog_dkd, "mpppssn"), E(yoshida4, "mpppssn"), E(yoshida6, "mpppssn"),
    E(triple_jump6, "mpppssn"),
    E(triple_jump8, "mpppssn"), E(suzuki4, "mpppssn"), E(suzuki6, "mpppssn"),
    E(leapfrog_kdk_compensated, "mpppppssn"), E(wisdom_holman, "mpppppsn"), E(to_jacobi, "mpp"),
    E(from_jacobi, "mpp"), E(closest_pair, "p"), E(linear_closest_approach, "3333s"),
    E(linear_collision_time, "3333ss"), E(merge_pair, "s33s33"),
    E(pair_semi_major_axis, "s33"), E(pair_eccentricity, "s33"), E(kepler_drift, "s33s"),
    E(add, "33"), E(sub, "33"), E(scale, "s3"), E(dot, "33"), E(cross, "33"), E(norm, "3"),
    E(kick, "pps"), E(drift, "pps"),
    E(accelerations_tiled_nhp07, "mpsn"), E(accelerations_tree_bh86, "mpss"),
    E(henon_units_hm86, "sss"), E(to_henon_hm86, "mpp"), E(to_physical, "ssspp"),
    E(from_physical, "ssspp"), E(hybrid_c99, "mppmsnn"), E(hybrid_dll98, "mppmsnbbs"),
};

static SEXP make_result(int32_t status, const char *kind_name, int kind, const double *out,
                        size_t outn, const rm_nbody_error_detail *d)
{
    SEXP res = PROTECT(allocVector(VECSXP, 6));
    SEXP names = PROTECT(allocVector(STRSXP, 6));
    const char *nm[6] = {"status", "kind", "kind_name", "values", "field", "reason"};
    for (int i = 0; i < 6; i++) {
        SET_STRING_ELT(names, i, mkChar(nm[i]));
    }
    setAttrib(res, R_NamesSymbol, names);
    SET_VECTOR_ELT(res, 0, ScalarInteger(status));
    SET_VECTOR_ELT(res, 1, ScalarInteger(kind));
    SET_VECTOR_ELT(res, 2, mkString(kind_name));
    SEXP vals = PROTECT(allocVector(REALSXP, (R_xlen_t)outn));
    if (outn > 0) {
        memcpy(REAL(vals), out, outn * sizeof(double));
    }
    SET_VECTOR_ELT(res, 3, vals);
    SET_VECTOR_ELT(res, 4, mkString(d != NULL ? d->field : ""));
    SET_VECTOR_ELT(res, 5, mkString(d != NULL ? d->reason : ""));
    UNPROTECT(3);
    return res;
}

/* nb_run(name, args): args is a list of numeric vectors. Status -1 means a wrong argument shape. */
SEXP nb_run(SEXP name, SEXP args)
{
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1 || TYPEOF(args) != VECSXP) {
        return make_result(-1, "BadArguments", -1, NULL, 0, NULL);
    }
    const char *fname = CHAR(STRING_ELT(name, 0));
    for (size_t t = 0; t < sizeof TABLE / sizeof TABLE[0]; t++) {
        if (strcmp(TABLE[t].name, fname) != 0) {
            continue;
        }
        const char *mask = TABLE[t].mask;
        size_t argc = strlen(mask);
        if ((size_t)XLENGTH(args) != argc || argc > MAXARG) {
            return make_result(-1, "BadArguments", -1, NULL, 0, NULL);
        }
        double *a[MAXARG];
        size_t n[MAXARG];
        size_t total = 0;
        for (size_t k = 0; k < argc; k++) {
            SEXP x = VECTOR_ELT(args, (R_xlen_t)k);
            if (TYPEOF(x) != REALSXP) {
                return make_result(-1, "BadArguments", -1, NULL, 0, NULL);
            }
            n[k] = (size_t)XLENGTH(x);
            int one = mask[k] == 's' || mask[k] == 'n' || mask[k] == 'b';
            if ((one && n[k] != 1) || (mask[k] == '3' && n[k] != 3) ||
                (mask[k] == 'p' && n[k] % 3 != 0)) {
                return make_result(-1, "BadArguments", -1, NULL, 0, NULL);
            }
            total += n[k];
            a[k] = (double *)R_alloc(n[k] + 1, sizeof(double));
            if (n[k] > 0) {
                memcpy(a[k], REAL(x), n[k] * sizeof(double));
            }
            if (mask[k] == 'p') {
                n[k] /= 3;
            }
            /* A step count that is not a whole number in range would run for hours. */
            double top = mask[k] == 'b' ? 255.0 : 4294967295.0;
            if ((mask[k] == 'n' || mask[k] == 'b') &&
                !(a[k][0] >= 0.0 && a[k][0] <= top && a[k][0] == (double)(uint32_t)a[k][0])) {
                return make_result(-1, "BadArguments", -1, NULL, 0, NULL);
            }
        }
        double *out = (double *)R_alloc(total + 64, sizeof(double));
        size_t outn = 0;
        rm_nbody_error_detail d;
        memset(&d, 0, sizeof d);
        int32_t s = TABLE[t].fn(a, n, out, &outn, &d);
        if (s != 0) {
            return make_result(s, rm_nbody_error_kind_name(s), (int)rm_nbody_error_kind(s), out,
                               0, &d);
        }
        return make_result(0, "Ok", 0, out, outn, &d);
    }
    return make_result(-1, "UnknownFunction", -1, NULL, 0, NULL);
}

/* The _propagate form of the scalar functions that are in the uncertainty scope. */
typedef int32_t (*propagator)(const double *, const double *, const double *, double *, double *,
                              int32_t *, double *, rm_nbody_error_detail *);
typedef struct {
    const char *name;
    size_t inputs;
    propagator fn;
} prop_entry;

#define P(name, n) {#name, n, rm_nbody_##name##_propagate}
static const prop_entry PROPS[] = {
    P(hill_radius, 4), P(mutual_hill_radius, 5), P(changeover_weight, 2),
    P(changeover_weight_derivative, 2),
};

/* nb_propagate(name, value, std_dev, corr): corr is a numeric vector of n * n numbers (row-major)
 * or NULL. The answer is a list: status, kind_name, value, std_dev, note, grad, field, reason. */
SEXP nb_propagate(SEXP name, SEXP value, SEXP sd, SEXP corr)
{
    const char *nm[8] = {"status", "kind_name", "value", "std_dev", "note", "grad", "field",
                         "reason"};
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1 || TYPEOF(value) != REALSXP ||
        TYPEOF(sd) != REALSXP || XLENGTH(sd) != XLENGTH(value)) {
        Rf_error("nb_propagate: bad arguments");
    }
    const char *fname = CHAR(STRING_ELT(name, 0));
    for (size_t t = 0; t < sizeof PROPS / sizeof PROPS[0]; t++) {
        if (strcmp(PROPS[t].name, fname) != 0) {
            continue;
        }
        size_t n = PROPS[t].inputs;
        if ((size_t)XLENGTH(value) != n ||
            (corr != R_NilValue && (TYPEOF(corr) != REALSXP || (size_t)XLENGTH(corr) != n * n))) {
            Rf_error("nb_propagate: wrong number of inputs");
        }
        double out_value = 0.0, out_sd = 0.0, grad[MAXARG] = {0.0};
        int32_t note = 0;
        rm_nbody_error_detail d;
        memset(&d, 0, sizeof d);
        int32_t s = PROPS[t].fn(REAL(value), REAL(sd), corr == R_NilValue ? NULL : REAL(corr),
                                &out_value, &out_sd, &note, grad, &d);
        SEXP res = PROTECT(allocVector(VECSXP, 8));
        SEXP names = PROTECT(allocVector(STRSXP, 8));
        for (int i = 0; i < 8; i++) {
            SET_STRING_ELT(names, i, mkChar(nm[i]));
        }
        setAttrib(res, R_NamesSymbol, names);
        SET_VECTOR_ELT(res, 0, ScalarInteger(s));
        SET_VECTOR_ELT(res, 1, mkString(s != 0 ? rm_nbody_error_kind_name(s) : "Ok"));
        SET_VECTOR_ELT(res, 2, ScalarReal(out_value));
        SET_VECTOR_ELT(res, 3, ScalarReal(out_sd));
        SET_VECTOR_ELT(res, 4, ScalarInteger(note));
        SEXP g = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
        memcpy(REAL(g), grad, n * sizeof(double));
        SET_VECTOR_ELT(res, 5, g);
        SET_VECTOR_ELT(res, 6, mkString(d.field));
        SET_VECTOR_ELT(res, 7, mkString(d.reason));
        UNPROTECT(3);
        return res;
    }
    Rf_error("nb_propagate: unknown function");
    return R_NilValue;
}

SEXP nb_version(void)
{
    return mkString(rm_nbody_version());
}

static const R_CallMethodDef CALLS[] = {
    {"nb_run", (DL_FUNC)&nb_run, 2},
    {"nb_propagate", (DL_FUNC)&nb_propagate, 4},
    {"nb_version", (DL_FUNC)&nb_version, 0},
    {NULL, NULL, 0},
};

void R_init_ricemathnbody(DllInfo *info)
{
    R_registerRoutines(info, NULL, CALLS, NULL, NULL);
    R_useDynamicSymbols(info, FALSE);
}
