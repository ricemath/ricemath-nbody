# Method notes: conserved quantities and the centre of mass (src/invariants.rs)

All seven functions are definitions of standard quantities of a point-mass system, written with `mu_i = G m_i` (so each result carries a factor `G`). Every function checks `mu` (finite, at least 0) and the vectors (finite, same length) first and returns `InvalidInput` on a fault.

## momentum
Calculates `P = sum mu_i v_i`. Steps: sum of `scale(mu_i, v_i)` in body order. Unit: length cubed per time cubed.

## angular_momentum
Calculates `L = sum mu_i (x_i cross v_i)`. Steps: for each body the cross product, scaled by `mu_i`, summed in body order. It is taken about the origin, not about the centre of mass.

## center_of_mass
Calculates the centre position `R = sum mu_i x_i / M` and velocity `V = sum mu_i v_i / M` with `M = sum mu_i`. Steps: total mass first; `NoValue` when `M` is exactly 0; then the two weighted sums; then each part divided by `M`. Result `[R, V]`.

## to_center_of_mass_frame
Moves the system so that `R = 0` and `V = 0`. Steps: call `center_of_mass`, then subtract `R` from each position and `V` from each velocity, in place. Errors as for `center_of_mass`; on error the slices are unchanged.

## moment_of_inertia
Calculates `I = sum mu_i |x_i - R|^2` about the centre of mass. Steps: `center_of_mass` for `R`, then the sum. Unit: `G` times mass times length squared.

## moment_of_inertia_rate
Calculates `dI/dt = 2 sum mu_i (x_i - R) . (v_i - V)`. Steps: `center_of_mass` for `R` and `V`, the sum of the dot products, then the factor 2. This is the derivative of `I` as `x_i - R` changes with `v_i - V`.

## inertia_tensor
Calculates the 3 by 3 tensor `J_ab = sum mu_i (|d_i|^2 delta_ab - d_i,a d_i,b)` with `d_i = x_i - R`. Steps: `center_of_mass`, then for each body add `mu_i (diagonal - d_a d_b)` to the entry `(a, b)`, rows in axis order. The trace is `2 I`.

## Independent uncertainty forms

The forms in `src/invariants_u.rs`, included by `invariants`, use independent measured
inputs and caller-owned nominal work slices. Their values come from the corresponding
plain call, unchanged bit for bit. All standard deviations have the plain result units.
Invalid nominal inputs, mismatched work lengths and nonfinite results are errors.

The partial derivatives for each body are:

- Momentum: velocity with respect to mass, mass with respect to velocity.
- Angular momentum: `r cross v` with respect to mass; the signed two-term cross-product
  derivatives with respect to each position and velocity component.
- Center of mass: `(x_i - center) / total` with respect to mass, `mu_i / total`
  with respect to the corresponding coordinate (position or velocity).
- Moment of inertia: `|r_i - R|^2` with respect to mass, `2 mu_i (r_i - R)`
  with respect to position.
- Moment of inertia rate: `2 (r_i - R) dot (v_i - V)` with respect to mass,
  `2 mu_i (v_i - V)` with respect to position and `2 mu_i (r_i - R)`
  with respect to velocity.

The centered derivatives follow by differentiating the weighted sums; terms involving
center derivatives cancel because `sum mu_i (r_i - R) = 0` and likewise for velocity.
Each marginal deviation is the hypot accumulation of derivative times input deviation.
Exact inputs contribute zero. Output correlations are not returned. A two-deviation
mass interval crossing zero produces a near-limit warning.

Tests: `tests/uncertain_invariants.rs` compares analytic derivatives and nominal bits;
`tests/uncertain_marks_2.rs` checks the 18 task entries at runtime. The plain functions
retain their existing fixture routes; no fixture is added or edited for these forms.
