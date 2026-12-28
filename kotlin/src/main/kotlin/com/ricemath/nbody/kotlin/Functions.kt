// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
@file:JvmName("Functions")

package com.ricemath.nbody.kotlin

import com.ricemath.nbody.NBody as JavaNBody

/** Gives the version of the C library. */
fun version(): String =
    JavaNBody.version()

/** Calls the C function rm_nbody_accelerations (double precision). */
fun accelerations(mu: DoubleArray, pos: DoubleArray, softening: Double = 0.0): DoubleArray =
    JavaNBody.accelerations(mu, pos, softening)

/** Calls the C function rm_nbody_accelerations_f32 (single precision). */
fun accelerations(mu: FloatArray, pos: FloatArray, softening: Float = 0.0f): FloatArray =
    JavaNBody.accelerations(mu, pos, softening)

/** Calls the C function rm_nbody_energy (double precision). */
fun energy(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0): Double =
    JavaNBody.energy(mu, pos, vel, softening)

/** Calls the C function rm_nbody_energy_f32 (single precision). */
fun energy(mu: FloatArray, pos: FloatArray, vel: FloatArray, softening: Float = 0.0f): Float =
    JavaNBody.energy(mu, pos, vel, softening)

/** Calls the C function rm_nbody_momentum (double precision). */
fun momentum(mu: DoubleArray, vel: DoubleArray): DoubleArray =
    JavaNBody.momentum(mu, vel)

/** Calls the C function rm_nbody_momentum_f32 (single precision). */
fun momentum(mu: FloatArray, vel: FloatArray): FloatArray =
    JavaNBody.momentum(mu, vel)

/** Calls the C function rm_nbody_angular_momentum (double precision). */
fun angularMomentum(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): DoubleArray =
    JavaNBody.angularMomentum(mu, pos, vel)

/** Calls the C function rm_nbody_angular_momentum_f32 (single precision). */
fun angularMomentum(mu: FloatArray, pos: FloatArray, vel: FloatArray): FloatArray =
    JavaNBody.angularMomentum(mu, pos, vel)

/** Calls the C function rm_nbody_center_of_mass (double precision). */
fun centerOfMass(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): CenterOfMass =
    JavaNBody.centerOfMass(mu, pos, vel).toKotlin()

/** Calls the C function rm_nbody_center_of_mass_f32 (single precision). */
fun centerOfMass(mu: FloatArray, pos: FloatArray, vel: FloatArray): CenterOfMassF32 =
    JavaNBody.centerOfMass(mu, pos, vel).toKotlin()

/** Calls the C function rm_nbody_to_center_of_mass_frame (double precision). */
fun toCenterOfMassFrame(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): Unit =
    JavaNBody.toCenterOfMassFrame(mu, pos, vel)

/** Calls the C function rm_nbody_to_center_of_mass_frame_f32 (single precision). */
fun toCenterOfMassFrame(mu: FloatArray, pos: FloatArray, vel: FloatArray): Unit =
    JavaNBody.toCenterOfMassFrame(mu, pos, vel)

/** Calls the C function rm_nbody_min_free_fall_time (double precision). */
fun minFreeFallTime(mu: DoubleArray, pos: DoubleArray): Double =
    JavaNBody.minFreeFallTime(mu, pos)

/** Calls the C function rm_nbody_min_free_fall_time_f32 (single precision). */
fun minFreeFallTime(mu: FloatArray, pos: FloatArray): Float =
    JavaNBody.minFreeFallTime(mu, pos)

/** Calls the C function rm_nbody_min_crossing_time (double precision). */
fun minCrossingTime(pos: DoubleArray, vel: DoubleArray): Double =
    JavaNBody.minCrossingTime(pos, vel)

/** Calls the C function rm_nbody_min_crossing_time_f32 (single precision). */
fun minCrossingTime(pos: FloatArray, vel: FloatArray): Float =
    JavaNBody.minCrossingTime(pos, vel)

/** Calls the C function rm_nbody_hill_radius (double precision). */
fun hillRadius(a: Double, e: Double, muBody: Double, muCentral: Double): Double =
    JavaNBody.hillRadius(a, e, muBody, muCentral)

/** Calls the C function rm_nbody_hill_radius_f32 (single precision). */
fun hillRadius(a: Float, e: Float, muBody: Float, muCentral: Float): Float =
    JavaNBody.hillRadius(a, e, muBody, muCentral)

/** Calls the C function rm_nbody_virial_ratio (double precision). */
fun virialRatio(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0): Double =
    JavaNBody.virialRatio(mu, pos, vel, softening)

/** Calls the C function rm_nbody_virial_ratio_f32 (single precision). */
fun virialRatio(mu: FloatArray, pos: FloatArray, vel: FloatArray, softening: Float = 0.0f): Float =
    JavaNBody.virialRatio(mu, pos, vel, softening)

/** Calls the C function rm_nbody_leapfrog_kdk (double precision). */
fun leapfrogKdk(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit =
    JavaNBody.leapfrogKdk(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_leapfrog_dkd (double precision). */
fun leapfrogDkd(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit =
    JavaNBody.leapfrogDkd(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_yoshida4 (double precision). */
fun yoshida4(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit =
    JavaNBody.yoshida4(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_yoshida6 (double precision). */
fun yoshida6(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit =
    JavaNBody.yoshida6(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_triple_jump6 (double precision). */
fun tripleJump6(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit =
    JavaNBody.tripleJump6(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_triple_jump8 (double precision). */
fun tripleJump8(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit =
    JavaNBody.tripleJump8(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_to_jacobi (double precision). */
fun toJacobi(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): JacobiResult =
    JavaNBody.toJacobi(mu, pos, vel).toKotlin()

/** Calls the C function rm_nbody_from_jacobi (double precision). */
fun fromJacobi(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): JacobiResult =
    JavaNBody.fromJacobi(mu, pos, vel).toKotlin()

/** Calls the C function rm_nbody_closest_pair (double precision). */
fun closestPair(pos: DoubleArray): ClosestPair =
    JavaNBody.closestPair(pos).toKotlin()

/** Calls the C function rm_nbody_linear_closest_approach (double precision). */
fun linearClosestApproach(r1: DoubleArray, v1: DoubleArray, r2: DoubleArray, v2: DoubleArray, dt: Double): ClosestApproach =
    JavaNBody.linearClosestApproach(r1, v1, r2, v2, dt).toKotlin()

/** Calls the C function rm_nbody_leapfrog_kdk_f32 (single precision). */
fun leapfrogKdk(mu: FloatArray, pos: FloatArray, vel: FloatArray, softening: Float = 0.0f, dt: Float, steps: Long): Unit =
    JavaNBody.leapfrogKdk(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_leapfrog_dkd_f32 (single precision). */
fun leapfrogDkd(mu: FloatArray, pos: FloatArray, vel: FloatArray, softening: Float = 0.0f, dt: Float, steps: Long): Unit =
    JavaNBody.leapfrogDkd(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_yoshida4_f32 (single precision). */
fun yoshida4(mu: FloatArray, pos: FloatArray, vel: FloatArray, softening: Float = 0.0f, dt: Float, steps: Long): Unit =
    JavaNBody.yoshida4(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_yoshida6_f32 (single precision). */
fun yoshida6(mu: FloatArray, pos: FloatArray, vel: FloatArray, softening: Float = 0.0f, dt: Float, steps: Long): Unit =
    JavaNBody.yoshida6(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_triple_jump6_f32 (single precision). */
fun tripleJump6(mu: FloatArray, pos: FloatArray, vel: FloatArray, softening: Float = 0.0f, dt: Float, steps: Long): Unit =
    JavaNBody.tripleJump6(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_triple_jump8_f32 (single precision). */
fun tripleJump8(mu: FloatArray, pos: FloatArray, vel: FloatArray, softening: Float = 0.0f, dt: Float, steps: Long): Unit =
    JavaNBody.tripleJump8(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_to_jacobi_f32 (single precision). */
fun toJacobi(mu: FloatArray, pos: FloatArray, vel: FloatArray): JacobiResultF32 =
    JavaNBody.toJacobi(mu, pos, vel).toKotlin()

/** Calls the C function rm_nbody_from_jacobi_f32 (single precision). */
fun fromJacobi(mu: FloatArray, pos: FloatArray, vel: FloatArray): JacobiResultF32 =
    JavaNBody.fromJacobi(mu, pos, vel).toKotlin()

/** Calls the C function rm_nbody_closest_pair_f32 (single precision). */
fun closestPair(pos: FloatArray): ClosestPair =
    JavaNBody.closestPair(pos).toKotlin()

/** Calls the C function rm_nbody_linear_closest_approach_f32 (single precision). */
fun linearClosestApproach(r1: FloatArray, v1: FloatArray, r2: FloatArray, v2: FloatArray, dt: Float): ClosestApproach =
    JavaNBody.linearClosestApproach(r1, v1, r2, v2, dt).toKotlin()

/** Calls the C function rm_nbody_add (double precision). */
fun add(a: DoubleArray, b: DoubleArray): DoubleArray =
    JavaNBody.add(a, b)

/** Calls the C function rm_nbody_add_f32 (single precision). */
fun add(a: FloatArray, b: FloatArray): FloatArray =
    JavaNBody.add(a, b)

/** Calls the C function rm_nbody_sub (double precision). */
fun sub(a: DoubleArray, b: DoubleArray): DoubleArray =
    JavaNBody.sub(a, b)

/** Calls the C function rm_nbody_sub_f32 (single precision). */
fun sub(a: FloatArray, b: FloatArray): FloatArray =
    JavaNBody.sub(a, b)

/** Calls the C function rm_nbody_scale (double precision). */
fun scale(s: Double, a: DoubleArray): DoubleArray =
    JavaNBody.scale(s, a)

/** Calls the C function rm_nbody_scale_f32 (single precision). */
fun scale(s: Float, a: FloatArray): FloatArray =
    JavaNBody.scale(s, a)

/** Calls the C function rm_nbody_dot (double precision). */
fun dot(a: DoubleArray, b: DoubleArray): Double =
    JavaNBody.dot(a, b)

/** Calls the C function rm_nbody_dot_f32 (single precision). */
fun dot(a: FloatArray, b: FloatArray): Float =
    JavaNBody.dot(a, b)

/** Calls the C function rm_nbody_cross (double precision). */
fun cross(a: DoubleArray, b: DoubleArray): DoubleArray =
    JavaNBody.cross(a, b)

/** Calls the C function rm_nbody_cross_f32 (single precision). */
fun cross(a: FloatArray, b: FloatArray): FloatArray =
    JavaNBody.cross(a, b)

/** Calls the C function rm_nbody_norm (double precision). */
fun norm(a: DoubleArray): Double =
    JavaNBody.norm(a)

/** Calls the C function rm_nbody_norm_f32 (single precision). */
fun norm(a: FloatArray): Float =
    JavaNBody.norm(a)

/** Calls the C function rm_nbody_kick (double precision). */
fun kick(vel: DoubleArray, acc: DoubleArray, h: Double): Unit =
    JavaNBody.kick(vel, acc, h)

/** Calls the C function rm_nbody_kick_f32 (single precision). */
fun kick(vel: FloatArray, acc: FloatArray, h: Float): Unit =
    JavaNBody.kick(vel, acc, h)

/** Calls the C function rm_nbody_drift (double precision). */
fun drift(pos: DoubleArray, vel: DoubleArray, h: Double): Unit =
    JavaNBody.drift(pos, vel, h)

/** Calls the C function rm_nbody_drift_f32 (single precision). */
fun drift(pos: FloatArray, vel: FloatArray, h: Float): Unit =
    JavaNBody.drift(pos, vel, h)

/** Calls the C function rm_nbody_changeover_weight (double precision). */
fun changeoverWeight(r: Double, rCrit: Double): Double =
    JavaNBody.changeoverWeight(r, rCrit)

/** Calls the C function rm_nbody_changeover_weight_f32 (single precision). */
fun changeoverWeight(r: Float, rCrit: Float): Float =
    JavaNBody.changeoverWeight(r, rCrit)

/** Calls the C function rm_nbody_changeover_weight_derivative (double precision). */
fun changeoverWeightDerivative(r: Double, rCrit: Double): Double =
    JavaNBody.changeoverWeightDerivative(r, rCrit)

/** Calls the C function rm_nbody_changeover_weight_derivative_f32 (single precision). */
fun changeoverWeightDerivative(r: Float, rCrit: Float): Float =
    JavaNBody.changeoverWeightDerivative(r, rCrit)

/** Calls the C function rm_nbody_mutual_hill_radius (double precision). */
fun mutualHillRadius(a1: Double, a2: Double, mu1: Double, mu2: Double, muCentral: Double): Double =
    JavaNBody.mutualHillRadius(a1, a2, mu1, mu2, muCentral)

/** Calls the C function rm_nbody_mutual_hill_radius_f32 (single precision). */
fun mutualHillRadius(a1: Float, a2: Float, mu1: Float, mu2: Float, muCentral: Float): Float =
    JavaNBody.mutualHillRadius(a1, a2, mu1, mu2, muCentral)

/** Calls the C function rm_nbody_linear_collision_time (double precision). */
fun linearCollisionTime(r1: DoubleArray, v1: DoubleArray, r2: DoubleArray, v2: DoubleArray, radiusSum: Double, dt: Double): CollisionTime =
    JavaNBody.linearCollisionTime(r1, v1, r2, v2, radiusSum, dt).toKotlin()

/** Calls the C function rm_nbody_linear_collision_time_f32 (single precision). */
fun linearCollisionTime(r1: FloatArray, v1: FloatArray, r2: FloatArray, v2: FloatArray, radiusSum: Float, dt: Float): CollisionTime =
    JavaNBody.linearCollisionTime(r1, v1, r2, v2, radiusSum, dt).toKotlin()

/** Calls the C function rm_nbody_merge_pair (double precision). */
fun mergePair(mu1: Double, r1: DoubleArray, v1: DoubleArray, mu2: Double, r2: DoubleArray, v2: DoubleArray): DoubleArray =
    JavaNBody.mergePair(mu1, r1, v1, mu2, r2, v2)

/** Calls the C function rm_nbody_merge_pair_f32 (single precision). */
fun mergePair(mu1: Float, r1: FloatArray, v1: FloatArray, mu2: Float, r2: FloatArray, v2: FloatArray): FloatArray =
    JavaNBody.mergePair(mu1, r1, v1, mu2, r2, v2)

/** Calls the C function rm_nbody_suzuki4 (double precision). */
fun suzuki4(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit =
    JavaNBody.suzuki4(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_suzuki4_f32 (single precision). */
fun suzuki4(mu: FloatArray, pos: FloatArray, vel: FloatArray, softening: Float = 0.0f, dt: Float, steps: Long): Unit =
    JavaNBody.suzuki4(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_suzuki6 (double precision). */
fun suzuki6(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit =
    JavaNBody.suzuki6(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_suzuki6_f32 (single precision). */
fun suzuki6(mu: FloatArray, pos: FloatArray, vel: FloatArray, softening: Float = 0.0f, dt: Float, steps: Long): Unit =
    JavaNBody.suzuki6(mu, pos, vel, softening, dt, steps)

/** Calls the C function rm_nbody_moment_of_inertia (double precision). */
fun momentOfInertia(mu: DoubleArray, pos: DoubleArray): Double =
    JavaNBody.momentOfInertia(mu, pos)

/** Calls the C function rm_nbody_moment_of_inertia_f32 (single precision). */
fun momentOfInertia(mu: FloatArray, pos: FloatArray): Float =
    JavaNBody.momentOfInertia(mu, pos)

/** Calls the C function rm_nbody_moment_of_inertia_rate (double precision). */
fun momentOfInertiaRate(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): Double =
    JavaNBody.momentOfInertiaRate(mu, pos, vel)

/** Calls the C function rm_nbody_moment_of_inertia_rate_f32 (single precision). */
fun momentOfInertiaRate(mu: FloatArray, pos: FloatArray, vel: FloatArray): Float =
    JavaNBody.momentOfInertiaRate(mu, pos, vel)

/** Calls the C function rm_nbody_inertia_tensor (double precision). */
fun inertiaTensor(mu: DoubleArray, pos: DoubleArray): DoubleArray =
    JavaNBody.inertiaTensor(mu, pos)

/** Calls the C function rm_nbody_inertia_tensor_f32 (single precision). */
fun inertiaTensor(mu: FloatArray, pos: FloatArray): FloatArray =
    JavaNBody.inertiaTensor(mu, pos)

/** Calls the C function rm_nbody_pair_semi_major_axis (double precision). */
fun pairSemiMajorAxis(muPair: Double, dr: DoubleArray, dv: DoubleArray): Double =
    JavaNBody.pairSemiMajorAxis(muPair, dr, dv)

/** Calls the C function rm_nbody_pair_semi_major_axis_f32 (single precision). */
fun pairSemiMajorAxis(muPair: Float, dr: FloatArray, dv: FloatArray): Float =
    JavaNBody.pairSemiMajorAxis(muPair, dr, dv)

/** Calls the C function rm_nbody_pair_eccentricity (double precision). */
fun pairEccentricity(muPair: Double, dr: DoubleArray, dv: DoubleArray): Double =
    JavaNBody.pairEccentricity(muPair, dr, dv)

/** Calls the C function rm_nbody_pair_eccentricity_f32 (single precision). */
fun pairEccentricity(muPair: Float, dr: FloatArray, dv: FloatArray): Float =
    JavaNBody.pairEccentricity(muPair, dr, dv)

/** Calls the C function rm_nbody_min_pair_period (double precision). */
fun minPairPeriod(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): Double =
    JavaNBody.minPairPeriod(mu, pos, vel)

/** Calls the C function rm_nbody_min_pair_period_f32 (single precision). */
fun minPairPeriod(mu: FloatArray, pos: FloatArray, vel: FloatArray): Float =
    JavaNBody.minPairPeriod(mu, pos, vel)

/** Calls the C function rm_nbody_kepler_drift (double precision). */
fun keplerDrift(gm: Double, pos: DoubleArray, vel: DoubleArray, dt: Double): DoubleArray =
    JavaNBody.keplerDrift(gm, pos, vel, dt)

/** Calls the C function rm_nbody_kepler_drift_f32 (single precision). */
fun keplerDrift(gm: Float, pos: FloatArray, vel: FloatArray, dt: Float): FloatArray =
    JavaNBody.keplerDrift(gm, pos, vel, dt)

/** Calls the C function rm_nbody_wisdom_holman (double precision). */
fun wisdomHolman(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, dt: Double, steps: Long): Unit =
    JavaNBody.wisdomHolman(mu, pos, vel, dt, steps)

/** Calls the C function rm_nbody_wisdom_holman_f32 (single precision). */
fun wisdomHolman(mu: FloatArray, pos: FloatArray, vel: FloatArray, dt: Float, steps: Long): Unit =
    JavaNBody.wisdomHolman(mu, pos, vel, dt, steps)

/** Calls the C function rm_nbody_leapfrog_kdk_compensated (double precision). */
fun leapfrogKdkCompensated(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, posC: DoubleArray, velC: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit =
    JavaNBody.leapfrogKdkCompensated(mu, pos, vel, posC, velC, softening, dt, steps)

/** Calls the C function rm_nbody_leapfrog_kdk_compensated_f32 (single precision). */
fun leapfrogKdkCompensated(mu: FloatArray, pos: FloatArray, vel: FloatArray, posC: FloatArray, velC: FloatArray, softening: Float = 0.0f, dt: Float, steps: Long): Unit =
    JavaNBody.leapfrogKdkCompensated(mu, pos, vel, posC, velC, softening, dt, steps)

/** Maps a raw C status to its error kind number. */
fun errorKind(code: Int): Int =
    JavaNBody.errorKind(code)

/** Names a raw C status. */
fun errorKindName(code: Int): String =
    JavaNBody.errorKindName(code)

/** Bytes per cell for the double precision tree. */
fun treeNodeSize(): Long =
    JavaNBody.treeNodeSize()

/** Bytes of cell alignment for the double precision tree. */
fun treeNodeAlign(): Long =
    JavaNBody.treeNodeAlign()

/** Computes the tiled direct gravitational field. Calls rm_nbody_accelerations_tiled_nhp07; see the Java page for units and errors. */
fun accelerationsTiledNhp07(mu: DoubleArray, pos: DoubleArray, softening: Double = 0.0, tile: Long): DoubleArray =
    JavaNBody.accelerationsTiledNhp07(mu, pos, softening, tile)

/** Computes a Barnes-Hut field with private aligned tree and order workspaces. Calls rm_nbody_accelerations_tree_bh86; see the Java page for units and errors. */
fun accelerationsTreeBh86(mu: DoubleArray, pos: DoubleArray, softening: Double = 0.0, theta: Double): DoubleArray =
    JavaNBody.accelerationsTreeBh86(mu, pos, softening, theta)

/** Computes Henon unit sizes without changing a system. Calls rm_nbody_henon_units_hm86; see the Java page for units and errors. */
fun henonUnitsHm86(totalMass: Double, virialRadius: Double, g: Double): HenonUnits =
    JavaNBody.henonUnitsHm86(totalMass, virialRadius, g).toHenonUnits()

/** Moves into the center-of-mass frame and scales the system to Henon units. Calls rm_nbody_to_henon_hm86; see the Java page for units and errors. */
fun toHenonHm86(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): HenonUnits =
    JavaNBody.toHenonHm86(mu, pos, vel).toHenonUnits()

/** Converts positions and velocities in place using the supplied unit sizes. Calls rm_nbody_from_physical; see the Java page for units and errors. */
fun fromPhysical(length: Double, mass: Double, time: Double, pos: DoubleArray, vel: DoubleArray): Unit =
    JavaNBody.fromPhysical(length, mass, time, pos, vel)

/** Converts positions and velocities in place using the supplied unit sizes. Calls rm_nbody_to_physical; see the Java page for units and errors. */
fun toPhysical(length: Double, mass: Double, time: Double, pos: DoubleArray, vel: DoubleArray): Unit =
    JavaNBody.toPhysical(length, mass, time, pos, vel)

/** Integrates central-body encounters with private work arrays. Calls rm_nbody_hybrid_c99; see the Java page for units and errors. */
fun hybridC99(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, rCrit: DoubleArray, dt: Double, steps: Long, substeps: Long): Unit =
    JavaNBody.hybridC99(mu, pos, vel, rCrit, dt, steps, substeps)

/** Integrates central-body encounters with private work arrays. Calls rm_nbody_hybrid_dll98; see the Java page for units and errors. */
fun hybridDll98(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, rCrit: DoubleArray, dt: Double, steps: Long, substeps: Long, levels: Int, ratio: Double): Unit =
    JavaNBody.hybridDll98(mu, pos, vel, rCrit, dt, steps, substeps, levels, ratio)

/** Bytes per cell for the single precision tree. */
fun treeNodeSizeF32(): Long =
    JavaNBody.treeNodeSizeF32()

/** Bytes of cell alignment for the single precision tree. */
fun treeNodeAlignF32(): Long =
    JavaNBody.treeNodeAlignF32()

/** Computes the tiled direct gravitational field. Calls rm_nbody_accelerations_tiled_nhp07_f32; see the Java page for units and errors. */
fun accelerationsTiledNhp07(mu: FloatArray, pos: FloatArray, softening: Float = 0.0f, tile: Long): FloatArray =
    JavaNBody.accelerationsTiledNhp07(mu, pos, softening, tile)

/** Computes a Barnes-Hut field with private aligned tree and order workspaces. Calls rm_nbody_accelerations_tree_bh86_f32; see the Java page for units and errors. */
fun accelerationsTreeBh86(mu: FloatArray, pos: FloatArray, softening: Float = 0.0f, theta: Float): FloatArray =
    JavaNBody.accelerationsTreeBh86(mu, pos, softening, theta)

/** Computes Henon unit sizes without changing a system. Calls rm_nbody_henon_units_hm86_f32; see the Java page for units and errors. */
fun henonUnitsHm86(totalMass: Float, virialRadius: Float, g: Float): HenonUnitsF32 =
    JavaNBody.henonUnitsHm86(totalMass, virialRadius, g).toHenonUnits()

/** Moves into the center-of-mass frame and scales the system to Henon units. Calls rm_nbody_to_henon_hm86_f32; see the Java page for units and errors. */
fun toHenonHm86(mu: FloatArray, pos: FloatArray, vel: FloatArray): HenonUnitsF32 =
    JavaNBody.toHenonHm86(mu, pos, vel).toHenonUnits()

/** Converts positions and velocities in place using the supplied unit sizes. Calls rm_nbody_from_physical_f32; see the Java page for units and errors. */
fun fromPhysical(length: Float, mass: Float, time: Float, pos: FloatArray, vel: FloatArray): Unit =
    JavaNBody.fromPhysical(length, mass, time, pos, vel)

/** Converts positions and velocities in place using the supplied unit sizes. Calls rm_nbody_to_physical_f32; see the Java page for units and errors. */
fun toPhysical(length: Float, mass: Float, time: Float, pos: FloatArray, vel: FloatArray): Unit =
    JavaNBody.toPhysical(length, mass, time, pos, vel)

/** Integrates central-body encounters with private work arrays. Calls rm_nbody_hybrid_c99_f32; see the Java page for units and errors. */
fun hybridC99(mu: FloatArray, pos: FloatArray, vel: FloatArray, rCrit: FloatArray, dt: Float, steps: Long, substeps: Long): Unit =
    JavaNBody.hybridC99(mu, pos, vel, rCrit, dt, steps, substeps)

/** Integrates central-body encounters with private work arrays. Calls rm_nbody_hybrid_dll98_f32; see the Java page for units and errors. */
fun hybridDll98(mu: FloatArray, pos: FloatArray, vel: FloatArray, rCrit: FloatArray, dt: Float, steps: Long, substeps: Long, levels: Int, ratio: Float): Unit =
    JavaNBody.hybridDll98(mu, pos, vel, rCrit, dt, steps, substeps, levels, ratio)

/** Hill radius, with a standard deviation for each input. The value has the bits of the plain call hillRadius. */
fun hillRadius(a: Measured, e: Measured, muBody: Measured, muCentral: Measured): UncertainValue =
    JavaNBody.hillRadius(a.toJava(), e.toJava(), muBody.toJava(), muCentral.toJava()).toKotlin()

/** Lower-level form of hillRadius: arrays and an optional correlation matrix. */
fun hillRadiusPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    JavaNBody.hillRadiusPropagate(values, stdDevs, corr).toKotlin()

/** Changeover weight, with a standard deviation for each input. The value has the bits of the plain call changeoverWeight. */
fun changeoverWeight(r: Measured, rCrit: Measured): UncertainValue =
    JavaNBody.changeoverWeight(r.toJava(), rCrit.toJava()).toKotlin()

/** Lower-level form of changeoverWeight: arrays and an optional correlation matrix. */
fun changeoverWeightPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    JavaNBody.changeoverWeightPropagate(values, stdDevs, corr).toKotlin()

/** Derivative of the changeover weight, with a standard deviation for each input. The value has the bits of the plain call changeoverWeightDerivative. */
fun changeoverWeightDerivative(r: Measured, rCrit: Measured): UncertainValue =
    JavaNBody.changeoverWeightDerivative(r.toJava(), rCrit.toJava()).toKotlin()

/** Lower-level form of changeoverWeightDerivative: arrays and an optional correlation matrix. */
fun changeoverWeightDerivativePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    JavaNBody.changeoverWeightDerivativePropagate(values, stdDevs, corr).toKotlin()

/** Mutual Hill radius, with a standard deviation for each input. The value has the bits of the plain call mutualHillRadius. */
fun mutualHillRadius(a1: Measured, a2: Measured, mu1: Measured, mu2: Measured, muCentral: Measured): UncertainValue =
    JavaNBody.mutualHillRadius(a1.toJava(), a2.toJava(), mu1.toJava(), mu2.toJava(), muCentral.toJava()).toKotlin()

/** Lower-level form of mutualHillRadius: arrays and an optional correlation matrix. */
fun mutualHillRadiusPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    JavaNBody.mutualHillRadiusPropagate(values, stdDevs, corr).toKotlin()

/** Henon unit sizes with a standard deviation for each input. The values have the bits of the plain call henonUnitsHm86. An output that is unavailable gives isAvailable; when no output is left, this throws. */
fun henonUnitsHm86(totalMass: Measured, virialRadius: Measured, g: Measured): UnitSystemValue =
    JavaNBody.henonUnitsHm86(totalMass.toJava(), virialRadius.toJava(), g.toJava()).toKotlin()

/** Lower-level form of henonUnitsHm86: arrays and an optional correlation matrix. */
fun henonUnitsHm86Propagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): UnitSystemValue =
    JavaNBody.henonUnitsHm86Propagate(values, stdDevs, corr).toKotlin()
