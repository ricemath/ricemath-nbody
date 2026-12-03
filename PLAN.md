# PLAN: ricemath-nbody

Status 2026-12-01: all rows of release 0.1 are done. Release 0.1.0 is ready for the owner to publish;
nothing is published and `publish = false` remains set. Plan source: the owner's
`ricemathplan` directory (domains/astro-astronomy-astrodynamics.md row ASTRO-4; 08-owner-decisions.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate (the risk note of ASTRO-4)

The plan row says: papers only, not REBOUND code (REBOUND is GPL-3.0: do not read). The crate is still
worth it: Rust has no mature N-body integrator; this one is `no_std` (microcontrollers, WebAssembly),
works in `f32` and `f64`, takes caller arrays (no allocation, easy to bind from C or Python later), gives
the same bits on every platform (libm), and each function has generated fixtures from a 60-digit oracle
and a provenance record. It reads no REBOUND code: the methods are the Newtonian pair sum and splitting.

## Scope of release 0.1

Gravitational N-body systems of point masses, for `f32` and `f64`, small `n` (direct pair sum,
`n (n - 1) / 2` pairs per force evaluation):

- The field (seed): the accelerations of all bodies with Plummer softening, and `G` times the energy.
- Invariants: `G` times momentum and angular momentum, the center of mass, the move to its frame.
- Symplectic integrators with a fixed step: leapfrog kick-drift-kick and drift-kick-drift (order 2);
  the composition of Yoshida (order 4); the triple jumps of order 6 and 8.
- Jacobi coordinates and their inverse (the coordinates of a later Wisdom-Holman integrator).
- Close-encounter checks: the closest pair; the closest approach of two straight paths over a step.
- Time scales: the shortest pair free-fall time and crossing time (to choose a step), the Hill radius at
  periapsis, the virial ratio.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation (the caller gives the system and the work
memory as slices); no unsafe code; `publish = false` until the owner publishes; no dependency on another
ricemath crate; dependency `libm` only, no dev-dependency; lint standard v1 (`tools/lint/`, section 4 of
`AGENTS.md`).

Adjustments to the plan row ASTRO-4 (2026-12-01, the seed's recommendation; the owner may change them):

1. "High-order Yoshida" is the triple-jump construction (orders 4, 6, 8 with 3, 9 and 27 force
   evaluations per step). Its weights follow from one closed form, so the generator computes them at 60
   digits and checks the order. The 7-stage sixth-order solutions of Yoshida's paper need coefficients
   from the paper, which was not read: a later row adds them when a session reads the paper.
2. Wisdom-Holman is NOT in 0.1 (the wave-7 sheet: optional later). It needs a Kepler drift by universal
   variables (the crate may not depend on `ricemath-orbit`); 0.1 holds the Jacobi coordinates for it.
3. No IAS15-like adaptive integrator in 0.1: the Gauss-Radau predictor-corrector with its step control
   is larger than one row, and the paper was not read. It is a later release.
4. Close-encounter handling in 0.1 is detection only (closest pair, straight-line closest approach,
   Hill radius, time scales). Switching integrators at an encounter (hybrid methods) is later.
5. No ephemeris data and no catalog: the caller gives every system.

Later, not in 0.1: Wisdom-Holman with the Kepler drift, the 7-stage Yoshida coefficients, IAS15-like
adaptive steps, hybrid encounter switching, collisions and mergers, compensated summation, tree or
GPU force methods for large `n`, units, the Python package (its own repository), other
languages, the platform matrix of the owner decision of 2026-11-28.

## Design points

| # | Point |
|---|---|
| N1 | A sealed trait `Float` (`src/float.rs`), for `f32` and `f64` only, with the constants, `From<u16>`, `from_f64` (rounds to the type), `to_f64`, and the operations of `libm`. |
| N2 | Units: the crate is unit-neutral. Lengths in one unit `L`, times in one unit `t`; `mu_i = G m_i` in `L^3 / t^2` (0 for a test particle). `energy`, `momentum` and `angular_momentum` give `G` times the quantity; the virial ratio and the center of mass have no factor. Angles do not occur. |
| N3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }` and `NoValue { reason }`. Inputs are checked first, in the order of the arguments; helpers `crate::error::{invalid, no_value, check_finite, check_mu, check_vectors, check_len, check_softening}`. `NoValue`: two bodies at one position with softening 0 (also when `d2` underflows to 0), an overflow, no qualifying pair. On an error after the checks an output slice holds an unspecified state (except `to_center_of_mass_frame`, which writes nothing). |
| N4 | The system is three slices of one length `n >= 1`: `mu: &[T]`, `pos: &[[T; 3]]`, `vel: &[[T; 3]]`; work and output slices have length `n`. Each function is a free function of one public module per row. Every function name is unique in the crate, so the report row can re-export all of them at the root. |
| N5 | Softening: Plummer, `d2 = |r_j - r_i|^2 + eps^2`; `softening = 0` is the exact field. |
| N6 | `vector` (`add`, `sub`, `scale`, `dot`, `cross`, `norm`): a fixed operation order, no fused multiply-add. |
| N7 | `stages::kick` (`v = v + h a`) and `stages::drift` (`x = x + h v`); `gravity::accelerations` with the pair order of its module doc. The leapfrog rows use these and the stated orders (stub doc of `src/leapfrog.rs`). |
| N8 | Compositions (row `COMPOSITION-4-6-8`): DKD leapfrog sub-steps with the weights `W` (f64 literals in the stub doc, rounded to the type by `from_f64`), inner drifts merged, `m` force evaluations per step. |
| N9 | Invariants: sums in body order, the center of mass divided once at the end. |
| N10 | Encounters: the first closest pair in pair order; the straight-line closest approach with `t` clamped to `[0, dt]` and the cross-product form of the distance for an interior `t`. |
| N11 | Jacobi coordinates: running sums forward; the inverse uses `R_k = R_{k-1} + (mu_k / M_k) rho_k` (no division of a difference); `mu[0] > 0`. |
| N12 | Time scales: `r sqrt(r / m)` (no overflow of `r^3`), `sqrt(dr.dr / dv.dv)`, the Hill radius `a (1 - e) cbrt(mu / (3 M))`, the virial ratio `sum mu v^2 / sum mu_i mu_j / r`. |
| N13 | Accuracy. Each fixture row holds its bound `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`). The scale of a row is in the fixture header (for the integrators and the Jacobi coordinates the largest `|r|` or `|v|` of the system, for the sums the sum of the absolute terms). `k` is the smallest power of two at least 4 times the largest error of a float model of the stated operations over the case (numpy scalars with one rounding per operation, the operation order of the stub doc), and at least 16. A row with scale 0 must give `o` exactly. Code that keeps the stated order gives the same bits as the float model. |
| N14 | Fixtures: `tests/fixtures/cases.tsv` (f64) and `cases_f32.tsv` (f32), columns `function case args system index error o scale k x`; the systems in `tests/fixtures/systems.tsv` (f64 values; the f32 file rounds them). The f32 file uses the system `far3` where the f64 file uses `far6`. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. The formulas are the Newtonian
point-mass relations and the triple-jump composition, written from the mathematics. The specs cite the
paper of Yoshida (1990) for the composition and the paper of Rein and Spiegel (2015) that the plan names,
both with `read: none` and no locator. No code of an N-body package was read or copied (`PROVENANCE.md`);
REBOUND is on the denylist of `AGENTS.md`. mpmath, numpy and scipy were called for values only.

| Route | What | Where |
|---|---|---|
| O | The stated operations in mpmath at 60 digits, from the inputs rounded to the type | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: the full double sum over `j != i` with `(d2)^(3/2)`; the potential as half the full double sum; velocity Verlet and the position form of the DKD leapfrog; the compositions as separate leapfrog sub-steps (drifts not merged); reversed `fsum` and determinant forms for the invariants; all pair distances sorted; the derivative root of the closest approach; the Jacobi matrix and its LU solve; power, norm and exp-log forms of the time scales. The generator stops when O and S differ by more than `1e-30` of the scale (largest seen: about `1e-54`). The generator also checks the order 4, 6, 8 of the compositions on a circular orbit | the generator only |
| X | numpy float64 vector forms; `scipy.integrate.solve_ivp` (DOP853) of the equations of motion for the integrators (a coarse check: `x` dropped when farther than 0.05 scale from `o`) | the `x` column |
| P | Properties in the test files: Newton's third law, translation and mass scaling, time reversal, energy error order, round trips of the Jacobi coordinates, frame moves | the test files |

Hard cases in the fixtures: a system `1e6` from the origin with a separation of 1 (`far6`; the f32
file `far3` at `1e3`), a mass ratio of `1e9` (`chain5`), a close pair at `1e-3` with softening 0 and with
softening (`close`), a pair whose `d2` underflows (`tiny`: `NoValue`), coincident bodies, test particles
(`mu = 0`), a negative step, `steps = 0` and `dt = 0`, a near miss of `1e-8` and a far-out encounter, a
Hill radius with `e = 0.999`. The far system shows the limit of absolute coordinates: the separation keeps
only about `eps * 1e6` absolute, so the bound of those rows is large (`k` up to `2^25` in f64), and so
are the eighth-order rows of `chain5` (`2^22`): the substeps of the triple jump reach 2.8 times `dt`
with alternating signs, near a close pair. The rows still hold the float model of the stated order to a
factor 4.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `tools/` or `tests/common/`. The tolerances are
set from the float model of the stated operation order, not from the code of the row. If a row cannot meet
a tolerance with the method of its stub doc, the author does not change the fixture and writes in the
commit message: the function, the fixture rows (case, index), the largest measured error in units of the
fixture bound, and the operation order used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `gravity`, `stages`, `vector`, oracle, fixtures, stubs, specs, gate, lint standard v1 | - |
| INVARIANTS-AND-CENTER-OF-MASS | `invariants`: 4 functions | - |
| LEAPFROG-KDK-AND-DKD | `leapfrog`: 2 functions | - |
| COMPOSITION-4-6-8 | `composition`: 3 functions | - |
| CLOSE-ENCOUNTER-CHECKS | `encounter`: 2 functions | - |
| JACOBI-COORDINATES | `jacobi`: 2 functions | - |
| TIMESCALES-AND-VIRIAL-RATIO | `timescales`: 4 functions | - |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all six rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 19 functions in f64 and f32, error details, generated header, C test, no_std static library, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| NBODY-WASM-1 to -5 | WebAssembly module `wasm/`, all 43 calls in f64 and f32, private JavaScript wrapper, types check, native-bit fixture replay, docs/wasm.md and checked Node example | C-LIBRARY-1 to -7 |
| NBODY-PYTHON-1 to -4 | Python package `python/` (ctypes over the C library, all calls in f64 and f32), fixture replay with equal bits, thread test, docs/python.md and checked example | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file (disjoint
files), so the six function rows run in parallel without conflicts. A row may call the seed modules
(`gravity`, `stages`, `vector`, the helpers of `error`); no function row calls the module of another
function row.

## Not measured or not done in the seed

- The bounds of the integrator rows come from a float model of the stated operation order; a different
  order gives a different rounding, which the factor 4 of `k` may not cover in the sensitive cases
  (`far`, `chain5`).
- Energy conservation over long runs, and the speed, are not measured.
- No comparison with REBOUND (denied), with published test cases or with another package.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
