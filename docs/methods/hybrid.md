# Method notes: hybrid integrators (src/hybrid.rs)

Body 0 is the central body. Both functions use democratic heliocentric variables: `Q_i = r_i - r_0` and the barycentric velocities `V_i` for `i >= 1`, plus the centre of mass. The Hamiltonian is the sum of the Kepler terms, the pair terms of the bodies `i, j >= 1` and the term of the momentum of the central body. A pair term is split with the smooth weight `W` of `changeover_weight`; a part with the potential `-W(r) mu_i mu_j / r` gives the acceleration `mu_j d (W - r W') / r^3` with `d = Q_j - Q_i`. The critical radius of a pair is the larger of the two `r_crit` values. This text is written from the module documentation and the code; the papers were not read and the constants of the papers are not used.

## hybrid_c99
One changeover per pair. Steps: check inputs and `substeps` (1 to 65535, `InvalidInput`); convert to the democratic variables; for each of `steps` steps: bodies that are in an encounter (found with `linear_closest_approach` against the critical radius) are advanced with `substeps` fixed sub-steps, all others drift on Kepler orbits with `kepler_drift`; the central body moves by `dt` times its velocity; convert back and require all results finite (`NoValue`). The function is in the gap list (paper not read, no derivation here).

## hybrid_dll98
Nested shells with radii `r_crit ratio^k`; each level uses its own, smaller time step. Steps: check inputs, `levels` at most 8, `substeps` at least 1, `ratio` above 0 and below 1 (`InvalidInput`); then the same conversion and loop as `hybrid_c99`, with each step done by the nested shell scheme. The function is in the gap list (paper not read, no derivation here).
