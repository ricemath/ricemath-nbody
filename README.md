# ricemath-nbody

Gravitational N-body integration in Rust for `f32` and `f64`: the accelerations of point masses by the
direct pair sum (with Plummer softening) and the total energy; momentum, angular momentum and the center
of mass; the symplectic leapfrog (kick-drift-kick and drift-kick-drift), the fourth-order composition of
Yoshida and the sixth- and eighth-order triple jumps; Jacobi coordinates; close-encounter checks and the
time scales of a system. `no_std`, no allocation (the caller owns the arrays), no unsafe code, results
bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API (the `Float` trait, the error type, vector helpers, the kick
and drift stages), the accelerations and the energy, the oracle fixtures of every planned function and
the gate. The SkyBuild factory writes the other functions row by row (`PLAN.md`). Nothing is on
crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits of its stated operations and a second,
independent mpmath route, against numpy or `scipy.integrate.solve_ivp` in float64, and by properties
(Newton's third law, translation, time reversal, round trips). Each tolerance comes from a float model
of the stated operation order (`PLAN.md`, design point N13). There is no comparison with another N-body
package.

```rust
use ricemath_nbody::{accelerations, energy};

let mu = [1.0_f64, 1e-3]; // G m of a star and a planet
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
accelerations(&mu, &pos, 0.0, &mut acc).unwrap(); // acc[1] = [-1.0, 0.0, 0.0]
let e = energy(&mu, &pos, &vel, 0.0).unwrap(); // G E = -0.0005
```

The crate is unit-neutral: give lengths in one unit `L` and times in one unit `t`; `mu = G m` is then in
`L^3 / t^2`. Energy and momentum functions give `G` times the quantity.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
