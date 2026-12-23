/* C99 test of ricemath_nbody_uncertain.h: replay of tests/data/uncertain_reference.tsv in both
 * forms, layout, NULL pointers, near_limit, jump, errors and 4 threads. */
#include <math.h>
#include <pthread.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_nbody_uncertain.h"

static int fails;
static void check(int ok, int line, const char *text) {
    if (!ok) {
        printf("FAIL line %d: %s\n", line, text);
        fails++;
    }
}
#define CHECK(c) check((c) != 0, __LINE__, #c)

static int close_to(double got, double want) {
    return fabs(got - want) <= 1e-9 * fabs(want) + 1e-300;
}

static int same_bits(double a, double b) {
    uint64_t x = 0;
    uint64_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static int same_out(const rm_measured_out *a, const rm_measured_out *b) {
    return same_bits(a->value, b->value) && same_bits(a->std_dev, b->std_dev) && a->note == b->note;
}

static int parse_list(const char *s, double *v) {
    int n = 0;
    char *end = NULL;
    for (;;) {
        v[n++] = strtod(s, &end);
        if (*end != ',') {
            break;
        }
        s = end + 1;
    }
    return n;
}

typedef struct {
    double v[5];
    double u[5];
    double value;
    double grad[5];
    double sd;
    int n;
    char name[48];
} row;

static int plain_call(const row *r, double *plain) {
    rm_nbody_error_detail d;
    const double *v = r->v;
    if (!strcmp(r->name, "changeover_weight")) {
        return rm_nbody_changeover_weight(v[0], v[1], plain, &d);
    }
    if (!strcmp(r->name, "changeover_weight_derivative")) {
        return rm_nbody_changeover_weight_derivative(v[0], v[1], plain, &d);
    }
    if (!strcmp(r->name, "mutual_hill_radius")) {
        return rm_nbody_mutual_hill_radius(v[0], v[1], v[2], v[3], v[4], plain, &d);
    }
    if (!strcmp(r->name, "hill_radius")) {
        return rm_nbody_hill_radius(v[0], v[1], v[2], v[3], plain, &d);
    }
    return -1;
}

static void check_grad(const row *r, const double *grad) {
    int k;
    if (!grad) {
        return;
    }
    for (k = 0; k < r->n; k++) {
        CHECK(close_to(grad[k], r->grad[k]));
    }
}

static void check_out(const row *r, double value, double sd, int32_t note, const double *grad) {
    double plain = 0.0;
    CHECK(plain_call(r, &plain) == 0);
    CHECK(same_bits(plain, value));
    CHECK(close_to(value, r->value));
    CHECK(close_to(sd, r->sd));
    CHECK(note == 0);
    check_grad(r, grad);
}

static int henon_index(const char *name) {
    if (strstr(name, "length")) {
        return 0;
    }
    if (strstr(name, "mass")) {
        return 1;
    }
    return 2;
}

static rm_measured_out henon_pick(const rm_nbody_unit_system_out *s, int idx) {
    if (idx == 0) {
        return s->length;
    }
    if (idx == 1) {
        return s->mass;
    }
    return s->time;
}

static void replay_henon(const row *r) {
    rm_nbody_error_detail d;
    rm_measured m[3] = {{0, 0}, {0, 0}, {0, 0}};
    rm_nbody_unit_system_out s;
    rm_measured_out o;
    double ov[3] = {0};
    double os[3] = {0};
    double gr[9] = {0};
    int32_t on[3] = {0};
    int k;
    int idx = henon_index(r->name);
    for (k = 0; k < 3; k++) {
        m[k].value = r->v[k];
        m[k].std_dev = r->u[k];
    }
    CHECK(rm_nbody_henon_units_hm86_u(m[0], m[1], m[2], &s, &d) == 0);
    o = henon_pick(&s, idx);
    CHECK(close_to(o.value, r->value));
    CHECK(close_to(o.std_dev, r->sd));
    CHECK(o.note == 0);
    CHECK(rm_nbody_henon_units_hm86_propagate(r->v, r->u, NULL, ov, os, on, gr, &d) == 0);
    CHECK(close_to(ov[idx], r->value));
    CHECK(close_to(os[idx], r->sd));
    for (k = 0; k < 3; k++) {
        CHECK(close_to(gr[idx * 3 + k], r->grad[k]) || (r->grad[k] == 0.0 && gr[idx * 3 + k] == 0.0));
    }
}

static int call_u(const row *r, const rm_measured *m, rm_measured_out *o, rm_nbody_error_detail *d) {
    if (!strcmp(r->name, "changeover_weight")) {
        return rm_nbody_changeover_weight_u(m[0], m[1], o, d);
    }
    if (!strcmp(r->name, "changeover_weight_derivative")) {
        return rm_nbody_changeover_weight_derivative_u(m[0], m[1], o, d);
    }
    if (!strcmp(r->name, "mutual_hill_radius")) {
        return rm_nbody_mutual_hill_radius_u(m[0], m[1], m[2], m[3], m[4], o, d);
    }
    return rm_nbody_hill_radius_u(m[0], m[1], m[2], m[3], o, d);
}

static int call_p(const row *r, double *val, double *sd, int32_t *note, double *g, rm_nbody_error_detail *d) {
    if (!strcmp(r->name, "changeover_weight")) {
        return rm_nbody_changeover_weight_propagate(r->v, r->u, NULL, val, sd, note, g, d);
    }
    if (!strcmp(r->name, "changeover_weight_derivative")) {
        return rm_nbody_changeover_weight_derivative_propagate(r->v, r->u, NULL, val, sd, note, g, d);
    }
    if (!strcmp(r->name, "mutual_hill_radius")) {
        return rm_nbody_mutual_hill_radius_propagate(r->v, r->u, NULL, val, sd, note, g, d);
    }
    return rm_nbody_hill_radius_propagate(r->v, r->u, NULL, val, sd, note, g, d);
}

static void replay_row(const row *r) {
    rm_nbody_error_detail d;
    rm_measured m[5] = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}};
    rm_measured_out o;
    double val = 0.0;
    double sd = 0.0;
    double g[15] = {0};
    int32_t note = 0;
    int32_t k;
    if (!strncmp(r->name, "henon", 5)) {
        replay_henon(r);
        return;
    }
    for (k = 0; k < r->n; k++) {
        m[k].value = r->v[k];
        m[k].std_dev = r->u[k];
    }
    CHECK(call_u(r, m, &o, &d) == 0);
    check_out(r, o.value, o.std_dev, o.note, NULL);
    CHECK(call_p(r, &val, &sd, &note, g, &d) == 0);
    check_out(r, val, sd, note, g);
}

static int split_fields(char *line, char **fld) {
    char *p = line;
    int i = 0;
    for (;;) {
        fld[i++] = p;
        p = strchr(p, '\t');
        if (!p || i == 7) {
            break;
        }
        *p++ = 0;
    }
    return i;
}

static void replay(const char *path) {
    char line[2048];
    int rows = 0;
    FILE *f = fopen(path, "r");
    if (!f) {
        printf("cannot open %s\n", path);
        fails++;
        return;
    }
    while (fgets(line, sizeof line, f)) {
        char *fld[7];
        row r = {{0}, {0}, 0, {0}, 0, 0, {0}};
        if (line[0] == '#' || !strncmp(line, "function", 8)) {
            continue;
        }
        if (split_fields(line, fld) < 7) {
            continue;
        }
        strncpy(r.name, fld[0], sizeof r.name - 1);
        r.name[sizeof r.name - 1] = 0;
        r.n = parse_list(fld[2], r.v);
        parse_list(fld[3], r.u);
        r.value = strtod(fld[4], NULL);
        parse_list(fld[5], r.grad);
        r.sd = strtod(fld[6], NULL);
        replay_row(&r);
        rows++;
    }
    fclose(f);
    CHECK(rows == 14);
}

static void layout(void) {
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);
}

static void null_pointers(void) {
    rm_nbody_error_detail d;
    rm_measured a = {1.0, 0.01};
    rm_measured e = {0.2, 0.02};
    rm_measured mb = {0.0003, 1e-5};
    rm_measured mc = {1.3, 0.03};
    double val = 7.0;
    double sd = 7.0;
    const double v[4] = {1.0, 0.2, 0.0003, 1.3};
    const double u[4] = {0.01, 0.02, 1e-5, 0.03};
    int32_t note = 77;
    CHECK(rm_nbody_hill_radius_u(a, e, mb, mc, NULL, &d) == RM_NBODY_NULL_POINTER + 256 * 5);
    CHECK(rm_nbody_hill_radius_propagate(NULL, u, NULL, &val, &sd, &note, NULL, NULL) == RM_NBODY_NULL_POINTER + 256);
    CHECK(rm_nbody_hill_radius_propagate(v, u, NULL, &val, &sd, NULL, NULL, NULL) == RM_NBODY_NULL_POINTER + 256 * 6);
    /* out_grad and corr may be NULL */
    CHECK(rm_nbody_hill_radius_propagate(v, u, NULL, &val, &sd, &note, NULL, NULL) == 0 && note == 0);
}

static void bad_inputs(void) {
    rm_nbody_error_detail d;
    rm_measured a = {1.0, 0.01};
    rm_measured e = {0.2, 0.02};
    rm_measured mb = {0.0003, 1e-5};
    rm_measured mc = {1.3, 0.03};
    rm_measured_out o;
    rm_measured_out keep;
    double val = 7.0;
    double sd = 7.0;
    double grad[4] = {0};
    double c[16] = {0};
    const double v[4] = {1.0, 0.2, 0.0003, 1.3};
    const double u[4] = {0.01, 0.02, 1e-5, 0.03};
    int32_t note = 77;
    /* bad std_dev names std_dev; output unchanged */
    memset(&o, 0x5a, sizeof o);
    keep = o;
    a.std_dev = -1.0;
    CHECK(rm_nbody_hill_radius_u(a, e, mb, mc, &o, &d) == RM_NBODY_BAD_STD_DEV + 256);
    CHECK(!strcmp(d.field, "std_dev") && same_out(&o, &keep));
    a.std_dev = NAN;
    CHECK(rm_nbody_hill_radius_u(a, e, mb, mc, &o, &d) == RM_NBODY_BAD_STD_DEV + 256);
    a.std_dev = 0.01;
    /* nominal value outside the range is a plain error */
    a.value = -1.0;
    CHECK(rm_nbody_hill_radius_u(a, e, mb, mc, &o, &d) == RM_NBODY_INVALID_INPUT + 256);
    /* a bad correlation matrix */
    c[0] = 2.0;
    CHECK(rm_nbody_hill_radius_propagate(v, u, c, &val, &sd, &note, grad, &d) == RM_NBODY_BAD_CORRELATION + 256 * 3);
}

static void warnings_and_jump(void) {
    rm_nbody_error_detail d;
    rm_measured a = {1.0, 0.01};
    rm_measured e = {0.99, 0.01};
    rm_measured mb = {0.0003, 1e-5};
    rm_measured mc = {1.3, 0.03};
    rm_measured_out o;
    rm_measured_out keep;
    rm_measured_out_f32 of;
    rm_measured_f32 fa = {1.0f, 0.01f};
    rm_measured_f32 fe = {0.2f, 0.02f};
    rm_measured_f32 fm = {0.0003f, 1e-5f};
    rm_measured_f32 fc = {1.3f, 0.03f};
    /* near_limit: e + 2 sd leaves [0, 1); status 0 and the note names the input */
    CHECK(rm_nbody_hill_radius_u(a, e, mb, mc, &o, &d) == 0);
    CHECK(o.note == RM_NBODY_NOTE_NEAR_LIMIT + 256 * 2);
    CHECK(strstr(rm_nbody_note_text(o.note), "near_limit") != NULL);
    CHECK(strstr(rm_nbody_note_text(0), "nothing") != NULL);
    /* jump of the only output: error; output unchanged */
    e.value = 0.2;
    e.std_dev = 0.02;
    mb.value = 0.0;
    memset(&o, 0x5a, sizeof o);
    keep = o;
    CHECK(rm_nbody_hill_radius_u(a, e, mb, mc, &o, &d) == RM_NBODY_UNAVAILABLE);
    CHECK(same_out(&o, &keep) && d.reason[0] != 0);
    /* f32 form */
    CHECK(rm_nbody_hill_radius_f32_u(fa, fe, fm, fc, &of, &d) == 0 && of.note == 0 && of.std_dev > 0.0f);
}

static void edge_cases(void) {
    null_pointers();
    bad_inputs();
    warnings_and_jump();
}

static void *worker(void *arg) {
    int i;
    int *bad = arg;
    for (i = 0; i < 2000; i++) {
        rm_measured_out o;
        rm_nbody_error_detail d;
        rm_measured r = {0.5, 0.01};
        rm_measured rc = {1.0, 0.02};
        if (rm_nbody_changeover_weight_u(r, rc, &o, &d) != 0 || !close_to(o.value, 0.3966874968246710)) {
            *bad = 1;
        }
    }
    return NULL;
}

static void threads(void) {
    pthread_t t[4];
    int bad[4] = {0, 0, 0, 0};
    int i;
    for (i = 0; i < 4; i++) {
        pthread_create(&t[i], NULL, worker, &bad[i]);
    }
    for (i = 0; i < 4; i++) {
        pthread_join(t[i], NULL);
        CHECK(!bad[i]);
    }
}

int main(int argc, char **argv) {
    replay(argc > 1 ? argv[1] : "tests/data/uncertain_reference.tsv");
    layout();
    edge_cases();
    threads();
    if (fails) {
        printf("%d failures\n", fails);
        return 1;
    }
    printf("uncertain C test: ok\n");
    return 0;
}
