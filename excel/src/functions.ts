import { NbodyError, STATUS } from "../../wasm/js/nbody.js";
import { call, engine } from "./engine.ts";

/**
 * Advance velocities with fixed accelerations.
 * @customfunction KICK
 * @param vel Velocities in L/t; finite values, matching acc length, three components per body.
 * @param acc Accelerations in L/t^2; finite values, matching vel length.
 * @param h Signed finite interval in t.
 * @returns Velocities in L/t, as a column in body and component order.
 */
export function kick(vel: number[][], acc: number[][], h: number): number[][] {
  return call(() =>
    engine()
      .f64.kick(vel.flat().length / 3, h, vel.flat(), acc.flat())
      .map((v) => [v]),
  );
}

/**
 * Advance positions with fixed velocities.
 * @customfunction DRIFT
 * @param pos Positions in L; finite values, matching vel length, three components per body.
 * @param vel Velocities in L/t; finite values, matching pos length.
 * @param h Signed finite interval in t.
 * @returns Positions in L, as a column in body and component order.
 */
export function drift(pos: number[][], vel: number[][], h: number): number[][] {
  return call(() =>
    engine()
      .f64.drift(pos.flat().length / 3, h, pos.flat(), vel.flat())
      .map((v) => [v]),
  );
}

/**
 * Add two three-component vectors in the same units.
 * @customfunction ADD
 * @param a Three components in the same units as b; no checked range.
 * @param b Three components in the same units as a; no checked range.
 * @returns Three components in the input units, as a column.
 */
export function add(a: number[][], b: number[][]): number[][] {
  return call(() =>
    engine()
      .f64.add(a.flat(), b.flat())
      .map((v) => [v]),
  );
}

/**
 * Subtract the second three-component vector from the first.
 * @customfunction SUB
 * @param a Three components in the same units as b; no checked range.
 * @param b Three components in the same units as a; no checked range.
 * @returns Three components in the input units, as a column.
 */
export function sub(a: number[][], b: number[][]): number[][] {
  return call(() =>
    engine()
      .f64.sub(a.flat(), b.flat())
      .map((v) => [v]),
  );
}

type R = number[][];
function column(values: readonly number[]): R {
  return values.map((value) => [value]);
}
type Composition = (
  mu: R,
  pos: R,
  vel: R,
  acc: R,
  softening: number,
  dt: number,
  steps: number,
) => R;
function composition(
  name: "yoshida4" | "tripleJump6" | "tripleJump8" | "suzuki4" | "suzuki6",
): Composition {
  return (mu, pos, vel, acc, softening, dt, steps): R =>
    call(() => {
      if (!Number.isInteger(steps) || steps < 0 || steps > 4294967295)
        throw new NbodyError(STATUS.BAD_CALL, "bad_call", "steps", "must be a u32 integer");
      const result = engine().f64[name](
        mu.flat().length,
        softening,
        dt,
        steps,
        mu.flat(),
        pos.flat(),
        vel.flat(),
        acc.flat(),
      );
      return [[...result.pos, ...result.vel, ...result.acc]];
    });
}
/** Scale a three-component vector.
 * @customfunction SCALE
 * @param s Scalar; no checked range, in scalar units.
 * @param a Three components; no checked range, in input units.
 * @returns Column in scalar times input units. */
export const scale = (s: number, a: R): R => call(() => column(engine().f64.scale(s, a.flat())));
/** Dot product of two vectors.
 * @customfunction DOT
 * @param a Three components; no checked range, in input units.
 * @param b Three components; no checked range, in input units.
 * @returns Scalar in the product of input units. */
export const dot = (a: R, b: R): number => call(() => engine().f64.dot(a.flat(), b.flat()));
/** Right-handed cross product of two vectors.
 * @customfunction CROSS
 * @param a Three components; no checked range, in input units.
 * @param b Three components; no checked range, in input units.
 * @returns Column in the product of input units. */
export const cross = (a: R, b: R): R => call(() => column(engine().f64.cross(a.flat(), b.flat())));
/** Euclidean length of a vector.
 * @customfunction NORM
 * @param a Three components; no checked range, in input units.
 * @returns Length in input units. */
export const norm = (a: R): number => call(() => engine().f64.norm(a.flat()));
/** Find the first nearest pair.
 * @customfunction CLOSEST_PAIR
 * @param pos Finite positions in L; at least two bodies, three components each.
 * @returns One row: i, j (zero-based), distance (L). */
export function closest_pair(pos: R): R {
  return call(() => {
    const result = engine().f64.closestPair(pos.flat().length / 3, pos.flat());
    return [[result.i, result.j, result.distance]];
  });
}
/** Closest approach along straight paths.
 * @customfunction LINEAR_CLOSEST_APPROACH
 * @param r1 Finite position in L; three components.
 * @param v1 Finite velocity in L/t; three components.
 * @param r2 Finite position in L; three components.
 * @param v2 Finite velocity in L/t; three components.
 * @param dt Finite search duration in t, at least zero.
 * @returns One row: time (t), distance (L). */
export function linear_closest_approach(r1: R, v1: R, r2: R, v2: R, dt: number): R {
  return call(() => {
    const result = engine().f64.linearClosestApproach(
      r1.flat(),
      v1.flat(),
      r2.flat(),
      v2.flat(),
      dt,
    );
    return [[result.time, result.distance]];
  });
}
/** First sphere contact along straight paths.
 * @customfunction LINEAR_COLLISION_TIME
 * @param r1 Finite position in L; three components.
 * @param v1 Finite velocity in L/t; three components.
 * @param r2 Finite position in L; three components.
 * @param v2 Finite velocity in L/t; three components.
 * @param radius_sum Finite sum of radii in L, at least zero.
 * @param dt Finite search duration in t, at least zero.
 * @returns Contact time in t, or FALSE when there is no contact. */
export function linear_collision_time(
  r1: R,
  v1: R,
  r2: R,
  v2: R,
  radius_sum: number,
  dt: number,
): number | false {
  return call(
    () =>
      engine().f64.linearCollisionTime(
        r1.flat(),
        v1.flat(),
        r2.flat(),
        v2.flat(),
        radius_sum,
        dt,
      ) ?? false,
  );
}
/** Merge two bodies conserving mass parameter and momentum.
 * @customfunction MERGE_PAIR
 * @param mu1 Finite nonnegative G times mass in L^3/t^2; total must be positive.
 * @param r1 Finite position in L; three components.
 * @param v1 Finite velocity in L/t; three components.
 * @param mu2 Finite nonnegative G times mass in L^3/t^2; total must be positive.
 * @param r2 Finite position in L; three components.
 * @param v2 Finite velocity in L/t; three components.
 * @returns One row: mu (L^3/t^2), pos x/y/z (L), vel x/y/z (L/t). */
export function merge_pair(mu1: number, r1: R, v1: R, mu2: number, r2: R, v2: R): R {
  return call(() => {
    const result = engine().f64.mergePair(mu1, r1.flat(), v1.flat(), mu2, r2.flat(), v2.flat());
    return [[result.mu, ...result.pos, ...result.vel]];
  });
}
/** Smooth encounter changeover weight.
 * @customfunction CHANGEOVER_WEIGHT
 * @param r Finite separation in L, at least zero.
 * @param r_crit Finite critical radius in L, greater than zero.
 * @returns Dimensionless weight. */
export const changeover_weight = (r: number, r_crit: number): number =>
  call(() => engine().f64.changeoverWeight(r, r_crit));
/** Radial derivative of the changeover weight.
 * @customfunction CHANGEOVER_WEIGHT_DERIVATIVE
 * @param r Finite separation in L, at least zero.
 * @param r_crit Finite critical radius in L, greater than zero.
 * @returns Radial slope in 1/L. */
export const changeover_weight_derivative = (r: number, r_crit: number): number =>
  call(() => engine().f64.changeoverWeightDerivative(r, r_crit));
/** Mutual Hill radius about a central mass.
 * @customfunction MUTUAL_HILL_RADIUS
 * @param a1 Finite positive semimajor axis in L.
 * @param a2 Finite positive semimajor axis in L.
 * @param mu1 Finite nonnegative G times mass in L^3/t^2.
 * @param mu2 Finite nonnegative G times mass in L^3/t^2.
 * @param mu_central Finite positive G times mass in L^3/t^2.
 * @returns Radius in L. */
export const mutual_hill_radius = (
  a1: number,
  a2: number,
  mu1: number,
  mu2: number,
  mu_central: number,
): number => call(() => engine().f64.mutualHillRadius(a1, a2, mu1, mu2, mu_central));
/** Direct pair-sum gravitational accelerations.
 * @customfunction ACCELERATIONS
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param softening Finite Plummer length in L, at least zero.
 * @param acc Work accelerations in L/t^2; three components per body, matching mu; initial values ignored.
 * @returns Acceleration column in L/t^2, body then component order. */
export function accelerations(mu: R, pos: R, softening: number, acc: R): R {
  return call(() => {
    if (acc.flat().length !== 3 * mu.flat().length)
      throw new NbodyError(STATUS.INVALID_INPUT, "invalid_input", "acc", "length must match mu");
    return column(engine().f64.accelerations(mu.flat().length, softening, mu.flat(), pos.flat()));
  });
}
/** G times total kinetic plus potential energy.
 * @customfunction ENERGY
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @param softening Finite Plummer length in L, at least zero.
 * @returns G times energy in L^5/t^4. */
export function energy(mu: R, pos: R, vel: R, softening: number): number {
  return call(() =>
    engine().f64.energy(mu.flat().length, softening, mu.flat(), pos.flat(), vel.flat()),
  );
}
/** Advance a system by fixed symplectic composition steps.
 * @customfunction YOSHIDA4
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @param acc Work accelerations in L/t^2; three components per body, matching mu; initial values ignored.
 * @param softening Finite Plummer length in L, at least zero.
 * @param dt Signed finite step size in t; zero allowed.
 * @param steps Dimensionless whole count in [0, 4294967295], checked before integration.
 * @returns One row: pos (L), vel (L/t), acc (L/t^2), each in body/component order. */
export const yoshida4: Composition = composition("yoshida4");
/** Advance a system by fixed symplectic composition steps.
 * @customfunction TRIPLE_JUMP6
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @param acc Work accelerations in L/t^2; three components per body, matching mu; initial values ignored.
 * @param softening Finite Plummer length in L, at least zero.
 * @param dt Signed finite step size in t; zero allowed.
 * @param steps Dimensionless whole count in [0, 4294967295], checked before integration.
 * @returns One row: pos (L), vel (L/t), acc (L/t^2), each in body/component order. */
export const triple_jump6: Composition = composition("tripleJump6");
/** Advance a system by fixed symplectic composition steps.
 * @customfunction TRIPLE_JUMP8
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @param acc Work accelerations in L/t^2; three components per body, matching mu; initial values ignored.
 * @param softening Finite Plummer length in L, at least zero.
 * @param dt Signed finite step size in t; zero allowed.
 * @param steps Dimensionless whole count in [0, 4294967295], checked before integration.
 * @returns One row: pos (L), vel (L/t), acc (L/t^2), each in body/component order. */
export const triple_jump8: Composition = composition("tripleJump8");
/** Advance a system by fixed symplectic composition steps.
 * @customfunction SUZUKI4
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @param acc Work accelerations in L/t^2; three components per body, matching mu; initial values ignored.
 * @param softening Finite Plummer length in L, at least zero.
 * @param dt Signed finite step size in t; zero allowed.
 * @param steps Dimensionless whole count in [0, 4294967295], checked before integration.
 * @returns One row: pos (L), vel (L/t), acc (L/t^2), each in body/component order. */
export const suzuki4: Composition = composition("suzuki4");
/** Advance a system by fixed symplectic composition steps.
 * @customfunction SUZUKI6
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @param acc Work accelerations in L/t^2; three components per body, matching mu; initial values ignored.
 * @param softening Finite Plummer length in L, at least zero.
 * @param dt Signed finite step size in t; zero allowed.
 * @param steps Dimensionless whole count in [0, 4294967295], checked before integration.
 * @returns One row: pos (L), vel (L/t), acc (L/t^2), each in body/component order. */
export const suzuki6: Composition = composition("suzuki6");
/** G times the system momentum.
 * @customfunction MOMENTUM
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @returns Three-component column in L^4/t^3. */
export const momentum = (mu: R, vel: R): R =>
  call(() => column(engine().f64.momentum(mu.flat().length, mu.flat(), vel.flat())));
/** G times the system angular momentum.
 * @customfunction ANGULAR_MOMENTUM
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @returns Three-component column in L^5/t^3. */
export function angular_momentum(mu: R, pos: R, vel: R): R {
  return call(() =>
    column(engine().f64.angularMomentum(mu.flat().length, mu.flat(), pos.flat(), vel.flat())),
  );
}
