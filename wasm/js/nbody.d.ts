// @generated number forms by tools/gen_wasm_number_forms.py; edit plain members only.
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
export interface Functions extends FunctionsNumberForms {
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
export interface HybridFunctions extends HybridFunctionsNumberForms {
  c99(n: number, dt: number, steps: number, substeps: number, mu: Values, pos: Values, vel: Values, rCrit: Values): HybridResult;
  dll98(n: number, dt: number, steps: number, levels: number, substeps: number, ratio: number, mu: Values, pos: Values, vel: Values, rCrit: Values): HybridResult;
}
export interface TreeFunctions extends TreeFunctionsNumberForms {
  accelerationsBarnesHut(n: number, softening: number, theta: number, mu: Values, pos: Values): readonly number[];
  accelerationsTiled(n: number, softening: number, tile: number, mu: Values, pos: Values): readonly number[];
}
export type UnitSystemResult = Readonly<{ length: number; mass: number; time: number }>;
export interface UnitFunctions extends UnitFunctionsNumberForms {
  henon(totalMass: number, virialRadius: number, g: number): UnitSystemResult;
  henon(totalMass: MaybeMeasured, virialRadius: MaybeMeasured, g: MaybeMeasured): UncertainUnitResult;
  toHenon(n: number, mu: Values, pos: Values, vel: Values): Readonly<UnitSystemResult & { mu: readonly number[]; pos: readonly number[]; vel: readonly number[] }>;
  toPhysical(n: number, length: number, mass: number, time: number, pos: Values, vel: Values): HybridResult;
  fromPhysical(n: number, length: number, mass: number, time: number, pos: Values, vel: Values): HybridResult;
}
export type HybridResult = Readonly<{ pos: readonly number[]; vel: readonly number[] }>;
/** With no argument, loads the nbody.wasm file packaged next to nbody.js. */
export declare function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Nbody>;

// BEGIN NUMBER FORMS
export type Ratio = Readonly<{ num: bigint; den: bigint }>;
export type ExactInput = bigint | Ratio;
export type RatioValues = readonly ExactInput[];
export interface FunctionsNumberForms {
  accelerationsF32(n: number, softening: number, mu: Values, pos: Values): Vector;
  accelerationsRatio(n: number, softening: ExactInput, mu: RatioValues, pos: RatioValues): Vector;
  energyF32(n: number, softening: number, mu: Values, pos: Values, vel: Values): number;
  energyRatio(n: number, softening: ExactInput, mu: RatioValues, pos: RatioValues, vel: RatioValues): number;
  momentumF32(n: number, mu: Values, vel: Values): Vector;
  momentumRatio(n: number, mu: RatioValues, vel: RatioValues): Vector;
  angularMomentumF32(n: number, mu: Values, pos: Values, vel: Values): Vector;
  angularMomentumRatio(n: number, mu: RatioValues, pos: RatioValues, vel: RatioValues): Vector;
  centerOfMassF32(n: number, mu: Values, pos: Values, vel: Values): State;
  centerOfMassRatio(n: number, mu: RatioValues, pos: RatioValues, vel: RatioValues): State;
  toCenterOfMassFrameF32(n: number, mu: Values, pos: Values, vel: Values): State;
  toCenterOfMassFrameRatio(n: number, mu: RatioValues, pos: RatioValues, vel: RatioValues): State;
  minFreeFallTimeF32(n: number, mu: Values, pos: Values): number;
  minFreeFallTimeRatio(n: number, mu: RatioValues, pos: RatioValues): number;
  minCrossingTimeF32(n: number, pos: Values, vel: Values): number;
  hillRadiusF32(a: number, e: number, mu_body: number, mu_central: number): number;
  hillRadiusRatio(a: ExactInput, e: ExactInput, mu_body: ExactInput, mu_central: ExactInput): number;
  virialRatioF32(n: number, softening: number, mu: Values, pos: Values, vel: Values): number;
  virialRatioRatio(n: number, softening: ExactInput, mu: RatioValues, pos: RatioValues, vel: RatioValues): number;
  leapfrogKdkF32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  leapfrogKdkRatio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  leapfrogDkdF32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  leapfrogDkdRatio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  yoshida4F32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  yoshida4Ratio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  tripleJump6F32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  tripleJump6Ratio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  yoshida6F32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  yoshida6Ratio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  tripleJump8F32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  tripleJump8Ratio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  toJacobiF32(n: number, mu: Values, pos: Values, vel: Values): JacobiResult;
  toJacobiRatio(n: number, mu: RatioValues, pos: RatioValues, vel: RatioValues): JacobiResult;
  fromJacobiF32(n: number, mu: Values, pos: Values, vel: Values): JacobiResult;
  fromJacobiRatio(n: number, mu: RatioValues, pos: RatioValues, vel: RatioValues): JacobiResult;
  closestPairF32(n: number, pos: Values): ClosestPair;
  linearClosestApproachF32(r1: Values, v1: Values, r2: Values, v2: Values, dt: number): ClosestApproach;
  linearClosestApproachRatio(r1: RatioValues, v1: RatioValues, r2: RatioValues, v2: RatioValues, dt: ExactInput): ClosestApproach;
  kickF32(n: number, h: number, vel: Values, acc: Values): Vector;
  driftF32(n: number, h: number, pos: Values, vel: Values): Vector;
  addF32(a: Values, b: Values): Vector;
  subF32(a: Values, b: Values): Vector;
  scaleF32(s: number, a: Values): Vector;
  scaleRatio(s: ExactInput, a: RatioValues): Vector;
  dotF32(a: Values, b: Values): number;
  crossF32(a: Values, b: Values): Vector;
  normF32(a: Values): number;
  linearCollisionTimeF32(r1: Values, v1: Values, r2: Values, v2: Values, radius_sum: number, dt: number): number | null;
  linearCollisionTimeRatio(r1: RatioValues, v1: RatioValues, r2: RatioValues, v2: RatioValues, radius_sum: ExactInput, dt: ExactInput): number | null;
  mergePairF32(mu1: number, r1: Values, v1: Values, mu2: number, r2: Values, v2: Values): MergeResult;
  mergePairRatio(mu1: ExactInput, r1: RatioValues, v1: RatioValues, mu2: ExactInput, r2: RatioValues, v2: RatioValues): MergeResult;
  changeoverWeightF32(r: number, r_crit: number): number;
  changeoverWeightRatio(r: ExactInput, r_crit: ExactInput): number;
  changeoverWeightDerivativeF32(r: number, r_crit: number): number;
  changeoverWeightDerivativeRatio(r: ExactInput, r_crit: ExactInput): number;
  mutualHillRadiusF32(a1: number, a2: number, mu1: number, mu2: number, mu_central: number): number;
  mutualHillRadiusRatio(a1: ExactInput, a2: ExactInput, mu1: ExactInput, mu2: ExactInput, mu_central: ExactInput): number;
  suzuki4F32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  suzuki4Ratio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  suzuki6F32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  suzuki6Ratio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  momentOfInertiaF32(n: number, mu: Values, pos: Values): number;
  momentOfInertiaRatio(n: number, mu: RatioValues, pos: RatioValues): number;
  momentOfInertiaRateF32(n: number, mu: Values, pos: Values, vel: Values): number;
  momentOfInertiaRateRatio(n: number, mu: RatioValues, pos: RatioValues, vel: RatioValues): number;
  inertiaTensorF32(n: number, mu: Values, pos: Values): Vector;
  inertiaTensorRatio(n: number, mu: RatioValues, pos: RatioValues): Vector;
  keplerDriftF32(gm: number, dt: number, pos: Values, vel: Values): State;
  keplerDriftRatio(gm: ExactInput, dt: ExactInput, pos: RatioValues, vel: RatioValues): State;
  wisdomHolmanF32(n: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values, jpos: Values, jvel: Values): WisdomHolmanResult;
  wisdomHolmanRatio(n: number, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues, jpos: RatioValues, jvel: RatioValues): WisdomHolmanResult;
  leapfrogKdkCompensatedF32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values, pos_c: Values, vel_c: Values): CompensatedResult;
  leapfrogKdkCompensatedRatio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues, pos_c: RatioValues, vel_c: RatioValues): CompensatedResult;
  pairSemiMajorAxisF32(mu_pair: number, dr: Values, dv: Values): number;
  pairSemiMajorAxisRatio(mu_pair: ExactInput, dr: RatioValues, dv: RatioValues): number;
  pairEccentricityF32(mu_pair: number, dr: Values, dv: Values): number;
  pairEccentricityRatio(mu_pair: ExactInput, dr: RatioValues, dv: RatioValues): number;
  minPairPeriodF32(n: number, mu: Values, pos: Values, vel: Values): number;
  minPairPeriodRatio(n: number, mu: RatioValues, pos: RatioValues, vel: RatioValues): number;
}
export interface HybridFunctionsNumberForms {
  c99F32(n: number, dt: number, steps: number, substeps: number, mu: Values, pos: Values, vel: Values, rCrit: Values): HybridResult;
  c99Ratio(n: number, dt: ExactInput, steps: number, substeps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, rCrit: RatioValues): HybridResult;
  dll98F32(n: number, dt: number, steps: number, levels: number, substeps: number, ratio: number, mu: Values, pos: Values, vel: Values, rCrit: Values): HybridResult;
  dll98Ratio(n: number, dt: ExactInput, steps: number, levels: number, substeps: number, ratio: ExactInput, mu: RatioValues, pos: RatioValues, vel: RatioValues, rCrit: RatioValues): HybridResult;
}
export interface TreeFunctionsNumberForms {
  accelerationsBarnesHutF32(n: number, softening: number, theta: number, mu: Values, pos: Values): readonly number[];
  accelerationsBarnesHutRatio(n: number, softening: ExactInput, theta: ExactInput, mu: RatioValues, pos: RatioValues): readonly number[];
  accelerationsTiledF32(n: number, softening: number, tile: number, mu: Values, pos: Values): readonly number[];
  accelerationsTiledRatio(n: number, softening: ExactInput, tile: number, mu: RatioValues, pos: RatioValues): readonly number[];
}
export interface UnitFunctionsNumberForms {
  henonF32(totalMass: number, virialRadius: number, g: number): UnitSystemResult;
  henonRatio(totalMass: ExactInput, virialRadius: ExactInput, g: ExactInput): UnitSystemResult;
  toHenonF32(n: number, mu: Values, pos: Values, vel: Values): Readonly<UnitSystemResult & { mu: readonly number[]; pos: readonly number[]; vel: readonly number[] }>;
}
// END NUMBER FORMS
