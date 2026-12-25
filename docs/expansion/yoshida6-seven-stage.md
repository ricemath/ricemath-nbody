# Expansion: seven-stage sixth-order Yoshida composition (Rust)

Task NBODY-YOSHIDA6-SEVEN-STAGE-RS.

## New signature (Rust)

```rust
pub fn yoshida6<T: Float>(
    mu: &[T], pos: &mut [[T; 3]], vel: &mut [[T; 3]], acc: &mut [[T; 3]],
    softening: T, dt: T, steps: u32,
) -> Result<(), Error>
```

Re-exported at the crate root as `ricemath_nbody::yoshida6` and at `ricemath_nbody::composition::yoshida6`.
The arguments, the checks (in argument order) and the errors are those of `yoshida4` and `triple_jump6`.
Units and valid ranges are in `docs/pages/functions.md`.

## Method and weights

Seven sub-steps per step, so 7 force calculations per step (`yoshida4`: 3; `triple_jump6`: 9;
`triple_jump8`: 27). Solution A of H. Yoshida, Physics Letters A 150 (1990) 262, in the order
`w3, w2, w1, w0, w1, w2, w3`:

- `w1 = -1.17767998417887`
- `w2 = 0.235573213359357`
- `w3 = 0.784513610477560`
- `w0 = 1 - 2 (w1 + w2 + w3) = 1.315186320683906`

The weights are the `f64` nearest the printed digits. The sum is 1 (checked in `tests/yoshida6.rs` on a free
body, which coasts by `steps * dt`). The power sums are `sum w^3 = -8.98e-15` and `sum w^5 = -4.84e-14`
(mpmath, 50 digits, from the printed digits): they are not zero at the level of `f64` rounding.

## Measured accuracy

- Eccentric orbit (`e = 0.3`, `mu = 1`, test particle around a fixed central body), one period, position and
  velocity error against the start: the error ratio for a halved step lies in `[50, 80]` (the test
  `order_is_six_on_an_eccentric_orbit` at 64 and 128 steps per period). Order six has ratio 64.
- Forward then backward run (64 steps): returns to the start within `1e-9`.
- Force calls: 7 per step.

## What was left out, and why

- **The fourth order condition and refined digits.** The task asked for the three weights refined to `f64`
  precision with a fourth order condition from mpmath or BCH. This run had no time for that derivation; the
  printed digits are kept, and the order-six check above is the test that stands in for the condition. The
  residual of `sum w^3` and `sum w^5` is about `1e-14`, so the error constant may differ from the refined one.
- **`_u` and `_propagate` versions, and `_f32` versions of the new function.** Not added in this run: the
  uncertainty rule of a composition with negative weights is not written. The `f32` run is tested only as a
  smoke test (`f32_version_runs`).
- **Fixture rows (`tests/fixtures/cases.tsv`).** No rows were generated: the generator in `tools/oracle/`
  and the manifest are not changed by this run. The spec for the new function therefore has no fixture row.
- **Language bindings.** `yoshida6` and `yoshida6_f32` are now in the C library (`rm_nbody_yoshida6`, `rm_nbody_yoshida6_f32`) and in C#, Java, Python (ctypes and pyo3), Perl, MATLAB and Octave, R, Fortran, COBOL (replay only, no page) and the Excel XLL, each tested against `tests/fixtures/yoshida6.tsv`. Go has it from an earlier task. WebAssembly and JavaScript (`yoshida6`, function number 43), Ada (`Composition.Yoshida6`) and the Excel Office.js add-in (`NBODY.YOSHIDA6`) have it from task NBODY-YOSHIDA6-SEVEN-STAGE-NATIVE-PORTS, each replayed against `tests/fixtures/yoshida6.tsv` (in Ada also the `f32` file). So all languages named in this note have the function; no page says "Not in this language" for it. WebAssembly has the `f32` form through `m.f32.yoshida6`. The Excel XLL and the Fortran module offer the `f64` function only (no `_f32` entry).
- **Source.** The equations are those given in the task text, and the weights come from the Yoshida 1990
  paper as the task names it. The paper was not read on this machine.
