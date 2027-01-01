// The generated declarations must accept mixed exact inputs and reject rounded ones.
import type { Nbody, Ratio, ExactInput } from "../js/nbody.js";

declare const module: Nbody;
const ratio: Ratio = { num: 1n, den: 2n };
const integer: ExactInput = 1n;
const rounded: number = module.f64.hillRadiusRatio(integer, ratio, 3n, 1n);
const single: number = module.f64.hillRadiusF32(1, 0, 3, 1);
const vector: readonly number[] = module.f32.scaleRatio(ratio, [integer, ratio, 0n]);
module.tree.f64.accelerationsTiledRatio(1, 0n, 1, [1n], [0n, 0n, 0n]);
module.hybrid.f64.c99Ratio(1, ratio, 1, 2, [1n], [0n, 0n, 0n], [0n, 0n, 0n], [1n]);
module.units.f64.henonRatio(4n, 1n, 1n);
// @ts-expect-error Ratio forms require exact inputs, not JavaScript numbers.
module.f64.hillRadiusRatio(1, 0n, 3n, 1n);
// @ts-expect-error Both parts must be bigint.
module.f64.hillRadiusRatio({ num: 1n, den: 2 }, 0n, 3n, 1n);
// @ts-expect-error Counts retain the existing number type.
module.f64.energyRatio(1n, 0n, [1n], [0n, 0n, 0n], [0n, 0n, 0n]);
// @ts-expect-error The register has no addRatio form.
module.f64.addRatio([1n, 0n, 0n], [0n, 0n, 0n]);
void [rounded, single, vector];
