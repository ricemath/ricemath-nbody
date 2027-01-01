# Method notes: units (src/units.rs)

A `UnitSystem` holds the size of one length, mass and time unit in the caller's units. Henon units have `G = 1`, total mass 1 and total energy `-1/4`.

## henon_units_hm86
Definition: given the total mass `M`, the virial radius `R` and `G`, the unit system is `length = R`, `mass = M`, `time = sqrt(R^3 / (G M))`. The time unit follows from `G = 1` in the new units: `G M / R^3` has the dimension of one over time squared. Errors: a value that is not finite and above 0 is `InvalidInput`; a nonfinite time unit is `NoValue`.

## to_henon_hm86
Converts a bound system to Henon units in place. Derivation: the energy scales as `G M^2 / L` (with `mu = G m` the code uses `M = sum mu` and `G = 1`), so the energy in the new units is `E L / M^2`. Setting it to `-1/4` gives `L = -M^2 / (4 E)`; then `T = sqrt(L^3 / M)`. Steps: check inputs; `M = sum mu` must be above 0; shift to the centre of mass frame; compute `E` with `energy` (softening 0); `NoValue` if `E >= 0` (not bound); compute `L` and `T`; call `from_physical` for positions and velocities; divide each `mu` by `M`. Result: the unit system. The paper was not read, so it is see-also.

## UnitSystem::to_physical
Definition: positions times `length`, velocities times `length / time`. Steps: check that the three fields are finite and above 0 and the vectors are finite and of equal length (`InvalidInput`), then multiply each part. `NoValue` for a nonfinite result.

## UnitSystem::from_physical
The inverse: positions divided by `length`, velocities divided by `length / time`. Same checks and errors.

### Representability of uncertain units

Each available uncertainty field must have a finite standard deviation in the requested float type. Computing a finite intermediate in `f64` is insufficient for an `f32` field: if conversion overflows, that field is unavailable. Likewise, a nonfinite covariance sum cannot be interpreted as zero uncertainty. The length, mass and time fields retain their independent availability results.
