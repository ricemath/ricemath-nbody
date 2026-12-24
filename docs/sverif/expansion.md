# Expansion plan for the nbody crate after release 0.1

Scope: convenience forms, sibling functions and adjacent topics for `ricemath-nbody` (shelf row ASTRO-4).
This document writes no code. Sources read: `PLAN.md`, `PROVENANCE.md`, `spec/` and the `pub use` lines of
`src/lib.rs`. No download was tried. `SKIPPED: upstream module docstrings (no network, and the only upstream
sources of PROVENANCE.md are the oracle packages, which hold no N-body module)`. No GPL or LGPL code, no
Numerical Recipes and no REBOUND text was read. Reference values always come from `tools/oracle`.

Oracle routes: O (mpmath, 60 digits), X (numpy or scipy float64), P (properties in the test file).
Size: rows of size m for the Rust function with spec, oracle and fixtures. Each done-bar binding (C, wasm,
Go, ctypes, pyo3) adds work: about 1 more row per function for all bindings together when the
binding generator exists.

Note on PLAN.md: its "Later, not in 0.1" list is partly done. The specs in `spec/` now hold
Wisdom-Holman (`wisdom_holman`, `kepler_drift`), compensated leapfrog, Suzuki compositions, collisions and
mergers (`linear_collision_time`, `merge_pair`), the hybrid changeover weight and the pair elements. The
sibling rows below list only what the specs do not hold.

## Candidates

| #   | Kind        | Name and signature sketch                                                                         | Why a user wants it (source)                                                                       | Source and licence                                                          | Route               | Size                                                                    | Needs                                                                                                                                  |
| --- | ----------- | ------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------- | ------------------- | ----------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | Convenience | `kinetic_energy<T>(mu, vel) -> Result<T>`, `potential_energy<T>(mu, pos, softening) -> Result<T>` | The energy split shows the virial balance; `energy` gives only the sum (frequent use)              | Newtonian relations; no source                                              | O, X, P             | 1                                                                       | none                                                                                                                                   |
| 2   | Convenience | `relative_energy_error<T>(e0, e) -> Result<T>`                                                    | Every integration test checks the energy drift (frequent use)                                      | Definition; no source                                                       | O, P                | 1                                                                       | none                                                                                                                                   |
| 3   | Convenience | `virial_radius<T>(mu, pos, softening) -> Result<T>`                                               | The standard length scale of a cluster (textbook topic)                                            | Textbook formula; no source                                                 | O, X, P             | 1                                                                       | none                                                                                                                                   |
| 4   | Convenience | `suggest_step<T>(mu, pos, vel, eta) -> Result<T>`                                                 | Users who hold the time scales still pick a step by hand (PLAN.md: time scales "to choose a step") | Definition; no source                                                       | O, P                | 1                                                                       | none                                                                                                                                   |
| 5   | Convenience | `hill_separation_ratio<T>(a1, a2, mu1, mu2, mu_central) -> Result<T>`                             | A stability screen of two orbits in mutual Hill radii (planet-system practice)                     | Gladman 1993 named, not read; MIT OR Apache-2.0 own code                    | O, P                | 1                                                                       | owner check of the paper before the row cites it                                                                                       |
| 6   | Convenience | `mu_from_masses<T>(mass, g, out) -> Result<()>`                                                   | Users hold masses and G, not `mu` (design point N2)                                                | Definition; no source                                                       | O, P                | 1                                                                       | none                                                                                                                                   |
| 7   | Convenience | `center_of_mass_velocity<T>(mu, vel) -> Result<[T; 3]>`                                           | The drift of the center of mass is a check after a run; `center_of_mass` is the position form      | Definition; no source                                                       | O, X, P             | 1                                                                       | check against the return type of `center_of_mass`                                                                                      |
| 8   | Convenience | `accelerations_of<T>(mu, pos, targets, softening, out)` (field at test points, no feedback)       | Plot a force field or place a probe without adding a body                                          | Definition; no source                                                       | O, X, P             | 1 to 2                                                                  | owner decision on the target slice rule (N4)                                                                                           |
| 9   | Sibling     | `yoshida6_7stage<T>` (7-stage order 6)                                                            | PLAN.md adjustment 1: fewer force evaluations than the triple jump (7 against 9)                   | Yoshida 1990 (paper, as published)                                          | O, S, P             | 2                                                                       | A session must read the paper for the coefficients. The reason in PLAN.md still holds: the paper was not read.                         |
| 10  | Sibling     | `ias15_step<T>` (adaptive Gauss-Radau)                                                            | PLAN.md adjustment 3: step control for close encounters, no hand-tuned step                        | Rein and Spiegel 2015 (paper); never REBOUND                                | O, X (solve_ivp), P | 6 or more (above size m; split into predictor, corrector, step control) | Read the paper first. The reason still holds: larger than one row. Needs a work-memory rule (no allocation) and a tolerance statement. |
| 11  | Sibling     | `hybrid_step<T>` (integrator switch by `changeover_weight`)                                       | PLAN.md adjustment 4 (hybrid switching later); the weight and `mutual_hill_radius` now exist       | Chambers 1999 (named in `spec/changeover.yaml`, `read: none`)               | O, P                | 3                                                                       | Read the paper. The reason has changed: the parts exist, the join does not.                                                            |
| 12  | Sibling     | Tree force `accelerations_tree<T>` (Barnes-Hut)                                                   | PLAN.md "tree or GPU force methods for large n"                                                    | Barnes and Hut 1986 (paper)                                                 | O, X, P             | 4                                                                       | The rule "no allocation" needs a caller-given node slice; owner decision. The reason holds: 0.1 is small `n`.                          |
| 13  | Sibling     | `units` helpers (`G` in the common unit sets)                                                     | PLAN.md "units" (users must convert by hand)                                                       | Constant values have their own terms (IAU and CODATA); needs an owner check | O                   | 1                                                                       | Owner check of the data terms; the crate is unit-neutral (N2), so a separate module or crate                                           |
| 14  | Adjacent    | `state_from_elements<T>` and `elements_from_state<T>` for one pair                                | Initial conditions from orbital elements are the first thing a user needs                          | Textbook two-body relations                                                 | O, X, P             | 2                                                                       | Owner crate: `ricemath-orbit` (the crate may not depend on it, so a copy or a caller-side rule)                                        |
| 15  | Adjacent    | `megno<T>` (chaos indicator)                                                                      | Tells a user if a run is chaotic, to choose a method                                               | Cincotta and Simo 2000 (paper, not read)                                    | O, X, P             | 3                                                                       | Variational equations; owner crate: a dynamics crate to be named by the owner                                                          |
| 16  | Adjacent    | `hermite4_step<T>` (4th-order Hermite, shared step)                                               | The common non-symplectic method for stellar systems                                               | Makino and Aarseth 1992 (paper, not read)                                   | O, X, P             | 3                                                                       | Read the paper; the jerk needs a new pair loop                                                                                         |
| 17  | Adjacent    | `plummer_model<T>` (initial conditions from a uniform random stream)                              | Standard test cluster (textbook topic)                                                             | Aarseth, Henon and Wielen 1974 (paper, not read)                            | P                   | 2                                                                       | A random stream from the caller; owner crate: `ricemath-random`; no stored fixture value (property tests only)                         |
| 18  | Adjacent    | `lagrangian_radii<T>`                                                                             | Mass-fraction radii describe cluster evolution                                                     | Textbook topic                                                              | O, X, P             | 2                                                                       | Sort without allocation; owner crate: a statistics crate                                                                               |

## Draft specs

These files are in `docs/sverif/proposed/`, each with `status: proposed`, in the form of the `spec/` files:
`energy_parts.yaml`, `energy_error.yaml`, `virial_radius.yaml`, `suggest_step.yaml`,
`mu_from_masses.yaml`. A draft names no fixture value; the row that starts it makes the fixture with
`tools/oracle`. A draft moves to `spec/` only with its row.

## Licence checks

- Candidates 1 to 4, 6 to 8: the mathematics of the crate; no source text, no data. Licence of the new code
  is `MIT OR Apache-2.0`.
- Candidates 5, 9 to 12, 15 to 17: the paper is named; its text may be read (`PROVENANCE.md` lists papers as
  readable only after a row adds the paper). Add the row to `PROVENANCE.md` first, then read.
- Candidate 13: constant tables have their own terms. Owner check before any value is used.
- REBOUND, GSL, Numerical Recipes and any GPL or LGPL code stay on the denylist for every row here.

## Ranked list (best use for size first)

1. `energy_parts` (candidate 1): one row, no source, shows the virial balance. Decide: names `kinetic_energy`
   and `potential_energy` are free in the crate; does `energy` stay the owner of the softening rule?
2. `energy_error` (candidate 2): one row, used by every integrator test. Decide: the result for `e0 == 0`
   (NoValue, as drafted, or the absolute error).
3. `mu_from_masses` (candidate 6): one row, no risk. Decide: is a convenience that only multiplies worth a
   binding in all 6 surfaces, or is it Rust only.
4. `suggest_step` (candidate 4): one row, links the time scales to the integrators. Decide: the default
   `eta` (the caller gives it, as drafted) and whether the crossing time counts.
5. `virial_radius` (candidate 3): one row, textbook scale. Decide: the factor convention (`M^2 / (2 |W|)`
   as drafted) and the softened potential.

After these, the owner picks among candidates 5 (needs a paper read, no draft), 7, 8, 11, 14 (small to medium, parts exist), then 9, 12, 15 to 18
(each needs a paper read), and last 10 (largest). Candidate 13 waits for the owner check of the data terms.
