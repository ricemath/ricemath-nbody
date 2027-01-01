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
  /** Native accelerations_f32. */
  accelerationsF32(n: number, softening: number, mu: Values, pos: Values): Vector;
  /** Native accelerations_ratio and accelerations_i64 use this bigint form. */
  accelerationsRatio(n: number, softening: ExactInput, mu: RatioValues, pos: RatioValues): Vector;
  /** Native energy_f32. */
  energyF32(n: number, softening: number, mu: Values, pos: Values, vel: Values): number;
  /** Native energy_ratio and energy_i64 use this bigint form. */
  energyRatio(n: number, softening: ExactInput, mu: RatioValues, pos: RatioValues, vel: RatioValues): number;
  /** Native momentum_f32. */
  momentumF32(n: number, mu: Values, vel: Values): Vector;
  /** Native momentum_ratio and momentum_i64 use this bigint form. */
  momentumRatio(n: number, mu: RatioValues, vel: RatioValues): Vector;
  /** Native angular_momentum_f32. */
  angularMomentumF32(n: number, mu: Values, pos: Values, vel: Values): Vector;
  /** Native angular_momentum_ratio and angular_momentum_i64 use this bigint form. */
  angularMomentumRatio(n: number, mu: RatioValues, pos: RatioValues, vel: RatioValues): Vector;
  /** Native center_of_mass_f32. */
  centerOfMassF32(n: number, mu: Values, pos: Values, vel: Values): State;
  /** Native center_of_mass_ratio and center_of_mass_i64 use this bigint form. */
  centerOfMassRatio(n: number, mu: RatioValues, pos: RatioValues, vel: RatioValues): State;
  /** Native to_center_of_mass_frame_f32. */
  toCenterOfMassFrameF32(n: number, mu: Values, pos: Values, vel: Values): State;
  /** Native to_center_of_mass_frame_ratio and to_center_of_mass_frame_i64 use this bigint form. */
  toCenterOfMassFrameRatio(n: number, mu: RatioValues, pos: RatioValues, vel: RatioValues): State;
  /** Native min_free_fall_time_f32. */
  minFreeFallTimeF32(n: number, mu: Values, pos: Values): number;
  /** Native min_free_fall_time_ratio and min_free_fall_time_i64 use this bigint form. */
  minFreeFallTimeRatio(n: number, mu: RatioValues, pos: RatioValues): number;
  /** Native min_crossing_time_f32. */
  minCrossingTimeF32(n: number, pos: Values, vel: Values): number;
  /** Native hill_radius_f32. */
  hillRadiusF32(a: number, e: number, mu_body: number, mu_central: number): number;
  /** Native hill_radius_ratio and hill_radius_i64 use this bigint form. */
  hillRadiusRatio(a: ExactInput, e: ExactInput, mu_body: ExactInput, mu_central: ExactInput): number;
  /** Native virial_ratio_f32. */
  virialRatioF32(n: number, softening: number, mu: Values, pos: Values, vel: Values): number;
  /** Native virial_ratio_ratio and virial_ratio_i64 use this bigint form. */
  virialRatioRatio(n: number, softening: ExactInput, mu: RatioValues, pos: RatioValues, vel: RatioValues): number;
  /** Native leapfrog_kdk_f32. */
  leapfrogKdkF32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  /** Native leapfrog_kdk_ratio and leapfrog_kdk_i64 use this bigint form. */
  leapfrogKdkRatio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  /** Native leapfrog_dkd_f32. */
  leapfrogDkdF32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  /** Native leapfrog_dkd_ratio and leapfrog_dkd_i64 use this bigint form. */
  leapfrogDkdRatio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  /** Native yoshida4_f32. */
  yoshida4F32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  /** Native yoshida4_ratio and yoshida4_i64 use this bigint form. */
  yoshida4Ratio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  /** Native triple_jump6_f32. */
  tripleJump6F32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  /** Native triple_jump6_ratio and triple_jump6_i64 use this bigint form. */
  tripleJump6Ratio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  /** Native yoshida6_f32. */
  yoshida6F32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  /** Native yoshida6_ratio and yoshida6_i64 use this bigint form. */
  yoshida6Ratio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  /** Native triple_jump8_f32. */
  tripleJump8F32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  /** Native triple_jump8_ratio and triple_jump8_i64 use this bigint form. */
  tripleJump8Ratio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  /** Native to_jacobi_f32. */
  toJacobiF32(n: number, mu: Values, pos: Values, vel: Values): JacobiResult;
  /** Native to_jacobi_ratio and to_jacobi_i64 use this bigint form. */
  toJacobiRatio(n: number, mu: RatioValues, pos: RatioValues, vel: RatioValues): JacobiResult;
  /** Native from_jacobi_f32. */
  fromJacobiF32(n: number, mu: Values, pos: Values, vel: Values): JacobiResult;
  /** Native from_jacobi_ratio and from_jacobi_i64 use this bigint form. */
  fromJacobiRatio(n: number, mu: RatioValues, pos: RatioValues, vel: RatioValues): JacobiResult;
  /** Native closest_pair_f32. */
  closestPairF32(n: number, pos: Values): ClosestPair;
  /** Native linear_closest_approach_f32. */
  linearClosestApproachF32(r1: Values, v1: Values, r2: Values, v2: Values, dt: number): ClosestApproach;
  /** Native linear_closest_approach_ratio and linear_closest_approach_i64 use this bigint form. */
  linearClosestApproachRatio(r1: RatioValues, v1: RatioValues, r2: RatioValues, v2: RatioValues, dt: ExactInput): ClosestApproach;
  /** Native kick_f32. */
  kickF32(n: number, h: number, vel: Values, acc: Values): Vector;
  /** Native drift_f32. */
  driftF32(n: number, h: number, pos: Values, vel: Values): Vector;
  /** Native add_f32. */
  addF32(a: Values, b: Values): Vector;
  /** Native sub_f32. */
  subF32(a: Values, b: Values): Vector;
  /** Native scale_f32. */
  scaleF32(s: number, a: Values): Vector;
  /** Native scale_ratio and scale_i64 use this bigint form. */
  scaleRatio(s: ExactInput, a: RatioValues): Vector;
  /** Native dot_f32. */
  dotF32(a: Values, b: Values): number;
  /** Native cross_f32. */
  crossF32(a: Values, b: Values): Vector;
  /** Native norm_f32. */
  normF32(a: Values): number;
  /** Native linear_collision_time_f32. */
  linearCollisionTimeF32(r1: Values, v1: Values, r2: Values, v2: Values, radius_sum: number, dt: number): number | null;
  /** Native linear_collision_time_ratio and linear_collision_time_i64 use this bigint form. */
  linearCollisionTimeRatio(r1: RatioValues, v1: RatioValues, r2: RatioValues, v2: RatioValues, radius_sum: ExactInput, dt: ExactInput): number | null;
  /** Native merge_pair_f32. */
  mergePairF32(mu1: number, r1: Values, v1: Values, mu2: number, r2: Values, v2: Values): MergeResult;
  /** Native merge_pair_ratio and merge_pair_i64 use this bigint form. */
  mergePairRatio(mu1: ExactInput, r1: RatioValues, v1: RatioValues, mu2: ExactInput, r2: RatioValues, v2: RatioValues): MergeResult;
  /** Native changeover_weight_f32. */
  changeoverWeightF32(r: number, r_crit: number): number;
  /** Native changeover_weight_ratio and changeover_weight_i64 use this bigint form. */
  changeoverWeightRatio(r: ExactInput, r_crit: ExactInput): number;
  /** Native changeover_weight_derivative_f32. */
  changeoverWeightDerivativeF32(r: number, r_crit: number): number;
  /** Native changeover_weight_derivative_ratio and changeover_weight_derivative_i64 use this bigint form. */
  changeoverWeightDerivativeRatio(r: ExactInput, r_crit: ExactInput): number;
  /** Native mutual_hill_radius_f32. */
  mutualHillRadiusF32(a1: number, a2: number, mu1: number, mu2: number, mu_central: number): number;
  /** Native mutual_hill_radius_ratio and mutual_hill_radius_i64 use this bigint form. */
  mutualHillRadiusRatio(a1: ExactInput, a2: ExactInput, mu1: ExactInput, mu2: ExactInput, mu_central: ExactInput): number;
  /** Native suzuki4_f32. */
  suzuki4F32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  /** Native suzuki4_ratio and suzuki4_i64 use this bigint form. */
  suzuki4Ratio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  /** Native suzuki6_f32. */
  suzuki6F32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;
  /** Native suzuki6_ratio and suzuki6_i64 use this bigint form. */
  suzuki6Ratio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues): StepResult;
  /** Native moment_of_inertia_f32. */
  momentOfInertiaF32(n: number, mu: Values, pos: Values): number;
  /** Native moment_of_inertia_ratio and moment_of_inertia_i64 use this bigint form. */
  momentOfInertiaRatio(n: number, mu: RatioValues, pos: RatioValues): number;
  /** Native moment_of_inertia_rate_f32. */
  momentOfInertiaRateF32(n: number, mu: Values, pos: Values, vel: Values): number;
  /** Native moment_of_inertia_rate_ratio and moment_of_inertia_rate_i64 use this bigint form. */
  momentOfInertiaRateRatio(n: number, mu: RatioValues, pos: RatioValues, vel: RatioValues): number;
  /** Native inertia_tensor_f32. */
  inertiaTensorF32(n: number, mu: Values, pos: Values): Vector;
  /** Native inertia_tensor_ratio and inertia_tensor_i64 use this bigint form. */
  inertiaTensorRatio(n: number, mu: RatioValues, pos: RatioValues): Vector;
  /** Native kepler_drift_f32. */
  keplerDriftF32(gm: number, dt: number, pos: Values, vel: Values): State;
  /** Native kepler_drift_ratio and kepler_drift_i64 use this bigint form. */
  keplerDriftRatio(gm: ExactInput, dt: ExactInput, pos: RatioValues, vel: RatioValues): State;
  /** Native wisdom_holman_f32. */
  wisdomHolmanF32(n: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values, jpos: Values, jvel: Values): WisdomHolmanResult;
  /** Native wisdom_holman_ratio and wisdom_holman_i64 use this bigint form. */
  wisdomHolmanRatio(n: number, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues, jpos: RatioValues, jvel: RatioValues): WisdomHolmanResult;
  /** Native leapfrog_kdk_compensated_f32. */
  leapfrogKdkCompensatedF32(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values, pos_c: Values, vel_c: Values): CompensatedResult;
  /** Native leapfrog_kdk_compensated_ratio and leapfrog_kdk_compensated_i64 use this bigint form. */
  leapfrogKdkCompensatedRatio(n: number, softening: ExactInput, dt: ExactInput, steps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, acc: RatioValues, pos_c: RatioValues, vel_c: RatioValues): CompensatedResult;
  /** Native pair_semi_major_axis_f32. */
  pairSemiMajorAxisF32(mu_pair: number, dr: Values, dv: Values): number;
  /** Native pair_semi_major_axis_ratio and pair_semi_major_axis_i64 use this bigint form. */
  pairSemiMajorAxisRatio(mu_pair: ExactInput, dr: RatioValues, dv: RatioValues): number;
  /** Native pair_eccentricity_f32. */
  pairEccentricityF32(mu_pair: number, dr: Values, dv: Values): number;
  /** Native pair_eccentricity_ratio and pair_eccentricity_i64 use this bigint form. */
  pairEccentricityRatio(mu_pair: ExactInput, dr: RatioValues, dv: RatioValues): number;
  /** Native min_pair_period_f32. */
  minPairPeriodF32(n: number, mu: Values, pos: Values, vel: Values): number;
  /** Native min_pair_period_ratio and min_pair_period_i64 use this bigint form. */
  minPairPeriodRatio(n: number, mu: RatioValues, pos: RatioValues, vel: RatioValues): number;
}
export interface HybridFunctionsNumberForms {
  /** Native hybrid_c99_f32. */
  c99F32(n: number, dt: number, steps: number, substeps: number, mu: Values, pos: Values, vel: Values, rCrit: Values): HybridResult;
  /** Native hybrid_c99_ratio and hybrid_c99_i64 use this bigint form. */
  c99Ratio(n: number, dt: ExactInput, steps: number, substeps: number, mu: RatioValues, pos: RatioValues, vel: RatioValues, rCrit: RatioValues): HybridResult;
  /** Native hybrid_dll98_f32. */
  dll98F32(n: number, dt: number, steps: number, levels: number, substeps: number, ratio: number, mu: Values, pos: Values, vel: Values, rCrit: Values): HybridResult;
  /** Native hybrid_dll98_ratio and hybrid_dll98_i64 use this bigint form. */
  dll98Ratio(n: number, dt: ExactInput, steps: number, levels: number, substeps: number, ratio: ExactInput, mu: RatioValues, pos: RatioValues, vel: RatioValues, rCrit: RatioValues): HybridResult;
}
export interface TreeFunctionsNumberForms {
  /** Native accelerations_tree_bh86_f32. */
  accelerationsBarnesHutF32(n: number, softening: number, theta: number, mu: Values, pos: Values): readonly number[];
  /** Native accelerations_tree_bh86_ratio and accelerations_tree_bh86_i64 use this bigint form. */
  accelerationsBarnesHutRatio(n: number, softening: ExactInput, theta: ExactInput, mu: RatioValues, pos: RatioValues): readonly number[];
  /** Native accelerations_tiled_nhp07_f32. */
  accelerationsTiledF32(n: number, softening: number, tile: number, mu: Values, pos: Values): readonly number[];
  /** Native accelerations_tiled_nhp07_ratio and accelerations_tiled_nhp07_i64 use this bigint form. */
  accelerationsTiledRatio(n: number, softening: ExactInput, tile: number, mu: RatioValues, pos: RatioValues): readonly number[];
}
export interface UnitFunctionsNumberForms {
  /** Native henon_units_hm86_f32. */
  henonF32(totalMass: number, virialRadius: number, g: number): UnitSystemResult;
  /** Native henon_units_hm86_ratio and henon_units_hm86_i64 use this bigint form. */
  henonRatio(totalMass: ExactInput, virialRadius: ExactInput, g: ExactInput): UnitSystemResult;
  /** Native to_henon_hm86_f32. */
  toHenonF32(n: number, mu: Values, pos: Values, vel: Values): Readonly<UnitSystemResult & { mu: readonly number[]; pos: readonly number[]; vel: readonly number[] }>;
}
// END NUMBER FORMS
