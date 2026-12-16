/* Hybrid encounter-switching integrators. Written by hand; capi/src/hybrid.rs has the code.
 * Codes, detail record, array lengths (bodies) and pointer rules: see ricemath_nbody.h.
 * pos, vel, q and v have three values per body; mu, r_crit and close have one.
 * pos and vel change in place. q, v and close are work arrays; their content is not defined
 * after the call. No changed array may overlap another array.
 * Units: one consistent set per call, mu = G m. Body 0 is the central body.
 * Error inputs: mu, pos, vel, r_crit, q, v, close, dt, substeps, levels, ratio. */
#ifndef RICEMATH_NBODY_HYBRID_H
#define RICEMATH_NBODY_HYBRID_H
#include "ricemath_nbody.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Changeover method; substeps is in 1 ..= 65535. */
int32_t rm_nbody_hybrid_c99(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, const double *r_crit, size_t r_crit_len, double *q, size_t q_len, double *v, size_t v_len, uint8_t *close, size_t close_len, double dt, uint32_t steps, uint32_t substeps, rm_nbody_error_detail *detail);
int32_t rm_nbody_hybrid_c99_f32(const float *mu, size_t mu_len, float *pos, size_t pos_len, float *vel, size_t vel_len, const float *r_crit, size_t r_crit_len, float *q, size_t q_len, float *v, size_t v_len, uint8_t *close, size_t close_len, float dt, uint32_t steps, uint32_t substeps, rm_nbody_error_detail *detail);
/* Nested time-step method; levels is at most 8, substeps at least 1, ratio in (0, 1). */
int32_t rm_nbody_hybrid_dll98(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, const double *r_crit, size_t r_crit_len, double *q, size_t q_len, double *v, size_t v_len, uint8_t *close, size_t close_len, double dt, uint32_t steps, uint8_t levels, uint8_t substeps, double ratio, rm_nbody_error_detail *detail);
int32_t rm_nbody_hybrid_dll98_f32(const float *mu, size_t mu_len, float *pos, size_t pos_len, float *vel, size_t vel_len, const float *r_crit, size_t r_crit_len, float *q, size_t q_len, float *v, size_t v_len, uint8_t *close, size_t close_len, float dt, uint32_t steps, uint8_t levels, uint8_t substeps, float ratio, rm_nbody_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
