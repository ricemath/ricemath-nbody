/* Tree and tiled forces, and Henon units (capi/src/x13.rs).
 * Codes and the detail record are in ricemath_nbody.h.
 * pos, vel and acc have 3 values per body; mu has 1. Lengths of those arrays count bodies.
 * out of a unit function holds 3 values: length, mass, time. It is written only on code 0.
 * nodes has nodes_len cells of rm_nbody_tree_node_size() bytes (the f32 call uses the _f32 size),
 * aligned to the matching rm_nbody_tree_node_align(). The cells and order may be uninitialized.
 * A changed array (acc, nodes, order, and mu, pos, vel when the call scales them) must not
 * overlap another array of the call. */
#ifndef RICEMATH_NBODY_X13_H
#define RICEMATH_NBODY_X13_H
#include "ricemath_nbody.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Bytes and alignment of one tree cell. No detail argument. */
size_t rm_nbody_tree_node_size(void);
size_t rm_nbody_tree_node_size_f32(void);
size_t rm_nbody_tree_node_align(void);
size_t rm_nbody_tree_node_align_f32(void);
/* Tiled all-pairs. tile is at least 1. */
int32_t rm_nbody_accelerations_tiled_nhp07(const double *mu, size_t mu_len, const double *pos, size_t pos_len, double softening, size_t tile, double *acc, size_t acc_len, rm_nbody_error_detail *detail);
int32_t rm_nbody_accelerations_tiled_nhp07_f32(const float *mu, size_t mu_len, const float *pos, size_t pos_len, float softening, size_t tile, float *acc, size_t acc_len, rm_nbody_error_detail *detail);
/* Barnes-Hut tree. order_len counts bodies. */
int32_t rm_nbody_accelerations_tree_bh86(const double *mu, size_t mu_len, const double *pos, size_t pos_len, double softening, double theta, void *nodes, size_t nodes_len, size_t *order, size_t order_len, double *acc, size_t acc_len, rm_nbody_error_detail *detail);
int32_t rm_nbody_accelerations_tree_bh86_f32(const float *mu, size_t mu_len, const float *pos, size_t pos_len, float softening, float theta, void *nodes, size_t nodes_len, size_t *order, size_t order_len, float *acc, size_t acc_len, rm_nbody_error_detail *detail);
/* Henon unit sizes from total mass, virial radius and G. */
int32_t rm_nbody_henon_units_hm86(double total_mass, double virial_radius, double g, double *out, rm_nbody_error_detail *detail);
int32_t rm_nbody_henon_units_hm86_f32(float total_mass, float virial_radius, float g, float *out, rm_nbody_error_detail *detail);
/* Shift to the center-of-mass frame and scale to Henon units. mu, pos and vel change in place. */
int32_t rm_nbody_to_henon_hm86(double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *out, rm_nbody_error_detail *detail);
int32_t rm_nbody_to_henon_hm86_f32(float *mu, size_t mu_len, float *pos, size_t pos_len, float *vel, size_t vel_len, float *out, rm_nbody_error_detail *detail);
/* System units to caller units, and the inverse. length, mass and time are the unit sizes. */
int32_t rm_nbody_to_physical(double length, double mass, double time, double *pos, size_t pos_len, double *vel, size_t vel_len, rm_nbody_error_detail *detail);
int32_t rm_nbody_to_physical_f32(float length, float mass, float time, float *pos, size_t pos_len, float *vel, size_t vel_len, rm_nbody_error_detail *detail);
int32_t rm_nbody_from_physical(double length, double mass, double time, double *pos, size_t pos_len, double *vel, size_t vel_len, rm_nbody_error_detail *detail);
int32_t rm_nbody_from_physical_f32(float length, float mass, float time, float *pos, size_t pos_len, float *vel, size_t vel_len, rm_nbody_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
