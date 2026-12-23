/* Optional header: numbers with an uncertainty. A program without uncertainty does not need it.
 * It includes the plain header, which it does not change.
 *
 * note: 0 nothing to report; otherwise kind + 256 * (input position + 1).
 *   kind 1 near_limit: the result is valid; an input is within 2 standard deviations of a limit.
 *   kind 2 unavailable: value and std_dev are NaN; the other outputs are normal.
 * A call with a note returns status 0. READ note after every call; rm_nbody_note_text(note)
 * gives a static text.
 * Errors: 6 bad std_dev (negative, infinite or NaN), 7 bad correlation matrix, 8 unavailable
 * (the only output has no valid std_dev). An error writes nothing to the outputs.
 * The _propagate form takes all inputs in arrays: value, std_dev, corr (n x n, row-major, NULL
 * for independent inputs), and gives out_value, out_std_dev, out_note and out_grad
 * (outputs x inputs, row-major, may be NULL).
 */
#ifndef RICEMATH_NBODY_UNCERTAIN_H
#define RICEMATH_NBODY_UNCERTAIN_H
#include "ricemath_nbody.h"
#ifdef __cplusplus
extern "C" {
#endif
#define RM_NBODY_BAD_STD_DEV 6
#define RM_NBODY_BAD_CORRELATION 7
#define RM_NBODY_UNAVAILABLE 8
#define RM_NBODY_NOTE_NEAR_LIMIT 1
#define RM_NBODY_NOTE_UNAVAILABLE 2

/* The layout of these types is frozen: do not change the order or the size of a field. */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif

typedef struct { rm_measured_out length, mass, time; } rm_nbody_unit_system_out;
typedef struct { rm_measured_out_f32 length, mass, time; } rm_nbody_unit_system_out_f32;

const char *rm_nbody_note_text(int32_t note);

/* hill_radius. */
int32_t rm_nbody_hill_radius_u(rm_measured a, rm_measured e, rm_measured mu_body, rm_measured mu_central, rm_measured_out *out, rm_nbody_error_detail *detail);
int32_t rm_nbody_hill_radius_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_nbody_error_detail *detail);
int32_t rm_nbody_hill_radius_f32_u(rm_measured_f32 a, rm_measured_f32 e, rm_measured_f32 mu_body, rm_measured_f32 mu_central, rm_measured_out_f32 *out, rm_nbody_error_detail *detail);
int32_t rm_nbody_hill_radius_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_nbody_error_detail *detail);
/* changeover_weight. */
int32_t rm_nbody_changeover_weight_u(rm_measured r, rm_measured r_crit, rm_measured_out *out, rm_nbody_error_detail *detail);
int32_t rm_nbody_changeover_weight_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_nbody_error_detail *detail);
int32_t rm_nbody_changeover_weight_f32_u(rm_measured_f32 r, rm_measured_f32 r_crit, rm_measured_out_f32 *out, rm_nbody_error_detail *detail);
int32_t rm_nbody_changeover_weight_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_nbody_error_detail *detail);
/* changeover_weight_derivative. */
int32_t rm_nbody_changeover_weight_derivative_u(rm_measured r, rm_measured r_crit, rm_measured_out *out, rm_nbody_error_detail *detail);
int32_t rm_nbody_changeover_weight_derivative_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_nbody_error_detail *detail);
int32_t rm_nbody_changeover_weight_derivative_f32_u(rm_measured_f32 r, rm_measured_f32 r_crit, rm_measured_out_f32 *out, rm_nbody_error_detail *detail);
int32_t rm_nbody_changeover_weight_derivative_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_nbody_error_detail *detail);
/* mutual_hill_radius. */
int32_t rm_nbody_mutual_hill_radius_u(rm_measured a1, rm_measured a2, rm_measured mu1, rm_measured mu2, rm_measured mu_central, rm_measured_out *out, rm_nbody_error_detail *detail);
int32_t rm_nbody_mutual_hill_radius_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_nbody_error_detail *detail);
int32_t rm_nbody_mutual_hill_radius_f32_u(rm_measured_f32 a1, rm_measured_f32 a2, rm_measured_f32 mu1, rm_measured_f32 mu2, rm_measured_f32 mu_central, rm_measured_out_f32 *out, rm_nbody_error_detail *detail);
int32_t rm_nbody_mutual_hill_radius_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_nbody_error_detail *detail);
/* henon_units_hm86. */
int32_t rm_nbody_henon_units_hm86_u(rm_measured total_mass, rm_measured virial_radius, rm_measured g, rm_nbody_unit_system_out *out, rm_nbody_error_detail *detail);
int32_t rm_nbody_henon_units_hm86_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_nbody_error_detail *detail);
int32_t rm_nbody_henon_units_hm86_f32_u(rm_measured_f32 total_mass, rm_measured_f32 virial_radius, rm_measured_f32 g, rm_nbody_unit_system_out_f32 *out, rm_nbody_error_detail *detail);
int32_t rm_nbody_henon_units_hm86_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_nbody_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
