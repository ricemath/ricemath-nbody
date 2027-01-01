import { load } from "../../wasm/js/nbody.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as f from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (typeof f)[keyof typeof f]): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  KICK: f.kick,
  DRIFT: f.drift,
  ADD: f.add,
  SUB: f.sub,
  SCALE: f.scale,
  DOT: f.dot,
  CROSS: f.cross,
  NORM: f.norm,
  CLOSEST_PAIR: f.closest_pair,
  LINEAR_CLOSEST_APPROACH: f.linear_closest_approach,
  LINEAR_COLLISION_TIME: f.linear_collision_time,
  MERGE_PAIR: f.merge_pair,
  CHANGEOVER_WEIGHT: f.changeover_weight,
  CHANGEOVER_WEIGHT_DERIVATIVE: f.changeover_weight_derivative,
  MUTUAL_HILL_RADIUS: f.mutual_hill_radius,
  ACCELERATIONS: f.accelerations,
  ACCELERATIONS_TILED_NHP07: f.accelerations_tiled_nhp07,
  ACCELERATIONS_TREE_BH86: f.accelerations_tree_bh86,
  HENON_UNITS_HM86: f.henon_units_hm86,
  TO_HENON_HM86: f.to_henon_hm86,
  TO_PHYSICAL: f.to_physical,
  FROM_PHYSICAL: f.from_physical,
  HYBRID_C99: f.hybrid_c99,
  HYBRID_DLL98: f.hybrid_dll98,
  ENERGY: f.energy,
  YOSHIDA4: f.yoshida4,
  YOSHIDA6: f.yoshida6,
  TRIPLE_JUMP6: f.triple_jump6,
  TRIPLE_JUMP8: f.triple_jump8,
  SUZUKI4: f.suzuki4,
  SUZUKI6: f.suzuki6,
  MOMENTUM: f.momentum,
  ANGULAR_MOMENTUM: f.angular_momentum,
  CENTER_OF_MASS: f.center_of_mass,
  TO_CENTER_OF_MASS_FRAME: f.to_center_of_mass_frame,
  MOMENT_OF_INERTIA: f.moment_of_inertia,
  MOMENT_OF_INERTIA_RATE: f.moment_of_inertia_rate,
  INERTIA_TENSOR: f.inertia_tensor,
  TO_JACOBI: f.to_jacobi,
  FROM_JACOBI: f.from_jacobi,
  KEPLER_DRIFT: f.kepler_drift,
  LEAPFROG_KDK: f.leapfrog_kdk,
  LEAPFROG_DKD: f.leapfrog_dkd,
  WISDOM_HOLMAN: f.wisdom_holman,
  LEAPFROG_KDK_COMPENSATED: f.leapfrog_kdk_compensated,
  MIN_FREE_FALL_TIME: f.min_free_fall_time,
  MIN_CROSSING_TIME: f.min_crossing_time,
  HILL_RADIUS: f.hill_radius,
  VIRIAL_RATIO: f.virial_ratio,
  PAIR_SEMI_MAJOR_AXIS: f.pair_semi_major_axis,
  PAIR_ECCENTRICITY: f.pair_eccentricity,
  MIN_PAIR_PERIOD: f.min_pair_period,
  CHANGEOVER_WEIGHT_U: f.changeover_weight_u,
  CHANGEOVER_WEIGHT_DERIVATIVE_U: f.changeover_weight_derivative_u,
  MUTUAL_HILL_RADIUS_U: f.mutual_hill_radius_u,
  HILL_RADIUS_U: f.hill_radius_u,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("ricemath_nbody_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
