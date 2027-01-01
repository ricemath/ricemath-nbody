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
const fields = (value: Record<string, readonly number[]>): R => [Object.values(value).flat()];
const column = (values: readonly number[]): R => values.map((value) => [value]);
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
  name:
    | "yoshida4"
    | "yoshida6"
    | "tripleJump6"
    | "tripleJump8"
    | "suzuki4"
    | "suzuki6"
    | "leapfrogKdk"
    | "leapfrogDkd",
): Composition {
  return (mu, pos, vel, acc, softening, dt, steps): R =>
    call(() => {
      stepsChecked(steps);
      const inputs = [mu.flat(), pos.flat(), vel.flat(), acc.flat()] as const;
      const result = engine().f64[name](mu.flat().length, softening, dt, steps, ...inputs);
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
    const closest = engine().f64.linearClosestApproach;
    const result = closest(r1.flat(), v1.flat(), r2.flat(), v2.flat(), dt);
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
  return call(() => {
    const collision = engine().f64.linearCollisionTime;
    return collision(r1.flat(), v1.flat(), r2.flat(), v2.flat(), radius_sum, dt) ?? false;
  });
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
export const energy = (mu: R, pos: R, vel: R, softening: number): number =>
  call(() => engine().f64.energy(mu.flat().length, softening, mu.flat(), pos.flat(), vel.flat()));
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
 * @customfunction YOSHIDA6
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @param acc Work accelerations in L/t^2; three components per body, matching mu; initial values ignored.
 * @param softening Finite Plummer length in L, at least zero.
 * @param dt Signed finite step size in t; zero allowed.
 * @param steps Dimensionless whole count in [0, 4294967295], checked before integration.
 * @returns One row: pos (L), vel (L/t), acc (L/t^2), each in body/component order. */
export const yoshida6: Composition = composition("yoshida6");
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
export const angular_momentum = (mu: R, pos: R, vel: R): R =>
  call(() =>
    column(engine().f64.angularMomentum(mu.flat().length, mu.flat(), pos.flat(), vel.flat())),
  );

function stepsChecked(steps: number): number {
  if (!Number.isInteger(steps) || steps < 0 || steps > 4294967295)
    throw new NbodyError(STATUS.BAD_CALL, "bad_call", "steps", "must be a u32 integer");
  return steps;
}
function lengthChecked(name: string, values: R, count: number): void {
  if (values.flat().length !== count)
    throw new NbodyError(STATUS.INVALID_INPUT, "invalid_input", name, "length must match mu");
}
/** Find the bulk position and velocity.
 * @customfunction CENTER_OF_MASS
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @returns One row: pos (L), vel (L/t), each in body/component order. */
export const center_of_mass = (mu: R, pos: R, vel: R): R =>
  call(() =>
    fields(engine().f64.centerOfMass(mu.flat().length, mu.flat(), pos.flat(), vel.flat())),
  );
/** Subtract the bulk position and velocity.
 * @customfunction TO_CENTER_OF_MASS_FRAME
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @returns One row: pos (L), vel (L/t), each in body/component order. */
export const to_center_of_mass_frame = (mu: R, pos: R, vel: R): R =>
  call(() =>
    fields(engine().f64.toCenterOfMassFrame(mu.flat().length, mu.flat(), pos.flat(), vel.flat())),
  );
/** G times the centered scalar moment of inertia.
 * @customfunction MOMENT_OF_INERTIA
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @returns L^5/t^2. */
export const moment_of_inertia = (mu: R, pos: R): number =>
  call(() => engine().f64.momentOfInertia(mu.flat().length, mu.flat(), pos.flat()));
/** G times the rate of the centered scalar moment.
 * @customfunction MOMENT_OF_INERTIA_RATE
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @returns L^5/t^3. */
export const moment_of_inertia_rate = (mu: R, pos: R, vel: R): number =>
  call(() => engine().f64.momentOfInertiaRate(mu.flat().length, mu.flat(), pos.flat(), vel.flat()));
/** G times the centered inertia tensor.
 * @customfunction INERTIA_TENSOR
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @returns L^5/t^2, as a column in tensor row order. */
export const inertia_tensor = (mu: R, pos: R): R =>
  call(() => column(engine().f64.inertiaTensor(mu.flat().length, mu.flat(), pos.flat())));
/** Convert body coordinates to Jacobi coordinates.
 * @customfunction TO_JACOBI
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @param out_pos Output positions in L; three components per body; contents ignored.
 * @param out_vel Output velocities in L/t; three components per body; contents ignored.
 * @returns One row: out_pos (L), out_vel (L/t), in body/component order. */
export function to_jacobi(mu: R, pos: R, vel: R, out_pos: R, out_vel: R): R {
  return call(() => {
    lengthChecked("out_pos", out_pos, 3 * mu.flat().length);
    lengthChecked("out_vel", out_vel, 3 * mu.flat().length);
    return fields(engine().f64.toJacobi(mu.flat().length, mu.flat(), pos.flat(), vel.flat()));
  });
}
/** Convert Jacobi coordinates to body coordinates.
 * @customfunction FROM_JACOBI
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @param out_pos Output positions in L; three components per body; contents ignored.
 * @param out_vel Output velocities in L/t; three components per body; contents ignored.
 * @returns One row: out_pos (L), out_vel (L/t), in body/component order. */
export function from_jacobi(mu: R, pos: R, vel: R, out_pos: R, out_vel: R): R {
  return call(() => {
    lengthChecked("out_pos", out_pos, 3 * mu.flat().length);
    lengthChecked("out_vel", out_vel, 3 * mu.flat().length);
    return fields(engine().f64.fromJacobi(mu.flat().length, mu.flat(), pos.flat(), vel.flat()));
  });
}
/** Advance a relative two-body state.
 * @customfunction KEPLER_DRIFT
 * @param gm Finite positive gravitational parameter in L^3/t^2.
 * @param pos Three finite components in L; nonzero position.
 * @param vel Three finite components in L/t.
 * @param dt Signed finite interval in t; zero allowed.
 * @returns One row: pos x/y/z (L), vel x/y/z (L/t). */
export const kepler_drift = (gm: number, pos: R, vel: R, dt: number): R =>
  call(() => fields(engine().f64.keplerDrift(gm, dt, pos.flat(), vel.flat())));
/** Advance with fixed second-order leapfrog steps.
 * @customfunction LEAPFROG_KDK
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @param acc Work accelerations in L/t^2; three components per body, matching mu; initial values ignored.
 * @param softening Finite nonnegative Plummer length in L.
 * @param dt Signed finite step size in t; zero allowed.
 * @param steps Dimensionless whole count in [0, 4294967295], checked before integration.
 * @returns One row: pos (L), vel (L/t), acc (L/t^2), in body/component order. */
export const leapfrog_kdk: Composition = composition("leapfrogKdk");
/** Advance with fixed second-order leapfrog steps.
 * @customfunction LEAPFROG_DKD
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @param acc Work accelerations in L/t^2; three components per body, matching mu; initial values ignored.
 * @param softening Finite nonnegative Plummer length in L.
 * @param dt Signed finite step size in t; zero allowed.
 * @param steps Dimensionless whole count in [0, 4294967295], checked before integration.
 * @returns One row: pos (L), vel (L/t), acc (L/t^2), in body/component order. */
export const leapfrog_dkd: Composition = composition("leapfrogDkd");
/** Advance a hierarchy with Jacobi kick-drift-kick steps.
 * @customfunction WISDOM_HOLMAN
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @param acc Work accelerations in L/t^2; three components per body, matching mu; initial values ignored.
 * @param jpos Jacobi workspace in L; three components per body, contents unspecified.
 * @param jvel Jacobi workspace in L/t; three components per body, contents unspecified.
 * @param dt Signed finite step size in t; zero allowed.
 * @param steps Dimensionless whole count in [0, 4294967295], checked before integration.
 * @returns One row: pos (L), vel (L/t), acc (L/t^2), jpos (L), jvel (L/t), in body/component order. */
export function wisdom_holman(
  mu: R,
  pos: R,
  vel: R,
  acc: R,
  jpos: R,
  jvel: R,
  dt: number,
  steps: number,
): R {
  return call(() => {
    const args = [mu.flat(), pos.flat(), vel.flat(), acc.flat(), jpos.flat(), jvel.flat()] as const;
    return fields(engine().f64.wisdomHolman(mu.flat().length, dt, stepsChecked(steps), ...args));
  });
}
/** Advance leapfrog steps with retained summation corrections.
 * @customfunction LEAPFROG_KDK_COMPENSATED
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @param acc Work accelerations in L/t^2; three components per body, matching mu; initial values ignored.
 * @param corr Finite corrections: 3n position values (L), then 3n velocity values (L/t); initialize to zero, retain across calls.
 * @param softening Finite nonnegative Plummer length in L.
 * @param dt Signed finite step size in t; zero allowed.
 * @param steps Dimensionless whole count in [0, 4294967295], checked before integration.
 * @returns One row: pos (L), vel (L/t), acc (L/t^2), pos_c (L), vel_c (L/t), in body/component order. */
export function leapfrog_kdk_compensated(
  mu: R,
  pos: R,
  vel: R,
  acc: R,
  corr: R,
  softening: number,
  dt: number,
  steps: number,
): R {
  return call(() => {
    lengthChecked("corr", corr, 6 * mu.flat().length);
    const c = corr.flat(),
      n = mu.flat().length,
      width = 3 * n;
    const args = [
      mu.flat(),
      pos.flat(),
      vel.flat(),
      acc.flat(),
      c.slice(0, width),
      c.slice(width),
    ] as const;
    const integrate = engine().f64.leapfrogKdkCompensated;
    return fields(integrate(n, softening, dt, stepsChecked(steps), ...args));
  });
}
/** Accelerations by tiles of sources, the same field as ACCELERATIONS.
 * @customfunction ACCELERATIONS_TILED_NHP07
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param softening Finite nonnegative Plummer length in L.
 * @param tile Whole number of sources per tile, at least one.
 * @returns Accelerations in L/t^2, as a column in body and component order. */
export function accelerations_tiled_nhp07(mu: R, pos: R, softening: number, tile: number): R {
  return call(() =>
    column(
      engine().tree.f64.accelerationsTiled(
        mu.flat().length,
        softening,
        tile,
        mu.flat(),
        pos.flat(),
      ),
    ),
  );
}
/** Accelerations by a Barnes-Hut tree with monopole nodes.
 * @customfunction ACCELERATIONS_TREE_BH86
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param softening Finite nonnegative Plummer length in L.
 * @param theta Finite nonnegative opening angle, dimensionless; zero gives the direct sum.
 * @returns Accelerations in L/t^2, as a column in body and component order. */
export function accelerations_tree_bh86(mu: R, pos: R, softening: number, theta: number): R {
  return call(() =>
    column(
      engine().tree.f64.accelerationsBarnesHut(
        mu.flat().length,
        softening,
        theta,
        mu.flat(),
        pos.flat(),
      ),
    ),
  );
}
/** Scale a system to N-body (Henon) units.
 * @customfunction TO_HENON_HM86
 * @param mu Nonempty finite positive G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @returns One row: length (L), mass (M), time (t), then mu, pos, vel in Henon units. */
export function to_henon_hm86(mu: R, pos: R, vel: R): R {
  return call(() => {
    const result = engine().units.f64.toHenon(mu.flat().length, mu.flat(), pos.flat(), vel.flat());
    return [[result.length, result.mass, result.time, ...result.mu, ...result.pos, ...result.vel]];
  });
}
/** Convert positions and velocities from system units to caller units.
 * @customfunction TO_PHYSICAL
 * @param length Finite positive length unit in L.
 * @param mass Finite positive mass unit in M.
 * @param time Finite positive time unit in t.
 * @param pos Finite positions in system units; three components per body.
 * @param vel Finite velocities in system units, matching pos.
 * @returns One row: pos (L), then vel (L/t), in body and component order. */
export function to_physical(length: number, mass: number, time: number, pos: R, vel: R): R {
  return call(() =>
    fields(
      engine().units.f64.toPhysical(
        pos.flat().length / 3,
        length,
        mass,
        time,
        pos.flat(),
        vel.flat(),
      ),
    ),
  );
}
/** Convert positions and velocities from caller units to system units.
 * @customfunction FROM_PHYSICAL
 * @param length Finite positive length unit in L.
 * @param mass Finite positive mass unit in M.
 * @param time Finite positive time unit in t.
 * @param pos Finite positions in L; three components per body.
 * @param vel Finite velocities in L/t, matching pos.
 * @returns One row: pos, then vel, in system units. */
export function from_physical(length: number, mass: number, time: number, pos: R, vel: R): R {
  return call(() =>
    fields(
      engine().units.f64.fromPhysical(
        pos.flat().length / 3,
        length,
        mass,
        time,
        pos.flat(),
        vel.flat(),
      ),
    ),
  );
}
/** Hybrid integrator with a changeover weight; body 0 is the central body.
 * @customfunction HYBRID_C99
 * @param mu Nonempty finite positive G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body.
 * @param vel Finite velocities in L/t; three components per body.
 * @param r_crit Finite positive changeover radius in L, one per body.
 * @param dt Finite step size in t.
 * @param steps Dimensionless whole count in [0, 4294967295].
 * @param substeps Dimensionless whole count of close-encounter substeps, at least one.
 * @returns One row: pos (L), then vel (L/t), in body and component order. */
export function hybrid_c99(
  mu: R,
  pos: R,
  vel: R,
  r_crit: R,
  dt: number,
  steps: number,
  substeps: number,
): R {
  return call(() => {
    const n = mu.flat().length;
    const run = engine().hybrid.f64.c99;
    return fields(
      run(n, dt, stepsChecked(steps), substeps, mu.flat(), pos.flat(), vel.flat(), r_crit.flat()),
    );
  });
}
/** Hybrid integrator with nested changeover levels; body 0 is the central body.
 * @customfunction HYBRID_DLL98
 * @param mu Nonempty finite positive G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body.
 * @param vel Finite velocities in L/t; three components per body.
 * @param r_crit Finite positive changeover radius in L, one per body.
 * @param dt Finite step size in t.
 * @param steps Dimensionless whole count in [0, 4294967295].
 * @param levels Dimensionless whole count of levels in [0, 255].
 * @param substeps Dimensionless whole count of substeps in [0, 255].
 * @param ratio Finite dimensionless radius ratio between levels.
 * @returns One row: pos (L), then vel (L/t), in body and component order. */
export function hybrid_dll98(
  mu: R,
  pos: R,
  vel: R,
  r_crit: R,
  dt: number,
  steps: number,
  levels: number,
  substeps: number,
  ratio: number,
): R {
  return call(() => {
    const n = mu.flat().length;
    const run = engine().hybrid.f64.dll98;
    const inputs = [mu.flat(), pos.flat(), vel.flat(), r_crit.flat()] as const;
    return fields(run(n, dt, stepsChecked(steps), levels, substeps, ratio, ...inputs));
  });
}
/** Shortest positive-mass pair free-fall time.
 * @customfunction MIN_FREE_FALL_TIME
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @returns t. */
export const min_free_fall_time = (mu: R, pos: R): number =>
  call(() => engine().f64.minFreeFallTime(mu.flat().length, mu.flat(), pos.flat()));
/** Shortest pair crossing time with nonzero relative speed.
 * @customfunction MIN_CROSSING_TIME
 * @param pos Nonempty finite positions in L; three components per body.
 * @param vel Finite velocities in L/t; three components per body, matching pos.
 * @returns t. */
export const min_crossing_time = (pos: R, vel: R): number =>
  call(() => engine().f64.minCrossingTime(pos.flat().length / 3, pos.flat(), vel.flat()));
/** Hill radius at periapsis.
 * @customfunction HILL_RADIUS
 * @param a Finite positive semimajor axis in L.
 * @param e Finite dimensionless eccentricity in [0, 1).
 * @param mu_body Finite nonnegative G times mass in L^3/t^2.
 * @param mu_central Finite positive G times mass in L^3/t^2.
 * @returns L. */
export const hill_radius = (a: number, e: number, mu_body: number, mu_central: number): number =>
  call(() => engine().f64.hillRadius(a, e, mu_body, mu_central));
/** Ratio of twice kinetic energy to potential magnitude.
 * @customfunction VIRIAL_RATIO
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching mu.
 * @param softening Finite nonnegative Plummer length in L.
 * @returns dimensionless units. */
export const virial_ratio = (mu: R, pos: R, vel: R, softening: number): number =>
  call(() =>
    engine().f64.virialRatio(mu.flat().length, softening, mu.flat(), pos.flat(), vel.flat()),
  );
/** Signed isolated two-body semimajor axis.
 * @customfunction PAIR_SEMI_MAJOR_AXIS
 * @param mu_pair Finite positive total G times mass in L^3/t^2.
 * @param dr Three finite relative position components in L; nonzero.
 * @param dv Three finite relative velocity components in L/t.
 * @returns L. */
export const pair_semi_major_axis = (mu_pair: number, dr: R, dv: R): number =>
  call(() => engine().f64.pairSemiMajorAxis(mu_pair, dr.flat(), dv.flat()));
/** Isolated two-body eccentricity.
 * @customfunction PAIR_ECCENTRICITY
 * @param mu_pair Finite positive total G times mass in L^3/t^2.
 * @param dr Three finite relative position components in L; nonzero.
 * @param dv Three finite relative velocity components in L/t.
 * @returns dimensionless units. */
export const pair_eccentricity = (mu_pair: number, dr: R, dv: R): number =>
  call(() => engine().f64.pairEccentricity(mu_pair, dr.flat(), dv.flat()));
/** Shortest bound positive-mass pair period.
 * @customfunction MIN_PAIR_PERIOD
 * @param mu Nonempty finite nonnegative G times masses in L^3/t^2.
 * @param pos Finite positions in L; three components per body, matching mu.
 * @param vel Finite velocities in L/t; three components per body, matching pos.
 * @returns t. */
export const min_pair_period = (mu: R, pos: R, vel: R): number =>
  call(() => engine().f64.minPairPeriod(mu.flat().length, mu.flat(), pos.flat(), vel.flat()));

// One row of an uncertain call: value, std_dev, note.
type Row = (number | string)[][];
interface Measured {
  readonly value: number;
  readonly stdDev: number;
}
interface Outcome extends Measured {
  readonly warnings: readonly string[];
}
const measured = (values: readonly number[], devs: readonly number[]): Measured[] =>
  values.map((value, i) => ({ value, stdDev: devs[i] ?? 0 }));
const row = (result: Outcome): Row => [[result.value, result.stdDev, result.warnings.join("; ")]];
/** Changeover weight with standard deviations.
 * @customfunction CHANGEOVER_WEIGHT_U
 * @param r Finite separation in L, at least zero.
 * @param r_crit Finite critical radius in L, greater than zero.
 * @param u_r Standard deviation of r in L; an empty cell is 0.
 * @param u_r_crit Standard deviation of r_crit in L; an empty cell is 0.
 * @returns One row: weight, std_dev, note (empty or near_limit). */
export function changeover_weight_u(r: number, r_crit: number, u_r: number, u_r_crit: number): Row {
  const [x, y] = measured([r, r_crit], [u_r, u_r_crit]) as [Measured, Measured];
  return call(() => row(engine().f64.changeoverWeight(x, y)));
}
/** Radial derivative of the changeover weight with standard deviations.
 * @customfunction CHANGEOVER_WEIGHT_DERIVATIVE_U
 * @param r Finite separation in L, at least zero.
 * @param r_crit Finite critical radius in L, greater than zero.
 * @param u_r Standard deviation of r in L; an empty cell is 0.
 * @param u_r_crit Standard deviation of r_crit in L; an empty cell is 0.
 * @returns One row: slope in 1/L, std_dev, note (empty or near_limit). */
export function changeover_weight_derivative_u(
  r: number,
  r_crit: number,
  u_r: number,
  u_r_crit: number,
): Row {
  const [x, y] = measured([r, r_crit], [u_r, u_r_crit]) as [Measured, Measured];
  return call(() => row(engine().f64.changeoverWeightDerivative(x, y)));
}
/** Mutual Hill radius with standard deviations.
 * @customfunction MUTUAL_HILL_RADIUS_U
 * @param a1 Finite positive semimajor axis in L.
 * @param a2 Finite positive semimajor axis in L.
 * @param mu1 Finite nonnegative G times mass in L^3/t^2.
 * @param mu2 Finite nonnegative G times mass in L^3/t^2.
 * @param mu_central Finite positive G times mass in L^3/t^2.
 * @param u_a1 Standard deviation of a1 in L; an empty cell is 0.
 * @param u_a2 Standard deviation of a2 in L; an empty cell is 0.
 * @param u_mu1 Standard deviation of mu1 in L^3/t^2; an empty cell is 0.
 * @param u_mu2 Standard deviation of mu2 in L^3/t^2; an empty cell is 0.
 * @param u_mu_central Standard deviation of mu_central in L^3/t^2; an empty cell is 0.
 * @returns One row: radius in L, std_dev in L, note (empty or near_limit). */
export function mutual_hill_radius_u(
  a1: number,
  a2: number,
  mu1: number,
  mu2: number,
  mu_central: number,
  u_a1: number,
  u_a2: number,
  u_mu1: number,
  u_mu2: number,
  u_mu_central: number,
): Row {
  const m = measured([a1, a2, mu1, mu2, mu_central], [u_a1, u_a2, u_mu1, u_mu2, u_mu_central]);
  return call(() =>
    row(
      engine().f64.mutualHillRadius(...(m as [Measured, Measured, Measured, Measured, Measured])),
    ),
  );
}
/** Hill radius at periapsis with standard deviations.
 * @customfunction HILL_RADIUS_U
 * @param a Finite positive semimajor axis in L.
 * @param e Finite dimensionless eccentricity in [0, 1).
 * @param mu_body Finite nonnegative G times mass in L^3/t^2.
 * @param mu_central Finite positive G times mass in L^3/t^2.
 * @param u_a Standard deviation of a in L; an empty cell is 0.
 * @param u_e Standard deviation of e; an empty cell is 0.
 * @param u_mu_body Standard deviation of mu_body in L^3/t^2; an empty cell is 0.
 * @param u_mu_central Standard deviation of mu_central in L^3/t^2; an empty cell is 0.
 * @returns One row: radius in L, std_dev in L, note (empty or near_limit). */
export function hill_radius_u(
  a: number,
  e: number,
  mu_body: number,
  mu_central: number,
  u_a: number,
  u_e: number,
  u_mu_body: number,
  u_mu_central: number,
): Row {
  const m = measured([a, e, mu_body, mu_central], [u_a, u_e, u_mu_body, u_mu_central]);
  return call(() =>
    row(engine().f64.hillRadius(...(m as [Measured, Measured, Measured, Measured]))),
  );
}

/** Construct Henon units from mass, virial radius and G.
 * @customfunction HENON_UNITS_HM86
 * @param total_mass Finite positive mass in M.
 * @param virial_radius Finite positive radius in L.
 * @param g Finite positive gravitational constant in L^3/(M t^2).
 * @returns One row: length (L), mass (M), time (t). */
export function henon_units_hm86(total_mass: number, virial_radius: number, g: number): R {
  return call(() => {
    const u = engine().units.f64.henon(total_mass, virial_radius, g);
    return [[u.length, u.mass, u.time]];
  });
}
