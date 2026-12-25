/** Flat arrays use body order, then x, y, z order. Inputs are copied. */
export type Values = readonly number[] | Float32Array | Float64Array;
export type Vector = readonly number[];
export type State = Readonly<{pos: Vector; vel: Vector}>;
export type StepResult = Readonly<{pos: Vector; vel: Vector; acc: Vector}>;
export type JacobiResult = Readonly<{out_pos: Vector; out_vel: Vector}>;
export type ClosestPair = Readonly<{i: number; j: number; distance: number}>;
export type ClosestApproach = Readonly<{time: number; distance: number}>;
export type MergeResult = Readonly<{mu: number; pos: Vector; vel: Vector}>;
export type WisdomHolmanResult = StepResult & Readonly<{jpos: Vector; jvel: Vector}>;
export type CompensatedResult = StepResult & Readonly<{pos_c: Vector; vel_c: Vector}>;
/** One measured number: the value and its standard deviation (in the unit of the value). */
export type Measured = Readonly<{ value: number; stdDev: number }>;
/** A plain number (an exact input) or a measured number. */
export type MaybeMeasured = number | Measured;
/** Result of an uncertain call. `warnings` has `near_limit: <input>`; `unavailable` maps an output name to its reason. */
export type UncertainResult = Readonly<{
  value: number; stdDev: number; gradient: readonly number[];
  warnings: readonly string[];
}>;
export type UncertainUnitResult = Readonly<{
  length: Readonly<{ value: number; stdDev: number; gradient: readonly number[] }> | null;
  mass: Readonly<{ value: number; stdDev: number; gradient: readonly number[] }> | null;
  time: Readonly<{ value: number; stdDev: number; gradient: readonly number[] }> | null;
  warnings: readonly string[];
  unavailable?: Readonly<Record<string, string>>;
}>;
export declare const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3;
  PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100;
}>;
export declare class NbodyError extends Error {
  status: number;
  code: string;
  input: string;
  reason: string;
  constructor(status: number, code: string, input: string, reason: string);
}
/** Arguments follow the slot order documented in docs/wasm.md. */
export interface Functions {
  call(name: string, args: Values): number[];
  accelerations(n: number, softening: number, mu: Values, pos: Values): Vector;
  energy(n: number, softening: number, mu: Values, pos: Values, vel: Values): number;
  momentum(n: number, mu: Values, vel: Values): Vector;
  angularMomentum(n: number, mu: Values, pos: Values, vel: Values): Vector;
  centerOfMass(n: number, mu: Values, pos: Values, vel: Values): State;
  toCenterOfMassFrame(n: number, mu: Values, pos: Values, vel: Values): State;
  minFreeFallTime(n: number, mu: Values, pos: Values): number;
  minCrossingTime(n: number, pos: Values, vel: Values): number;
  hillRadius(a: number, e: number, mu_body: number, mu_central: number): number;
  hillRadius(a: MaybeMeasured, e: MaybeMeasured, mu_body: MaybeMeasured, mu_central: MaybeMeasured): UncertainResult;
  virialRatio(n: number, softening: number, mu: Values, pos: Values, vel: Values): number;
  leapfrogKdk(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  leapfrogDkd(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  yoshida4(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  tripleJump6(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  yoshida6(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  tripleJump8(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  toJacobi(n: number, mu: Values, pos: Values, vel: Values): JacobiResult;
  fromJacobi(n: number, mu: Values, pos: Values, vel: Values): JacobiResult;
  closestPair(n: number, pos: Values): ClosestPair;
  linearClosestApproach(r1: Values, v1: Values, r2: Values, v2: Values, dt: number): ClosestApproach;
  kick(n: number, h: number, vel: Values, acc: Values): Vector;
  drift(n: number, h: number, pos: Values, vel: Values): Vector;
  add(a: Values, b: Values): Vector;
  sub(a: Values, b: Values): Vector;
  scale(s: number, a: Values): Vector;
  dot(a: Values, b: Values): number;
  cross(a: Values, b: Values): Vector;
  norm(a: Values): number;
  linearCollisionTime(r1: Values, v1: Values, r2: Values, v2: Values, radius_sum: number, dt: number): number | null;
  mergePair(mu1: number, r1: Values, v1: Values, mu2: number, r2: Values, v2: Values): MergeResult;
  changeoverWeight(r: number, r_crit: number): number;
  changeoverWeight(r: MaybeMeasured, r_crit: MaybeMeasured): UncertainResult;
  changeoverWeightDerivative(r: number, r_crit: number): number;
  changeoverWeightDerivative(r: MaybeMeasured, r_crit: MaybeMeasured): UncertainResult;
  mutualHillRadius(a1: number, a2: number, mu1: number, mu2: number, mu_central: number): number;
  mutualHillRadius(a1: MaybeMeasured, a2: MaybeMeasured, mu1: MaybeMeasured, mu2: MaybeMeasured, mu_central: MaybeMeasured): UncertainResult;
  suzuki4(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  suzuki6(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  momentOfInertia(n: number, mu: Values, pos: Values): number;
  momentOfInertiaRate(n: number, mu: Values, pos: Values, vel: Values): number;
  inertiaTensor(n: number, mu: Values, pos: Values): Vector;
  keplerDrift(gm: number, dt: number, pos: Values, vel: Values): State;
  wisdomHolman(n: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values, jpos: Values, jvel: Values): WisdomHolmanResult;
  leapfrogKdkCompensated(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values, pos_c: Values, vel_c: Values): CompensatedResult;
  pairSemiMajorAxis(mu_pair: number, dr: Values, dv: Values): number;
  pairEccentricity(mu_pair: number, dr: Values, dv: Values): number;
  minPairPeriod(n: number, mu: Values, pos: Values, vel: Values): number;
}
export interface ModuleExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory;
  rm_nbody_wasm_args(count: number): number;
  rm_nbody_wasm_call(functionNumber: number): number;
  rm_nbody_wasm_call_f32(functionNumber: number): number;
  rm_nbody_wasm_hybrid(nested: number, single: number): number;
  rm_nbody_wasm_x13(kind: number, single: number): number;
  rm_nbody_wasm_uncertain(kind: number, single: number): number;
  rm_nbody_wasm_unavailable_reason(): number;
  rm_nbody_wasm_result_ptr(): number;
  rm_nbody_wasm_result_len(): number;
  rm_nbody_wasm_error_ptr(): number;
  rm_nbody_wasm_function_count(): number;
  rm_nbody_wasm_function_name(functionNumber: number): number;
  rm_nbody_wasm_status_name(status: number): number;
  rm_nbody_wasm_version(): number;
}
export type Nbody = Readonly<{
  version: string;
  exports: ModuleExports;
  functionNames: readonly string[];
  f64: Readonly<Functions>;
  f32: Readonly<Functions>;
  /** Hybrid encounter-switching integrators; body 0 is the central body. */
  hybrid: Readonly<{ f64: Readonly<HybridFunctions>; f32: Readonly<HybridFunctions> }>;
  /** Tree and tiled force methods. */
  tree: Readonly<{ f64: Readonly<TreeFunctions>; f32: Readonly<TreeFunctions> }>;
  /** N-body (Henon) unit conversion; the caller gives G. */
  units: Readonly<{ f64: Readonly<UnitFunctions>; f32: Readonly<UnitFunctions> }>;
}>;
export interface HybridFunctions {
  c99(n: number, dt: number, steps: number, substeps: number, mu: Values, pos: Values, vel: Values, rCrit: Values): HybridResult;
  dll98(n: number, dt: number, steps: number, levels: number, substeps: number, ratio: number, mu: Values, pos: Values, vel: Values, rCrit: Values): HybridResult;
}
export interface TreeFunctions {
  accelerationsBarnesHut(n: number, softening: number, theta: number, mu: Values, pos: Values): readonly number[];
  accelerationsTiled(n: number, softening: number, tile: number, mu: Values, pos: Values): readonly number[];
}
export type UnitSystemResult = Readonly<{ length: number; mass: number; time: number }>;
export interface UnitFunctions {
  henon(totalMass: number, virialRadius: number, g: number): UnitSystemResult;
  henon(totalMass: MaybeMeasured, virialRadius: MaybeMeasured, g: MaybeMeasured): UncertainUnitResult;
  toHenon(n: number, mu: Values, pos: Values, vel: Values): Readonly<UnitSystemResult & { mu: readonly number[]; pos: readonly number[]; vel: readonly number[] }>;
  toPhysical(n: number, length: number, mass: number, time: number, pos: Values, vel: Values): HybridResult;
  fromPhysical(n: number, length: number, mass: number, time: number, pos: Values, vel: Values): HybridResult;
}
export type HybridResult = Readonly<{ pos: readonly number[]; vel: readonly number[] }>;
/** With no argument, loads the nbody.wasm file packaged next to nbody.js. */
export declare function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Nbody>;
