# Method notes: accelerations and energy (src/gravity.rs)

Model (a definition): point masses with the Plummer softened pair law. With `mu_i = G m_i`, softening `eps`, `d = x_j - x_i` and `s = |d|^2 + eps^2`, the pair potential energy (times `G`) is `-mu_i mu_j / sqrt(s)`, and the pull on `i` from `j` is `mu_j d / s^(3/2)`; with `eps = 0` this is Newton's law of gravity. Units: `mu` in length cubed per time squared, positions in length.

## accelerations
Calculates the acceleration of each body. Equation: `a_i = sum over j != i of mu_j (x_j - x_i) / (|x_j - x_i|^2 + eps^2)^(3/2)`. Steps: check `mu`, the vectors, the length of `acc` and `eps` (errors `InvalidInput`); set `acc` to zero; for each pair `i < j` compute `d`, `s = d.d + eps^2`, `r = sqrt(s)` and `f = 1 / (s r)`; add `mu_j f d` to body `i` and subtract `mu_i f d` from body `j` (one pass per pair, equal and opposite terms); then check that every part is finite. Errors: `NoValue` when `s` is not above 0 (two bodies at one place and `eps = 0`) or when a part is not finite. Range: `mu` finite and at least 0, positions finite, `eps` finite and at least 0.

## energy
Calculates the total energy times `G`. Equation: `E = sum mu_i |v_i|^2 / 2 - sum over i < j of mu_i mu_j / sqrt(|x_j - x_i|^2 + eps^2)`. Steps: the motion sum, halved; then the pair sum in the order `i`, then `j > i`; the result is `kin - pot`. Errors: `InvalidInput` for the inputs, `NoValue` for coincident bodies with `eps = 0` or a nonfinite result. Unit: length to the fifth per time to the fourth (the energy has mass units times `G`).
