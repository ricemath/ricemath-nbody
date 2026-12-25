# Method notes: hybrid integrators (src/hybrid.rs)

Both functions split the pair force with a changeover weight (`changeover_weight`) into a smooth far part, which is advanced with the Kepler drift of the Jacobi coordinates, and a near part that is advanced by smaller kicks. The code is written from this splitting of the Hamiltonian; it does not use the constants of the papers.

## hybrid_c99
Changeover-function hybrid. The weight `W(r / r_crit)` moves the pair force of close pairs from the Kepler part to the interaction part. Steps: check inputs; each step: half kick with the far part, drift (Kepler for the centre, straight for the near part), half kick; the work slices are caller memory. The paper was not read; the function is in the gap list. Read `src/hybrid.rs` for the exact order.

## hybrid_dll98
Nested shells with radii `r_crit ratio^k`, each with its own time step, the inner shells with smaller steps. Steps: check inputs; for each shell from the outside to the inside: the pairs whose distance is in the shell get kicks with the shell step. The paper was not read; the function is in the gap list. Read `src/hybrid.rs` for the exact order.
