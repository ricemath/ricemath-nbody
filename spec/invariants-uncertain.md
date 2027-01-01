# Uncertain invariant sums and means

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
