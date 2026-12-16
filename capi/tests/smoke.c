#include "ricemath_nbody.h"
#include "ricemath_nbody_hybrid.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks;
static int failed;
static void check(int ok, const char *name) {
    ++checks;
    if (!ok) { printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(expr) check((expr), #expr)
#define FN_(name, suffix) rm_nbody_##name##suffix
#define FN(name, suffix) FN_(name, suffix)
#define INTEGRATORS(T, S) \
static void integrate##S(void) { \
    typedef T scalar; typedef int32_t (*integrator)(const scalar *, size_t, scalar *, size_t, scalar *, size_t, \
        scalar *, size_t, scalar, scalar, uint32_t, rm_nbody_error_detail *); \
    const integrator methods[] = {FN(leapfrog_kdk,S), FN(leapfrog_dkd,S), \
        FN(yoshida4,S), FN(triple_jump6,S), FN(triple_jump8,S), FN(suzuki4,S), FN(suzuki6,S)}; \
    const T mu[] = {1, 0.1f, 0.01f}; \
    for (size_t k = 0; k < 7; ++k) { \
        T pos[] = {0,0,0, 1,0.1f,0, -3,0.5f,0.2f}; \
        T vel[] = {0,0,0, 0,1,0, 0.2f,-0.5f,0.1f}; T acc[9] = {0}; \
        CHECK(methods[k](mu,3,pos,3,vel,3,acc,3,0.01f,0.01f,2,NULL) == 0); \
        for (size_t j = 0; j < 9; ++j) \
            CHECK(isfinite(pos[j]) && isfinite(vel[j]) && isfinite(acc[j])); \
    } \
    T pos[3] = {0}; T vel[] = {2,0,0}; T acc[3] = {0}; \
    CHECK(FN(leapfrog_kdk,S)(mu,1,pos,1,vel,1,acc,1,0,0.5f,2,NULL) == 0); \
    CHECK(pos[0] == 2 && pos[1] == 0 && pos[2] == 0); \
}
#define SYSTEM(T, S, TOL, ZERO) \
static void system_checks##S(void) { \
    const T mu[] = {1,0.1f,0.01f}; \
    T pos[] = {0,0,0, 1,0.1f,0, -3,0.5f,0.2f}; \
    T vel[] = {0,0,0, 0,1,0, 0.2f,-0.5f,0.1f}; \
    T acc[9] = {0}; T jp[9] = {0}; T jv[9] = {0}; T rp[9] = {0}; T rv[9] = {0}; \
    T out = 7; T a[3] = {0}; T b[3] = {0}; \
    CHECK(FN(accelerations,S)(mu,3,pos,3,0.01f,acc,3,NULL) == 0); \
    for (size_t j = 0; j < 9; ++j) CHECK(isfinite(acc[j])); \
    CHECK(FN(energy,S)(mu,3,pos,3,vel,3,0.01f,&out,NULL) == 0 && isfinite(out)); \
    CHECK(FN(virial_ratio,S)(mu,3,pos,3,vel,3,0.01f,&out,NULL) == 0 && isfinite(out)); \
    CHECK(FN(angular_momentum,S)(mu,3,pos,3,vel,3,a,NULL) == 0); \
    for (size_t j = 0; j < 3; ++j) CHECK(isfinite(a[j])); \
    CHECK(FN(center_of_mass,S)(mu,3,pos,3,vel,3,a,b,NULL) == 0); \
    for (size_t j = 0; j < 3; ++j) CHECK(isfinite(a[j]) && isfinite(b[j])); \
    CHECK(FN(min_free_fall_time,S)(mu,3,pos,3,&out,NULL) == 0 && isfinite(out)); \
    CHECK(FN(min_crossing_time,S)(pos,3,vel,3,&out,NULL) == 0 && isfinite(out)); \
    CHECK(FN(hill_radius,S)(1,0.1f,0.001f,1,&out,NULL) == 0 && isfinite(out)); \
    CHECK(FN(to_jacobi,S)(mu,3,pos,3,vel,3,jp,3,jv,3,NULL) == 0); \
    CHECK(FN(from_jacobi,S)(mu,3,jp,3,jv,3,rp,3,rv,3,NULL) == 0); \
    for (size_t j = 0; j < 9; ++j) { \
        CHECK(fabs((double)rp[j]-(double)pos[j]) <= (TOL)*fmax(1,fabs((double)pos[j]))); \
        CHECK(fabs((double)rv[j]-(double)vel[j]) <= (TOL)*fmax(1,fabs((double)vel[j]))); \
    } \
    CHECK(FN(to_center_of_mass_frame,S)(mu,3,pos,3,vel,3,NULL) == 0); \
    CHECK(FN(momentum,S)(mu,3,vel,3,a,NULL) == 0); \
    for (size_t j = 0; j < 3; ++j) CHECK(fabs((double)a[j]) <= (ZERO)); \
}
#define EXAMPLES(T, S) \
static void examples##S(void) { \
    const T mu[] = {2,1}; const T v[] = {1,-2,0.5f, 0,0,0}; const T p[] = {0,0,0, 3,4,0}; \
    const T zero[6] = {0}; const T r[] = {2,1,0}; const T dv[] = {-1,0,0}; \
    T out = 7; T a[6] = {0}; T pair[2] = {0}; size_t i = 99; size_t j = 99; \
    CHECK(FN(momentum,S)(mu,1,v,1,a,NULL) == 0); \
    CHECK(a[0] == 2 && a[1] == -4 && a[2] == 1); \
    CHECK(FN(closest_pair,S)(p,2,&i,&j,&out,NULL) == 0); \
    CHECK(i == 0 && j == 1 && out == 5); \
    CHECK(FN(linear_closest_approach,S)(zero,zero,r,dv,4,pair,NULL) == 0); \
    CHECK(pair[0] == 2 && pair[1] == 1); \
    CHECK(FN(accelerations,S)(mu,2,p,2,0,a,1,NULL) == 1537); \
    CHECK(rm_nbody_error_kind(1537) == 1); \
    out = 7; CHECK(FN(hill_radius,S)(1,1,0.001f,1,&out,NULL) == 513 && out == 7); \
    CHECK(FN(energy,S)(mu,2,zero,2,v,2,0,&out,NULL) == 2 && out == 7); \
    CHECK(FN(energy,S)(mu,2,p,2,v,2,0,NULL,NULL) == 2051); \
    CHECK(FN(accelerations,S)(mu,2,a,2,0,a,2,NULL) == 1537); \
}
INTEGRATORS(double, )
INTEGRATORS(float, _f32)
SYSTEM(double, , 1e-12, 1e-14)
SYSTEM(float, _f32, 1e-5, 1e-6)
EXAMPLES(double, )
EXAMPLES(float, _f32)
static void error_detail_checks(void) {
    rm_nbody_error_detail detail;
    unsigned char bytes[sizeof detail];
    double out = 7;
    CHECK(sizeof detail == 208);
    CHECK(offsetof(rm_nbody_error_detail, code) == 0);
    CHECK(offsetof(rm_nbody_error_detail, set) == 4);
    CHECK(offsetof(rm_nbody_error_detail, expected) == 8);
    CHECK(offsetof(rm_nbody_error_detail, found) == 16);
    CHECK(offsetof(rm_nbody_error_detail, index) == 24);
    CHECK(offsetof(rm_nbody_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_nbody_error_detail, found_value) == 40);
    CHECK(offsetof(rm_nbody_error_detail, field) == 48);
    CHECK(offsetof(rm_nbody_error_detail, reason) == 80);
    CHECK(rm_nbody_hill_radius(1,1,0.001,1,&out,&detail) == 513);
    CHECK(detail.code == 513 && strcmp(detail.field, "e") == 0);
    CHECK(detail.reason[0] != '\0' && detail.set == 0);
    CHECK(rm_nbody_hill_radius(1,0,0.001,1,&out,&detail) == 0);
    memcpy(bytes, &detail, sizeof detail);
    for (size_t k = 0; k < sizeof detail; ++k) { CHECK(bytes[k] == 0); }
}
#define ADDED(T, S) \
static void added##S(void) { \
    T a[3] = {1,0,0}; T b[3] = {0,1,0}; T out[7] = {0}; size_t present = 0; \
    CHECK(FN(add,S)(a,b,out,NULL) == 0 && out[0] == 1 && out[1] == 1); \
    CHECK(FN(sub,S)(a,b,out,NULL) == 0 && out[0] == 1 && out[1] == -1); \
    CHECK(FN(cross,S)(a,b,out,NULL) == 0 && out[2] == 1); \
    CHECK(FN(dot,S)(a,b,out,NULL) == 0 && out[0] == 0); \
    CHECK(FN(norm,S)(a,out,NULL) == 0 && out[0] == 1); \
    CHECK(FN(scale,S)(2,a,out,NULL) == 0 && out[0] == 2); \
    CHECK(FN(kick,S)(a,1,b,1,0.5f,NULL) == 0 && a[1] == (T)0.5f); \
    CHECK(FN(drift,S)(a,1,b,1,0.5f,NULL) == 0 && a[1] == 1); \
    CHECK(FN(changeover_weight,S)(1,2,out,NULL) == 0); \
    CHECK(FN(changeover_weight_derivative,S)(1,2,out,NULL) == 0); \
    CHECK(FN(mutual_hill_radius,S)(1,2,1,1,1,out,NULL) == 0); \
    CHECK(FN(linear_collision_time,S)(a,b,b,a,1,2,&present,out,NULL) == 0 && present == 1 && out[0] == 0); \
    CHECK(FN(merge_pair,S)(1,a,b,1,b,a,out,NULL) == 0 && out[0] == 2 && out[1] == (T)0.5f && out[2] == 1); \
    CHECK(FN(suzuki4,S)(a,1,b,1,out,1,out+3,1,0,0,0,NULL) == 0); \
    CHECK(FN(suzuki6,S)(a,1,b,1,out,1,out+3,1,0,0,0,NULL) == 0); \
    CHECK(FN(kick,S)(a,1,b,0,1,NULL) == 0 && a[1] == 1); \
    rm_nbody_error_detail detail; \
    CHECK(FN(kick,S)(a,1,a,1,1,&detail) == 769); \
    CHECK(detail.code == 769 && strcmp(detail.field,"acc") == 0 && detail.reason[0] != '\0'); \
    CHECK(FN(norm,S)(NULL,out,&detail) == 259 && detail.code == 259); \
    out[0] = 7; \
    CHECK(FN(changeover_weight,S)(1,0,out,&detail) == 513 && out[0] == 7); \
    CHECK(strcmp(detail.field,"r_crit") == 0 && detail.reason[0] != '\0'); \
}
ADDED(double, )
ADDED(float, _f32)
#define PART2(T, S) \
static void part2##S(void) { \
    T out[6] = {0}; \
    const T mu[1] = {1}; T pos[3] = {1,0,0}; T vel[3] = {0,1,0}; \
    T tensor[9] = {0}; T acc[3] = {0}; T x[3] = {0}; T y[3] = {0}; \
    CHECK(FN(moment_of_inertia,S)(mu,1,pos,1,out,NULL) == 0 && out[0] == 0); \
    CHECK(FN(moment_of_inertia_rate,S)(mu,1,pos,1,vel,1,out,NULL) == 0 && out[0] == 0); \
    CHECK(FN(inertia_tensor,S)(mu,1,pos,1,tensor,NULL) == 0 && tensor[0] == 0 && tensor[4] == 0 && tensor[8] == 0); \
    CHECK(FN(pair_semi_major_axis,S)(1,pos,vel,out,NULL) == 0 && out[0] == 1); \
    CHECK(FN(pair_eccentricity,S)(1,pos,vel,out,NULL) == 0 && out[0] == 0); \
    CHECK(FN(min_pair_period,S)(mu,1,pos,1,vel,1,out,NULL) == 2); \
    CHECK(FN(kepler_drift,S)(1,pos,vel,0,out,NULL) == 0 && out[0] == 1 && out[4] == 1); \
    CHECK(FN(wisdom_holman,S)(mu,1,pos,1,vel,1,acc,1,x,1,y,1,0,0,NULL) == 0); \
    CHECK(FN(leapfrog_kdk_compensated,S)(mu,1,pos,1,vel,1,acc,1,x,1,y,1,0,0,0,NULL) == 0); \
}
PART2(double, )
PART2(float, _f32)
#define HYBRID(T, S) \
static void hybrid##S(void) { \
    const T mu[2] = {1, 0}; const T rc[2] = {1, 1}; \
    T pos[6] = {0,0,0,1,0,0}; T vel[6] = {0,0,0,0,1,0}; T q[6] = {0}; T v[6] = {0}; \
    uint8_t close[2] = {0}; \
    CHECK(FN(hybrid_c99,S)(mu,2,pos,2,vel,2,rc,2,q,2,v,2,close,2,0,0,8,NULL) == 0 && pos[3] == 1); \
    CHECK(FN(hybrid_dll98,S)(mu,2,pos,2,vel,2,rc,2,q,2,v,2,close,2,0,0,3,3,(T)0.5,NULL) == 0 && vel[4] == 1); \
}
HYBRID(double, )
HYBRID(float, _f32)
int main(void) {
    hybrid(); hybrid_f32();
    added(); added_f32(); part2(); part2_f32();
    error_detail_checks();
    integrate(); integrate_f32(); system_checks(); system_checks_f32(); examples(); examples_f32();
    const char *const names[] = {"ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"};
    for (int32_t k = 0; k < 6; ++k) { CHECK(strcmp(rm_nbody_error_kind_name(k), names[k]) == 0); }
    CHECK(strcmp(rm_nbody_error_kind_name(99), "unknown") == 0);
    CHECK(rm_nbody_version()[0] != '\0');
    printf("%u checks\n", checks);
    return failed;
}
