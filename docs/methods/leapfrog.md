# Method notes: leapfrog integrators (src/leapfrog.rs)

Split of the Hamiltonian: `H = T(v) + V(x)`. The flows of the parts are `drift` (`x += h v`) and `kick` (`v += h a(x)`), see `docs/methods/stages.md`. A product of exact flows of the parts is a symplectic map. The symmetric composition `A(h/2) B(h) A(h/2)` is time reversible, so its error series has only odd powers of `h` in the local error: the order is 2 (global error `O(h^2)`).

## leapfrog_kdk
Kick-drift-kick. Steps: check `mu`, vectors, `acc` length, softening and `dt` (`InvalidInput`); compute the acceleration once; then for each step: kick by `dt/2`, drift by `dt`, recompute the acceleration, kick by `dt/2`. After the last step `acc` holds the acceleration of the final positions. `steps = 0` only fills `acc`. Errors from `accelerations` pass through.

## leapfrog_dkd
Drift-kick-drift. Steps: the same checks; for each step: drift by `dt/2`, recompute the acceleration at the new positions, kick by `dt`, drift by `dt/2`. `acc` is not computed before the first step.

## leapfrog_kdk_compensated
The kick-drift-kick of `leapfrog_kdk`, but each update `x += h v` is done with a running compensation `c` for each part: `y = h v - c`, `s = x + y`, `c = (s - x) - y`, `x = s`. The correction slices `pos_c` and `vel_c` carry the lost low bits from step to step, so the rounding error of long runs grows more slowly. Same checks as `leapfrog_kdk`, plus the two correction slices. No source was read for the summation (see the gap list).
