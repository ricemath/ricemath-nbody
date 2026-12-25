# Method notes: time scales and orbit measures (src/timescales.rs)

Masses are `mu = G m`. Errors: `InvalidInput` for a bad input, `NoValue` when no pair qualifies or the result is not finite.

## min_free_fall_time
Definition of the pair free-fall scale: `t = r sqrt(r / (mu_i + mu_j))`, which is `sqrt(r^3 / mu)`. Steps: over all pairs with `mu_i + mu_j > 0`, compute `r = |x_j - x_i|` and `t`, and keep the smallest; a NaN is an error. Unit: time.

## min_crossing_time
Definition of the pair crossing scale: `t = |dr| / |dv|`. Steps: over all pairs with `dv.dv > 0`, `t = sqrt(dr.dr / dv.dv)`; keep the smallest. Pairs with equal velocities are skipped.

## hill_radius
Definition of the Hill radius at the nearest approach: `r_H = a (1 - e) (mu_body / (3 mu_central))^(1/3)`. Range: `a > 0`, `0 <= e < 1`, `mu_body >= 0`, `mu_central > 0`. Steps: ratio, one cube root, two products.

## virial_ratio
Definition: `2K / |W|` with `2K = sum mu_i |v_i|^2` and `|W| = sum over pairs of mu_i mu_j / sqrt(r^2 + eps^2)`, so the ratio is 1 for a system in virial balance. Steps: the two sums in body order, then one division. `NoValue` when `|W|` is not above 0 or when two bodies coincide with `eps = 0`.

## pair_semi_major_axis
Calculates `a = 1 / (2 / r - v^2 / mu)`. Derivation: the energy of the relative motion per unit reduced mass is `v^2 / 2 - mu / r`, constant along the orbit. For a Kepler ellipse `h^2 = mu a (1 - e^2)`. At the pericentre `r_p = a (1 - e)` and `v_p = h / r_p`, so `v_p^2 = mu (1 + e) / (a (1 - e))`; then `v_p^2 / 2 - mu / r_p = mu ((1 + e) - 2) / (2 a (1 - e)) = -mu / (2 a)`. So `v^2 / 2 - mu / r = -mu / (2 a)`, which gives the formula. Steps: check `mu_pair > 0`, `dr` not zero, finite vectors; compute `w = 2 / r - dv.dv / mu_pair`; return `1 / w`. A negative result means an unbound orbit.

## pair_eccentricity
Calculates the length of the eccentricity vector `e = ((v^2 - mu / r) r_vec - (r_vec . v) v) / mu`. Derivation: with `h = r_vec x v`, the vector `v x h = v x (r_vec x v) = r_vec v^2 - v (r_vec . v)`. Then `e = (v x h) / mu - r_vec / r` equals the expression above. Its length is the eccentricity of the Kepler orbit. Steps: `r`, `v^2`, `r.v`; the vector `(v^2 - mu / r) dr - (dr.dv) dv`; each part divided by `mu` (not a reciprocal first, to avoid overflow); one norm.

## min_pair_period
Calculates the smallest Kepler period among bound pairs. Derivation: the area law gives `A'` constant, `A' = h / 2`; one period covers the ellipse area `pi a b` with `b = a sqrt(1 - e^2)` and `h = sqrt(mu a (1 - e^2))`, so `T = pi a b / (h / 2) = 2 pi a^(3/2) / sqrt(mu)`. Steps: for each pair with `mu_i + mu_j > 0`, `w = 2 / r - dv.dv / m`; if `w > 0` (bound) then `a = 1 / w`, `T = tau a sqrt(a / m)`; keep the smallest. `NoValue` if no pair is bound.
