# X12: hybrid encounter-switching integrator

## Search result (2026-12-15)

`src/` held the parts (`changeover_weight`, `changeover_weight_derivative`, `kepler_drift`,
`wisdom_holman`, `linear_closest_approach`) but no integrator that switches at an encounter.
`PLAN.md` lists "hybrid encounter switching" as later work. No decision forbids it.

## Functions in the task text

| Function in the task text                                         | State                         |
| ----------------------------------------------------------------- | ----------------------------- |
| Hybrid encounter-switching integrator, changeover-function method | Built: `hybrid::hybrid_c99`   |
| Hybrid encounter-switching integrator, nested time-step method    | Built: `hybrid::hybrid_dll98` |

## New public items (`ricemath_nbody::hybrid`)

```rust
pub const MAX_LEVELS: u8 = 8;
pub struct HybridWork<'a, T> { pub q: &'a mut [[T; 3]], pub v: &'a mut [[T; 3]], pub close: &'a mut [bool] }
pub struct Shells<T> { pub levels: u8, pub substeps: u8, pub ratio: T }

pub fn hybrid_c99<T: Float>(mu: &[T], pos: &mut [[T; 3]], vel: &mut [[T; 3]], r_crit: &[T],
    work: HybridWork<'_, T>, dt: T, steps: u32, substeps: u32) -> Result<(), Error>;
pub fn hybrid_dll98<T: Float>(mu: &[T], pos: &mut [[T; 3]], vel: &mut [[T; 3]], r_crit: &[T],
    work: HybridWork<'_, T>, dt: T, steps: u32, shells: Shells<T>) -> Result<(), Error>;
```

Units, valid ranges, errors and examples are in the rustdoc of `src/hybrid.rs`.

## Method

Democratic heliocentric variables with body 0 as the central body; see the module doc.

- `c99`: after J. E. Chambers (1999). One changeover per pair. Bodies in an encounter get
  `substeps` fixed triple-jump steps of order 4.
- `dll98`: after M. J. Duncan, H. F. Levison and M. H. Lee (1998). Nested shells
  `r_crit ratio^k`, each with a step `substeps` times shorter.

Both papers: `read: none`, locators missing (not on this machine; the run was offline).

## Differences from the papers (chosen here, not copied)

- The changeover is the fifth-degree weight already in the crate (`0.1 r_crit` to `r_crit`),
  in both methods. No other changeover form is added.
- The encounter integrator of `c99` has fixed sub-steps, not an adaptive integrator.
- `dll98` takes shell ratio and sub-step count from the caller, and it divides the step for
  all bodies together, not for each encounter group.

## Left out, with the reason

- Close approaches to the central body: democratic heliocentric switching does not resolve them.
- Critical-radius rules (multiple of the Hill radius, velocity term): the caller gives
  `r_crit`; `hill_radius` and `mutual_hill_radius` can make it.
- Collisions, softening, compensated sums: not part of this task.
- Re-export at the crate root, `spec/` entry and `tests/fixtures` rows: a root export
  requires all the other bindings and user pages. Call the functions through
  `ricemath_nbody::hybrid`.

## C, wasm, JavaScript and TypeScript

Both functions are built for f64 and f32, and tests compare the result bits with Rust.
C: `rm_nbody_hybrid_c99`, `rm_nbody_hybrid_dll98` and `_f32` forms (`ricemath_nbody_hybrid.h`).
JavaScript and TypeScript: `m.hybrid.f64.c99` and `.dll98`, also under `m.hybrid.f32`.
They are outside the numbered function list, so `docs/c-api.md` and the wasm README omit them.

## Python

`from pyrmathnbody import hybrid`: `c99`, `dll98` and `_f32` forms, over ctypes and pyo3.
`c99(mu, pos, vel, r_crit, work, dt, steps, substeps)` and
`dll98(mu, pos, vel, r_crit, work, dt, steps, shells)`, with `work = (q, v, close)` and
`shells = (levels, substeps, ratio)`. `python/tests/test_hybrid.py` compares the result bits
with Rust. As above, they are outside the flat function list and the Python README.

## Ada and Perl

Both functions are built for both float types, and tests compare the result bits with Rust.
Ada: `Hybrid_C99` and `Hybrid_Dll98` of the generic child `Generic_Real.Hybrid`, a native
port (`ada/tests/hybrid_checks.adb`). Perl: `hybrid_c99`, `hybrid_dll98` and `_f32` forms of
`Math::RiceMath::Nbody::Hybrid`, over the C library (`perl/t/04-hybrid.t`). The Perl
arguments are those of Python. As above, the main Ada and Perl pages omit them.

## Go

`go/hybrid.go`: `HybridC99` and `HybridDLL98` (generic over `float32` and `float64`), with `HybridWork`,
`Shells` and `MaxLevels`. `go/hybrid_test.go` runs the same cases and bounds as `tests/hybrid.rs`
against `tests/data/hybrid.tsv`. They are outside the numbered function list and the cgo layer.

## Reference values

`tests/data/hybrid.tsv`, made by `tools/oracle/gen_hybrid.py`: Newton's equations integrated
with RK4 in mpmath at 25 digits (6000 steps, compared with 3000 steps). No Rust code is called.
The case is two planets of `mu = 1e-5` on circular orbits at radii 1 and 1.02 around
`mu = 1`, to `t = 6`. The test bounds come from the errors measured with the crate: about
4e-5 at `dt = 0.1` (1.8e-4 without switching) and about 2e-6 at `dt = 0.025`.

## MATLAB and Octave

Both functions are built for double and single, in a second MEX gateway (`matlab/src/mex_hybrid.c`)
that calls the C exports. The wrappers `ricemath.nbody.hybrid_c99(bodies, dt, steps, substeps)` and
`ricemath.nbody.hybrid_dll98(bodies, dt, steps, shells)` are in `matlab/hybrid/`. `bodies` is a
struct with `mu`, `pos` (n-by-3), `vel` (n-by-3) and `r_crit`; `shells = [levels substeps ratio]`;
the result is a struct with `pos`, `vel` and `close`. Four single arrays call the `_f32` export.
`matlab/tests/test_hybrid.m` runs the cases and bounds of `tests/hybrid.rs` against
`tests/data/hybrid.tsv`, as the Go port does; it does not compare result bits with Rust, because
`fixture_results` has no hybrid rows. The generated wrappers of `matlab/generated/` are not changed.
They are outside the numbered function list and the Octave package build.

## Excel (Office.js and XLL)

Not built. A cell function takes arrays of bodies and returns a state array; the layout of this
call for a cell is an open design point, and the generated lists (`excel/src/functions.ts`,
`excel-xll/src/udf_list.h`) come from the main function list, which does not include these functions.
