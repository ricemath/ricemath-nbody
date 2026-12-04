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
