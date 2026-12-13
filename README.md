# ricemath-nbody

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

It uses Newtonian direct pair sums, Plummer softening, and leapfrog and Yoshida symplectic integration.
You use consistent length and time units.

- `no_std` without the default feature `std`.
- No allocation: you supply the state, output and work slices.
- No unsafe code.
- `f32` and `f64`.
- The same bits on every platform: transcendental operations use `libm`.

## Install

Run this command:

```sh
cargo add ricemath-nbody
```

Or add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-nbody = "0.1"
```

For `no_std`, disable the default `std` feature:

```toml
[dependencies]
ricemath-nbody = { version = "0.1", default-features = false }
```

Rust 1.85 or later is required. The crate supports `f32` and `f64`.
Use it on Rust targets supported by `libm`, including WebAssembly and embedded `no_std` targets.
The gate builds `wasm32-unknown-unknown` and `thumbv7em-none-eabihf`.
The declared minimum Rust version has no separate toolchain build.
Import a function with `use ricemath_nbody::accelerations;`.

## Quick start

This complete program calculates acceleration and energy for a star and a small body.
It uses consistent length and time units.

```rust
use ricemath_nbody::{accelerations, energy};
fn main() -> Result<(), ricemath_nbody::Error> {
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    accelerations(&mu, &pos, 0.0, &mut acc)?;
    let scaled_energy = energy(&mu, &pos, &vel, 0.0)?;
    assert_eq!(acc[1][0].to_bits(), (-1.0_f64).to_bits());
    assert!(scaled_energy < 0.0);
    println!("acc = {acc:?}; G E = {scaled_energy}");
    Ok(())
}
```

```text
acc = [[0.001, 0.0, 0.0], [-1.0, 0.0, 0.0]]; G E = -0.0005
```

This program shows an input error. An eccentricity of 1 is outside the allowed range.

```rust
use ricemath_nbody::hill_radius;
fn main() {
    match hill_radius(1.0_f64, 1.0, 3e-6, 1.0) {
        Ok(radius) => println!("radius = {radius}"),
        Err(error) => println!("{error}"),
    }
}
```

```text
invalid input e: must be finite, at least 0 and below 1
```

## Functions

Use the [guide index and “Which function do I need?” map](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/index.md) to choose a calculation.

### What you can compute

- [Compute gravitational accelerations and energy](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/gravitational-accelerations-and-energy.md): direct pair sums with Plummer softening.
- [Compute momentum and the center-of-mass frame](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/momentum-and-center-of-mass-frame.md): linear and angular momentum, frame shifts.
- [Integrate orbits with leapfrog and Yoshida methods](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/leapfrog-and-yoshida-orbits.md): fixed-step symplectic orders 2, 4, 6 and 8.
- [Convert body and Jacobi coordinates](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/body-and-jacobi-coordinates.md): positions and velocities in both directions.
- [Detect close encounters](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/close-encounter-detection.md): nearest pairs and straight-line closest approaches.
- [Compute time scales, Hill radius and virial ratio](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/time-scales-hill-radius-and-virial-ratio.md): pair time scales and system diagnostics.

Use one length unit `L` and one time unit `t`. `1` in a unit column means no unit.
`mu = G m` is mass times the gravity constant, in `L³/t²`.
A vector is an `[x, y, z]` triple. Velocity is speed with direction.
The crate does not convert units. Divide scaled energy or momentum by your `G` to get the physical value.

- **Body**: one object in the system, such as a star or a planet.
- **`mu`**: the mass of a body times the gravity constant `G`. The library uses `mu` and not the plain mass.
- **Softening**: a small length added to each distance. It stops the pull from growing without limit when two bodies come very close.
- **Step**: one small jump forward in time. A run is many steps.
- **Order**: how fast the error falls when you use smaller steps. A higher order is more exact.
- **Leapfrog**: a simple method to move bodies in time. It kicks the speed, then drifts the position.
- **Kick**: a change of velocity from the pull of the other bodies.
- **Drift**: a change of position from the present velocity.
- **Balance point (centre of mass)**: the average place of all the mass.
- **Momentum**: mass times velocity. The total stays the same in a closed system.
- **Angular momentum**: the amount of spin. The total stays the same in a closed system.
- **Energy**: the sum of the motion energy and the pull energy. It stays the same in a closed system.
- **Jacobi coordinates**: a way to describe each body relative to the balance point of the bodies before it.
- **Semi-major axis**: the size of an orbit.
- **Eccentricity**: how stretched an orbit is. 0 is a circle. Near 1 is a long thin shape.
- **Hill radius**: the size of the zone around a body in which its pull wins over the central body.
- **Virial ratio**: a number that tells if a system is in balance.
- **Symplectic**: a kind of method that keeps the energy error small over very long runs.


| Function | Purpose |
|---|---|
| [accelerations](#accelerations) | Adds up the pull of every other body on each body, pair by pair. |
| [energy](#energy) | Adds the motion energy of each body to the pull energy of each pair. |
| [momentum](#momentum) | Adds the mass times the velocity of every body. |
| [angular_momentum](#angular_momentum) | Adds the mass times the cross product of position and velocity of every body. |
| [center_of_mass](#center_of_mass) | Takes the mass-weighted average of the positions and of the velocities. |
| [to_center_of_mass_frame](#to_center_of_mass_frame) | Subtracts the balance point from each position and its velocity from each velocity. |
| [moment_of_inertia](#moment_of_inertia) | Adds the mass times the squared distance from the balance point. |
| [moment_of_inertia_rate](#moment_of_inertia_rate) | Adds twice the mass times the dot product of position and velocity, both about the balance point. |
| [inertia_tensor](#inertia_tensor) | Builds the table from the offsets of the bodies from the balance point. |
| [leapfrog_kdk](#leapfrog_kdk) | Kick-drift-kick leapfrog: second order, one force calculation for each step. |
| [leapfrog_dkd](#leapfrog_dkd) | Drift-kick-drift leapfrog: second order, one force calculation for each step. |
| [leapfrog_kdk_compensated](#leapfrog_kdk_compensated) | Kick-drift-kick leapfrog that keeps a running correction for each sum. |
| [yoshida4](#yoshida4) | Fourth-order triple-jump composition of the drift-kick-drift leapfrog. |
| [triple_jump6](#triple_jump6) | Sixth-order triple-jump composition built on `yoshida4`. |
| [triple_jump8](#triple_jump8) | Eighth-order triple-jump composition built on `triple_jump6`. |
| [suzuki4](#suzuki4) | Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog. |
| [suzuki6](#suzuki6) | Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog. |
| [to_jacobi](#to_jacobi) | Builds each coordinate from the balance point of the earlier bodies. |
| [from_jacobi](#from_jacobi) | Rebuilds the bodies one by one with the balance point of the earlier bodies. |
| [kepler_drift](#kepler_drift) | Solves the universal Kepler equation with Newton steps and applies the f and g functions. |
| [wisdom_holman](#wisdom_holman) | Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks. |
| [closest_pair](#closest_pair) | Compares the squared distance of every pair. |
| [linear_closest_approach](#linear_closest_approach) | Finds the minimum of the distance on a straight path, within the time window. |
| [linear_collision_time](#linear_collision_time) | Solves the quadratic equation for the distance between the centres on a straight path. |
| [merge_pair](#merge_pair) | Takes the mass-weighted average of the positions and of the velocities. |
| [changeover_weight](#changeover_weight) | Uses a smooth polynomial of the fifth degree between the two distances. |
| [changeover_weight_derivative](#changeover_weight_derivative) | Takes the exact slope of the same polynomial. |
| [mutual_hill_radius](#mutual_hill_radius) | Takes the mean orbit size times the cube root of the summed masses over three times the central mass. |
| [min_free_fall_time](#min_free_fall_time) | Takes the smallest pair time over all pairs with mass. |
| [min_crossing_time](#min_crossing_time) | Divides the distance of each pair by its relative speed and keeps the smallest. |
| [hill_radius](#hill_radius) | Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three. |
| [virial_ratio](#virial_ratio) | Divides twice the motion energy by the size of the pull energy. |
| [pair_semi_major_axis](#pair_semi_major_axis) | Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`. |
| [pair_eccentricity](#pair_eccentricity) | Takes the length of the eccentricity vector of the pair. |
| [min_pair_period](#min_pair_period) | Computes the Kepler period of each bound pair and keeps the smallest. |
| [add](#add) | Vector or step helper. |
| [sub](#sub) | Vector or step helper. |
| [scale](#scale) | Vector or step helper. |
| [dot](#dot) | Vector or step helper. |
| [cross](#cross) | Vector or step helper. |
| [norm](#norm) | Vector or step helper. |
| [kick](#kick) | Vector or step helper. |
| [drift](#drift) | Vector or step helper. |

### accelerations

**In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

**Call:**

```text
pub fn accelerations<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    softening: T,
    acc: &mut [[T; 3]],
) -> Result<(), Error>
```

`T: Float` means `T` is `f32` or `f64`. The trait is sealed: other types cannot implement it.
`Result<V, Error>` holds `Ok(V)` on success or `Err(Error)` on failure.
`Error` is a non-exhaustive enum. Match it with a fallback arm.
Its variants are `InvalidInput { name: &'static str, reason: &'static str }` and `NoValue { reason: &'static str }`.
`name` identifies the argument. `reason` explains the failure.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&[[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |
| `softening` | `T` | L | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. | Finite; obey the limits in the meaning column. |
| `acc` | `&mut [[T; 3]]` | L/t² | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. | Same body count; initial values do not matter. |

**Result:** `Result<(), Error>`. Units: acc: L/t². The pull on each body, written into `acc`, in length per time².

**Errors:**  `Error::InvalidInput`, in this order: `"mu"` (empty, or a value that is not finite or is below 0); `"pos"` (a length other than `mu.len()`, or a part that is not finite); `"acc"` (a length other than `mu.len()`); `"softening"` (not finite or below 0). `Error::NoValue`: two bodies at the same position with softening 0 (also when the squared distance underflows to 0), or an acceleration above the largest value of the type. On an error after the input checks, `acc` holds an unspecified value. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::accelerations;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
accelerations(&mu, &pos, 0.0, &mut acc)?;
println!("{acc:?}");
```

```text
[[0.001, 0.0, 0.0], [-1.0, 0.0, 0.0]]
```

**Method:** Adds up the pull of every other body on each body, pair by pair.

### energy

**In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

**Call:**

```text
pub fn energy<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
    softening: T,
) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&[[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |
| `vel` | `&[[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |
| `softening` | `T` | L | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. | Finite; obey the limits in the meaning column. |

**Result:** `Result<T, Error>`. Units: L⁵/t⁴. One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units.

**Errors:**  `Error::InvalidInput` for empty, nonfinite or negative `mu`, `pos` or `vel` with a wrong length or nonfinite component, or negative or nonfinite `softening`, checked in argument order. `Error::NoValue` for coincident unsoftened bodies (including squared-distance underflow to zero), or a nonfinite energy. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::energy;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
println!("{:?}", energy(&mu, &pos, &vel, 0.0)?);
```

```text
-0.0005
```

**Method:** Adds the motion energy of each body to the pull energy of each pair.

### momentum

**In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

**Call:**

```text
pub fn momentum<T: Float>(mu: &[T], vel: &[[T; 3]]) -> Result<[T; 3], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `vel` | `&[[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |

**Result:** `Result<[T; 3], Error>`. Units: L⁴/t³. Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³.

**Errors:**  `Error::InvalidInput` for empty, nonfinite or negative `mu`, then for `vel` with a wrong length or nonfinite component. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::momentum;
let mu = [1.0_f64, 1e-3];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
println!("{:?}", momentum(&mu, &vel)?);
```

```text
[0.0, 0.001, 0.0]
```

**Method:** Adds the mass times the velocity of every body.

### angular_momentum

**In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

**Call:**

```text
pub fn angular_momentum<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
) -> Result<[T; 3], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&[[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |
| `vel` | `&[[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |

**Result:** `Result<[T; 3], Error>`. Units: L⁵/t³. Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³.

**Errors:**  `Error::InvalidInput` for empty, nonfinite or negative `mu`, then for `pos` or `vel` with a wrong length or nonfinite component, in that order. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::angular_momentum;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
println!("{:?}", angular_momentum(&mu, &pos, &vel)?);
```

```text
[0.0, 0.0, 0.001]
```

**Method:** Adds the mass times the cross product of position and velocity of every body.

### center_of_mass

**In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

**Call:**

```text
pub fn center_of_mass<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
) -> Result<[[T; 3]; 2], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&[[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |
| `vel` | `&[[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |

**Result:** `Result<[[T; 3]; 2], Error>`. Units: entry 0: L; entry 1: L/t. Two triples: the balance point, then its velocity.

**Errors:**  `Error::InvalidInput` for empty, nonfinite or negative `mu`, then for `pos` or `vel` with a wrong length or nonfinite component, in that order. `Error::NoValue` if the total mass is zero (all bodies are test particles). 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::center_of_mass;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
println!("{:?}", center_of_mass(&mu, &pos, &vel)?);
```

```text
[[0.0009990009990009992, 0.0, 0.0], [0.0, 0.0009990009990009992, 0.0]]
```

**Method:** Takes the mass-weighted average of the positions and of the velocities.

### to_center_of_mass_frame

**In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

**Call:**

```text
pub fn to_center_of_mass_frame<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&mut [[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `vel` | `&mut [[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |

**Result:** `Result<(), Error>`. Units: written positions: L; written velocities: L/t; work acc: L/t². Nothing is returned. `pos` and `vel` hold the shifted values.

**Errors:**  `Error::InvalidInput` for empty, nonfinite or negative `mu`, then for `pos` or `vel` with a wrong length or nonfinite component, in that order. `Error::NoValue` if the total mass is zero. On any error both slices are unchanged. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::to_center_of_mass_frame;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
to_center_of_mass_frame(&mu, &mut pos, &mut vel)?;
println!("{pos:?}");
```

```text
[[-0.0009990009990009992, 0.0, 0.0], [0.999000999000999, 0.0, 0.0]]
```

**Method:** Subtracts the balance point from each position and its velocity from each velocity.

### moment_of_inertia

**In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

**Call:**

```text
pub fn moment_of_inertia<T: Float>(mu: &[T], pos: &[[T; 3]]) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&[[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |

**Result:** `Result<T, Error>`. Units: L⁵/t². One number, in length⁵ per time².

**Errors:** `Error::InvalidInput` for invalid `mu`, then invalid `pos`. `Error::NoValue` if the total mass is zero.

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::moment_of_inertia;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
println!("{:?}", moment_of_inertia(&mu, &pos)?);
```

```text
0.0009990009990009992
```

**Method:** Adds the mass times the squared distance from the balance point.

### moment_of_inertia_rate

**In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

**Call:**

```text
pub fn moment_of_inertia_rate<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&[[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |
| `vel` | `&[[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |

**Result:** `Result<T, Error>`. Units: L⁵/t³. One number, in length⁵ per time³.

**Errors:** `Error::InvalidInput` for invalid `mu`, then `pos`, then `vel`. `Error::NoValue` if the total mass is zero.

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::moment_of_inertia_rate;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
println!("{:?}", moment_of_inertia_rate(&mu, &pos, &vel)?);
```

```text
0.0
```

**Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### inertia_tensor

**In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

**Call:**

```text
pub fn inertia_tensor<T: Float>(mu: &[T], pos: &[[T; 3]]) -> Result<[[T; 3]; 3], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&[[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |

**Result:** `Result<[[T; 3]; 3], Error>`. Units: L⁵/t². A 3 by 3 table, in length⁵ per time².

**Errors:** `Error::InvalidInput` for invalid `mu`, then invalid `pos`. `Error::NoValue` if the total mass is zero.

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::inertia_tensor;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
println!("{:?}", inertia_tensor(&mu, &pos)?);
```

```text
[[0.0, 0.0, 0.0], [0.0, 0.0009990009990009992, 0.0], [0.0, 0.0, 0.0009990009990009992]]
```

**Method:** Builds the table from the offsets of the bodies from the balance point.

### leapfrog_kdk

**In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

**Call:**

```text
pub fn leapfrog_kdk<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&mut [[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `vel` | `&mut [[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `acc` | `&mut [[T; 3]]` | L/t² | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. | Same body count; initial values do not matter. |
| `softening` | `T` | L | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. | Finite; obey the limits in the meaning column. |
| `dt` | `T` | t | the length of one time step, in time units. It is finite. It may be 0 or negative. | Finite; signed. |
| `steps` | `u32` | count | how many steps to take, a whole number from 0 up. | 0 to u32::MAX. |

**Result:** `Result<(), Error>`. Units: written positions: L; written velocities: L/t; work acc: L/t². Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:**  `Error::InvalidInput` for empty, nonfinite or negative `mu`, mismatched slice lengths, nonfinite positions or velocities, negative or nonfinite softening, or nonfinite `dt`, checked in argument order (`acc`: length only). `Error::NoValue` from force evaluation for coincident unsoftened bodies, squared-distance underflow to zero, or nonfinite accelerations. State and scratch space may be partially advanced on an integration error. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::leapfrog_kdk;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
leapfrog_kdk(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 1)?;
println!("{pos:?}");
```

```text
[[5.0000000000000004e-8, 0.0, 0.0], [0.99995, 0.01, 0.0]]
```

**Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### leapfrog_dkd

**In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

**Call:**

```text
pub fn leapfrog_dkd<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&mut [[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `vel` | `&mut [[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `acc` | `&mut [[T; 3]]` | L/t² | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. | Same body count; initial values do not matter. |
| `softening` | `T` | L | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. | Finite; obey the limits in the meaning column. |
| `dt` | `T` | t | the length of one time step, in time units. It is finite. It may be 0 or negative. | Finite; signed. |
| `steps` | `u32` | count | how many steps to take, a whole number from 0 up. | 0 to u32::MAX. |

**Result:** `Result<(), Error>`. Units: written positions: L; written velocities: L/t; work acc: L/t². Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:**  `Error::InvalidInput` for empty, nonfinite or negative `mu`, mismatched slice lengths, nonfinite positions or velocities, negative or nonfinite softening, or nonfinite `dt`, checked in argument order (`acc`: length only). `Error::NoValue` from force evaluation for coincident unsoftened bodies, squared-distance underflow to zero, or nonfinite accelerations. State and scratch space may be partially advanced on an integration error. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::leapfrog_dkd;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
leapfrog_dkd(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 1)?;
println!("{pos:?}");
```

```text
[[4.999812505859205e-8, 2.4999062529296026e-10, 0.0], [0.9999500018749414, 0.009999750009374708, 0.0]]
```

**Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### leapfrog_kdk_compensated

**In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

**Call:**

```text
pub fn leapfrog_kdk_compensated<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    corr: (&mut [[T; 3]], &mut [[T; 3]]),
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&mut [[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `vel` | `&mut [[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `acc` | `&mut [[T; 3]]` | L/t² | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. | Same body count; initial values do not matter. |
| `corr` | `(&mut [[T; 3]], &mut [[T; 3]])` | L and L/t | two work lists of one `[x, y, z]` triple for each body. They hold the rounding loss. Start them at 0 and keep them between calls. | Same body count; finite corrections. |
| `softening` | `T` | L | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. | Finite; obey the limits in the meaning column. |
| `dt` | `T` | t | the length of one time step, in time units. It is finite. It may be 0 or negative. | Finite; signed. |
| `steps` | `u32` | count | how many steps to take, a whole number from 0 up. | 0 to u32::MAX. |

**Result:** `Result<(), Error>`. Units: written positions: L; written velocities: L/t; work acc: L/t². Nothing is returned. `pos`, `vel` and `corr` hold the new state.

**Errors:** Returns `Error::InvalidInput` for invalid inputs, including compensation arrays with wrong lengths or nonfinite components. Force evaluation errors propagate as `Error::NoValue`, as in `leapfrog_kdk`. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::leapfrog_kdk_compensated;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
let mut pos_c = [[0.0; 3]; 2];
let mut vel_c = [[0.0; 3]; 2];
leapfrog_kdk_compensated(&mu, &mut pos, &mut vel, &mut acc, (&mut pos_c, &mut vel_c), 0.0, 0.01, 1)?;
println!("{pos:?}");
```

```text
[[5.0000000000000004e-8, 0.0, 0.0], [0.99995, 0.01, 0.0]]
```

**Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### yoshida4

**In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

**Call:**

```text
pub fn yoshida4<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&mut [[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `vel` | `&mut [[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `acc` | `&mut [[T; 3]]` | L/t² | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. | Same body count; initial values do not matter. |
| `softening` | `T` | L | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. | Finite; obey the limits in the meaning column. |
| `dt` | `T` | t | the length of one time step, in time units. It is finite. It may be 0 or negative. | Finite; signed. |
| `steps` | `u32` | count | how many steps to take, a whole number from 0 up. | 0 to u32::MAX. |

**Result:** `Result<(), Error>`. Units: written positions: L; written velocities: L/t; work acc: L/t². Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:**  `Error::InvalidInput` for empty, nonfinite or negative `mu`, mismatched slice lengths, nonfinite positions or velocities, negative or nonfinite softening, or nonfinite `dt`, checked in argument order (`acc`: length only). `Error::NoValue` from a force evaluation for coincident unsoftened bodies, squared-distance underflow to zero, or nonfinite accelerations. State and scratch space may be partially advanced on an integration error. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::yoshida4;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
yoshida4(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 1)?;
println!("{pos:?}");
```

```text
[[4.999958390099726e-8, 1.6667436396682286e-10, 0.0], [0.9999500004160988, 0.009999833325636032, 0.0]]
```

**Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### triple_jump6

**In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

**Call:**

```text
pub fn triple_jump6<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&mut [[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `vel` | `&mut [[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `acc` | `&mut [[T; 3]]` | L/t² | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. | Same body count; initial values do not matter. |
| `softening` | `T` | L | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. | Finite; obey the limits in the meaning column. |
| `dt` | `T` | t | the length of one time step, in time units. It is finite. It may be 0 or negative. | Finite; signed. |
| `steps` | `u32` | count | how many steps to take, a whole number from 0 up. | 0 to u32::MAX. |

**Result:** `Result<(), Error>`. Units: written positions: L; written velocities: L/t; work acc: L/t². Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:**  `Error::InvalidInput` for empty, nonfinite or negative `mu`, mismatched slice lengths, nonfinite positions or velocities, negative or nonfinite softening, or nonfinite `dt`, checked in argument order (`acc`: length only). `Error::NoValue` from a force evaluation for coincident unsoftened bodies, squared-distance underflow to zero, or nonfinite accelerations. State and scratch space may be partially advanced on an integration error. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::triple_jump6;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
triple_jump6(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 1)?;
println!("{pos:?}");
```

```text
[[4.999958416792945e-8, 1.666658417999262e-10, 0.0], [0.9999500004158323, 0.009999833334158204, 0.0]]
```

**Method:** Sixth-order triple-jump composition built on `yoshida4`.

### triple_jump8

**In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

**Call:**

```text
pub fn triple_jump8<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&mut [[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `vel` | `&mut [[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `acc` | `&mut [[T; 3]]` | L/t² | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. | Same body count; initial values do not matter. |
| `softening` | `T` | L | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. | Finite; obey the limits in the meaning column. |
| `dt` | `T` | t | the length of one time step, in time units. It is finite. It may be 0 or negative. | Finite; signed. |
| `steps` | `u32` | count | how many steps to take, a whole number from 0 up. | 0 to u32::MAX. |

**Result:** `Result<(), Error>`. Units: written positions: L; written velocities: L/t; work acc: L/t². Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:**  `Error::InvalidInput` for empty, nonfinite or negative `mu`, mismatched slice lengths, nonfinite positions or velocities, negative or nonfinite softening, or nonfinite `dt`, checked in argument order (`acc`: length only). `Error::NoValue` from a force evaluation for coincident unsoftened bodies, squared-distance underflow to zero, or nonfinite accelerations. State and scratch space may be partially advanced on an integration error. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::triple_jump8;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
triple_jump8(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 1)?;
println!("{pos:?}");
```

```text
[[4.9999584168024984e-8, 1.6666584000228703e-10, 0.0], [0.9999500004158317, 0.009999833334160003, 0.0]]
```

**Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### suzuki4

**In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

**Call:**

```text
pub fn suzuki4<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&mut [[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `vel` | `&mut [[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `acc` | `&mut [[T; 3]]` | L/t² | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. | Same body count; initial values do not matter. |
| `softening` | `T` | L | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. | Finite; obey the limits in the meaning column. |
| `dt` | `T` | t | the length of one time step, in time units. It is finite. It may be 0 or negative. | Finite; signed. |
| `steps` | `u32` | count | how many steps to take, a whole number from 0 up. | 0 to u32::MAX. |

**Result:** `Result<(), Error>`. Units: written positions: L; written velocities: L/t; work acc: L/t². Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:** Returns `Error::InvalidInput` for invalid arguments, in `yoshida4` order. Returns `Error::NoValue` on failed forces; state and scratch may be partially advanced.

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::suzuki4;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
suzuki4(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 1)?;
println!("{pos:?}");
```

```text
[[4.999958416312028e-8, 1.666661131138877e-10, 0.0], [0.9999500004158368, 0.009999833333886883, 0.0]]
```

**Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### suzuki6

**In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

**Call:**

```text
pub fn suzuki6<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&mut [[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `vel` | `&mut [[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `acc` | `&mut [[T; 3]]` | L/t² | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. | Same body count; initial values do not matter. |
| `softening` | `T` | L | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. | Finite; obey the limits in the meaning column. |
| `dt` | `T` | t | the length of one time step, in time units. It is finite. It may be 0 or negative. | Finite; signed. |
| `steps` | `u32` | count | how many steps to take, a whole number from 0 up. | 0 to u32::MAX. |

**Result:** `Result<(), Error>`. Units: written positions: L; written velocities: L/t; work acc: L/t². Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:** The validation order, errors and partial updates follow `suzuki4`.

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::suzuki6;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
suzuki6(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 1)?;
println!("{pos:?}");
```

```text
[[4.9999584168024984e-8, 1.6666584000194753e-10, 0.0], [0.9999500004158323, 0.009999833334159996, 0.0]]
```

**Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### to_jacobi

**In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

**Call:**

```text
pub fn to_jacobi<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
    out_pos: &mut [[T; 3]],
    out_vel: &mut [[T; 3]],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. The first value is above 0. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&[[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |
| `vel` | `&[[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |
| `out_pos` | `&mut [[T; 3]]` | L | a work list for the result, one triple for each body. `out_vel`: the same for velocity. | Same body count; initial values do not matter. |
| `out_vel` | `&mut [[T; 3]]` | L/t | a work list for the result, one triple for each body. `out_vel`: the same for velocity. | Same body count; initial values do not matter. |

**Result:** `Result<(), Error>`. Units: written positions: L; written velocities: L/t; work acc: L/t². Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system.

**Errors:**  `Error::InvalidInput`, checked in order: `mu` must be nonempty, finite, nonnegative, with its first value positive; `pos` and `vel` must be finite with one entry per body; `out_pos` and `out_vel` must have one entry per body. `Error::NoValue` if arithmetic produces a nonfinite coordinate or total mass. After an arithmetic error the output slices hold unspecified values. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::to_jacobi;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut out_pos = [[0.0; 3]; 2];
let mut out_vel = [[0.0; 3]; 2];
to_jacobi(&mu, &pos, &vel, &mut out_pos, &mut out_vel)?;
println!("{out_pos:?}");
```

```text
[[0.0009990009990009992, 0.0, 0.0], [1.0, 0.0, 0.0]]
```

**Method:** Builds each coordinate from the balance point of the earlier bodies.

### from_jacobi

**In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

**Call:**

```text
pub fn from_jacobi<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
    out_pos: &mut [[T; 3]],
    out_vel: &mut [[T; 3]],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. The first value is above 0. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&[[T; 3]]` | L | the Jacobi positions from `to_jacobi`. `vel`: the Jacobi velocities. | One entry per body; same length as the system. |
| `vel` | `&[[T; 3]]` | L/t | the Jacobi positions from `to_jacobi`. `vel`: the Jacobi velocities. | One entry per body; same length as the system. |
| `out_pos` | `&mut [[T; 3]]` | L | a work list for the result, one triple for each body. `out_vel`: the same for velocity. | Same body count; initial values do not matter. |
| `out_vel` | `&mut [[T; 3]]` | L/t | a work list for the result, one triple for each body. `out_vel`: the same for velocity. | Same body count; initial values do not matter. |

**Result:** `Result<(), Error>`. Units: written positions: L; written velocities: L/t; work acc: L/t². Nothing is returned. `out_pos` and `out_vel` hold the body coordinates.

**Errors:**  `Error::InvalidInput`, checked in order: `mu` must be nonempty, finite, nonnegative, with its first value positive; Jacobi inputs `pos` and `vel` must be finite with one entry per body; `out_pos` and `out_vel` must have one entry per body. `Error::NoValue` if arithmetic produces a nonfinite coordinate or total mass. After an arithmetic error the outputs are unspecified. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::from_jacobi;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut out_pos = [[0.0; 3]; 2];
let mut out_vel = [[0.0; 3]; 2];
from_jacobi(&mu, &pos, &vel, &mut out_pos, &mut out_vel)?;
println!("{out_pos:?}");
```

```text
[[-0.0009990009990009992, 0.0, 0.0], [0.999000999000999, 0.0, 0.0]]
```

**Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### kepler_drift

**In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

**Call:**

```text
pub fn kepler_drift<T: Float>(
    gm: T,
    pos: [T; 3],
    vel: [T; 3],
    dt: T,
) -> Result<[[T; 3]; 2], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gm` | `T` | L³/t² | the gravity constant times the sum of the two masses. It is finite and above 0. | Finite; obey the limits in the meaning column. |
| `pos` | `[T; 3]` | L | the start position of one body relative to the other. It is finite and not all zero. | Finite; obey the limits in the meaning column. |
| `vel` | `[T; 3]` | L/t | the start relative velocity. It is finite. | Finite; obey the limits in the meaning column. |
| `dt` | `T` | t | the time to move on, in time units. It is finite. It may be negative. | Finite; signed. |

**Result:** `Result<[[T; 3]; 2], Error>`. Units: entry 0: L; entry 1: L/t. Two triples: the new relative position and the new relative velocity.

**Errors:**  `Error::InvalidInput` if `gm` is nonfinite or nonpositive, `pos` is nonfinite or zero, `vel` is nonfinite, or `dt` is nonfinite, checked in that order. `Error::NoValue` if 50 Newton updates do not converge, or if intermediate arithmetic or the resulting state has no finite value. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::kepler_drift;
println!("{:?}", kepler_drift(1.0_f64, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.01)?);
```

```text
[[0.9999500004166653, 0.009999833334166664, 0.0], [-0.009999833334166664, 0.9999500004166653, 0.0]]
```

**Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### wisdom_holman

**In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

**Call:**

```text
pub fn wisdom_holman<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    jpos: &mut [[T; 3]],
    jvel: &mut [[T; 3]],
    dt: T,
    steps: u32,
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. The first value is above 0. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&mut [[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `vel` | `&mut [[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. | One entry per body; same length as the system. |
| `acc` | `&mut [[T; 3]]` | L/t² | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. | Same body count; initial values do not matter. |
| `jpos` | `&mut [[T; 3]]` | L | work lists for Jacobi positions and velocities, one triple for each body. | Same body count; initial values do not matter. |
| `jvel` | `&mut [[T; 3]]` | L/t | work lists for Jacobi positions and velocities, one triple for each body. | Same body count; initial values do not matter. |
| `dt` | `T` | t | the length of one time step, in time units. It is finite. It may be 0 or negative. | Finite; signed. |
| `steps` | `u32` | count | how many steps to take, a whole number from 0 up. | 0 to u32::MAX. |

**Result:** `Result<(), Error>`. Units: written positions: L; written velocities: L/t; work acc: L/t². Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:** `Error::InvalidInput` checks masses, positions, velocities, acceleration length, finite time, Jacobi scratch lengths, then positive central mass, in that order. `Error::NoValue` covers singularities, nonfinite arithmetic and inner failures; state may be partially advanced. Initial validation failures leave state unchanged.

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::wisdom_holman;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
let mut jpos = [[0.0; 3]; 2];
let mut jvel = [[0.0; 3]; 2];
wisdom_holman(&mu, &mut pos, &mut vel, &mut acc, &mut jpos, &mut jvel, 0.01, 1)?;
println!("{pos:?}");
```

```text
[[4.999958416805443e-8, 1.6666584000014505e-10, 0.0], [0.9999500004158319, 0.00999983333416, 0.0]]
```

**Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### closest_pair

**In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

**Call:**

```text
pub fn closest_pair<T: Float>(pos: &[[T; 3]]) -> Result<(usize, usize, T), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pos` | `&[[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list holds at least two bodies. | One entry per body; same length as the system. |

**Result:** `Result<(usize, usize, T), Error>`. Units: i, j: indices; distance: L. The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie.

**Errors:**  `Error::InvalidInput` for `"pos"` when a component is not finite or fewer than two bodies are supplied. `Error::NoValue` when the minimum distance is not finite. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::closest_pair;
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
println!("{:?}", closest_pair(&pos)?);
```

```text
(0, 1, 1.0)
```

**Method:** Compares the squared distance of every pair.

### linear_closest_approach

**In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

**Call:**

```text
pub fn linear_closest_approach<T: Float>(
    r1: [T; 3],
    v1: [T; 3],
    r2: [T; 3],
    v2: [T; 3],
    dt: T,
) -> Result<[T; 2], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `[T; 3]` | L | the positions of the two bodies. Each is finite. | Finite; obey the limits in the meaning column. |
| `v1` | `[T; 3]` | L/t | their velocities. Each is finite. | Finite; obey the limits in the meaning column. |
| `r2` | `[T; 3]` | L | the positions of the two bodies. Each is finite. | Finite; obey the limits in the meaning column. |
| `v2` | `[T; 3]` | L/t | their velocities. Each is finite. | Finite; obey the limits in the meaning column. |
| `dt` | `T` | t | the length of time to look at. It is finite and at least 0. | Finite and nonnegative. |

**Result:** `Result<[T; 2], Error>`. Units: entry 0: t; entry 1: L. Two numbers: the time of the closest pass, and the distance then.

**Errors:**  `Error::InvalidInput` for a nonfinite component, checked in order `"r1"`, `"v1"`, `"r2"`, `"v2"`, then for `"dt"` when it is not finite or is negative. `Error::NoValue` when the resulting time or distance is not finite. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::linear_closest_approach;
println!("{:?}", linear_closest_approach([0.0_f64; 3], [0.0; 3], [2.0, 0.0, 0.0], [-1.0, 0.0, 0.0], 3.0)?);
```

```text
[2.0, 0.0]
```

**Method:** Finds the minimum of the distance on a straight path, within the time window.

### linear_collision_time

**In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

**Call:**

```text
pub fn linear_collision_time<T: Float>(
    r1: [T; 3],
    v1: [T; 3],
    r2: [T; 3],
    v2: [T; 3],
    radius_sum: T,
    dt: T,
) -> Result<Option<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `[T; 3]` | L | the positions of the centres. Each is finite. | Finite; obey the limits in the meaning column. |
| `v1` | `[T; 3]` | L/t | their velocities. Each is finite. | Finite; obey the limits in the meaning column. |
| `r2` | `[T; 3]` | L | the positions of the centres. Each is finite. | Finite; obey the limits in the meaning column. |
| `v2` | `[T; 3]` | L/t | their velocities. Each is finite. | Finite; obey the limits in the meaning column. |
| `radius_sum` | `T` | L | the sum of the two radii. It is finite and at least 0. | Finite; obey the limits in the meaning column. |
| `dt` | `T` | t | the length of time to look at. It is finite and at least 0. | Finite and nonnegative. |

**Result:** `Result<Option<T>, Error>`. Units: t. The time of the first touch, or no value (`None`) when they do not touch within `dt`.

**Errors:**  Returns `Error::InvalidInput` for invalid vectors, `radius_sum`, or `dt`, in argument order, and `Error::NoValue` if an intermediate result is not finite. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::linear_collision_time;
println!("{:?}", linear_collision_time([0.0_f64; 3], [0.0; 3], [2.0, 0.0, 0.0], [-1.0, 0.0, 0.0], 0.5, 3.0)?);
```

```text
Some(1.5)
```

**Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### merge_pair

**In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

**Call:**

```text
pub fn merge_pair<T: Float>(
    mu1: T,
    r1: [T; 3],
    v1: [T; 3],
    mu2: T,
    r2: [T; 3],
    v2: [T; 3],
) -> Result<(T, [T; 3], [T; 3]), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu1` | `T` | L³/t² | the mass of each body times `G`. Each is finite and at least 0. At least one is above 0. | Finite; obey the limits in the meaning column. |
| `r1` | `[T; 3]` | L | the positions. Each is finite. | Finite; obey the limits in the meaning column. |
| `v1` | `[T; 3]` | L/t | the velocities. Each is finite. | Finite; obey the limits in the meaning column. |
| `mu2` | `T` | L³/t² | the mass of each body times `G`. Each is finite and at least 0. At least one is above 0. | Finite; obey the limits in the meaning column. |
| `r2` | `[T; 3]` | L | the positions. Each is finite. | Finite; obey the limits in the meaning column. |
| `v2` | `[T; 3]` | L/t | the velocities. Each is finite. | Finite; obey the limits in the meaning column. |

**Result:** `Result<(T, [T; 3], [T; 3]), Error>`. Units: entry 0: L³/t²; entry 1: L; entry 2: L/t. Three values: the joined mass times `G`, the new position and the new velocity.

**Errors:**  Returns `Error::InvalidInput` for a nonfinite vector or a negative/nonfinite mass parameter, and `Error::NoValue` when the total mass parameter is zero or nonfinite. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::merge_pair;
println!("{:?}", merge_pair(1.0_f64, [0.0; 3], [0.0; 3], 0.001, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])?);
```

```text
(1.001, [0.0009990009990009992, 0.0, 0.0], [0.0, 0.0009990009990009992, 0.0])
```

**Method:** Takes the mass-weighted average of the positions and of the velocities.

### changeover_weight

**In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

**Call:**

```text
pub fn changeover_weight<T: Float>(r: T, r_crit: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `T` | L | the distance between the bodies. It is finite and at least 0. | Finite; obey the limits in the meaning column. |
| `r_crit` | `T` | L | the distance where the weight reaches 1. It is finite and above 0. | Finite; obey the limits in the meaning column. |

**Result:** `Result<T, Error>`. Units: 1. One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`.

**Errors:**  Returns `Error::InvalidInput` when `r` is nonfinite or negative, or `r_crit` is nonfinite or nonpositive. Returns `Error::NoValue` if the result is nonfinite. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::changeover_weight;
println!("{:?}", changeover_weight(0.55_f64, 1.0)?);
```

```text
0.5000000000000001
```

**Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### changeover_weight_derivative

**In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

**Call:**

```text
pub fn changeover_weight_derivative<T: Float>(r: T, r_crit: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `T` | L | the distance between the bodies. It is finite and at least 0. | Finite; obey the limits in the meaning column. |
| `r_crit` | `T` | L | the distance where the weight reaches 1. It is finite and above 0. | Finite; obey the limits in the meaning column. |

**Result:** `Result<T, Error>`. Units: 1/L. One number: the slope, per length unit.

**Errors:**  Returns `Error::InvalidInput` for invalid radii, and `Error::NoValue` if the derivative is nonfinite. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::changeover_weight_derivative;
println!("{:?}", changeover_weight_derivative(0.55_f64, 1.0)?);
```

```text
2.0833333333333335
```

**Method:** Takes the exact slope of the same polynomial.

### mutual_hill_radius

**In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

**Call:**

```text
pub fn mutual_hill_radius<T: Float>(
    a1: T,
    a2: T,
    mu1: T,
    mu2: T,
    mu_central: T,
) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a1` | `T` | L | the orbit sizes (semi-major axes) of the two bodies. Each is finite and above 0. | Finite; obey the limits in the meaning column. |
| `a2` | `T` | L | the orbit sizes (semi-major axes) of the two bodies. Each is finite and above 0. | Finite; obey the limits in the meaning column. |
| `mu1` | `T` | L³/t² | the mass of each body times `G`. Each is finite and at least 0. | Finite; obey the limits in the meaning column. |
| `mu2` | `T` | L³/t² | the mass of each body times `G`. Each is finite and at least 0. | Finite; obey the limits in the meaning column. |
| `mu_central` | `T` | L³/t² | the mass of the central body times `G`. It is finite and above 0. | Finite; obey the limits in the meaning column. |

**Result:** `Result<T, Error>`. Units: L. One length.

**Errors:**  Returns `Error::InvalidInput` for a nonpositive/nonfinite semimajor axis or central parameter, or negative/nonfinite body parameters. Returns `Error::NoValue` if the computed radius is nonfinite. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::mutual_hill_radius;
println!("{:?}", mutual_hill_radius(1.0_f64, 1.5, 3e-6, 3.2e-7, 1.0)?);
```

```text
0.012929516637508486
```

**Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### min_free_fall_time

**In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

**Call:**

```text
pub fn min_free_fall_time<T: Float>(mu: &[T], pos: &[[T; 3]]) -> Result<T, Error>
//! pub fn min_crossing_time<T: Float>(pos: &[[T; 3]], vel: &[[T; 3]]) -> Result<T, Error>
//! pub fn hill_radius<T: Float>(a: T, e: T, mu_body: T, mu_central: T) -> Result<T, Error>
//! pub fn virial_ratio<T: Float>(mu: &[T], pos: &[[T; 3]], vel: &[[T; 3]], softening: T) -> Result<T, Error>
//! ```
//!
//! Inputs, checked first in this order (helpers of `src/error.rs`):
//! `min_free_fall_time`: `check_mu(mu)`, `check_vectors("pos", pos, n)`.
//! `min_crossing_time`: `pos` not empty and each part finite (`invalid("pos", ..)`), then
//! `check_vectors("vel", vel, pos.len())`.
//! `hill_radius`: `a` finite and > 0 (`"a"`); `e` finite, `0 <= e < 1` (`"e"`); `mu_body`
//! finite and >= 0 (`"mu_body"`); `mu_central` finite and > 0 (`"mu_central"`).
//! `virial_ratio`: `check_mu`, `check_vectors("pos", ..)`, `check_vectors("vel", ..)`,
//! `check_softening`.
//!
//! Method (design point N12 of `PLAN.md`; the fixtures were measured with this operation
//! order; pairs `(i, j > i)` in order, `dot` and `sub` of `crate::vector`):
//!
//! 1. `min_free_fall_time`: for each pair with `m = mu[i] + mu[j] > 0`: `d = sub(pos[j],
//!    pos[i])`, `r = sqrt(dot(d, d))`, `t = r * sqrt(r / m)` (that is `sqrt(r^3 / m)` without
//!    the overflow of `r^3`); the smallest `t`. No such pair (fewer than 2 bodies, or only test
//!    particles): `Error::NoValue`.
//! 2. `min_crossing_time`: for each pair: `dv = sub(vel[j], vel[i])`, `w = dot(dv, dv)`; when
//!    `w > 0`: `dr = sub(pos[j], pos[i])`, `t = sqrt(dot(dr, dr) / w)`; the smallest `t`. No
//!    pair with `w > 0`: `Error::NoValue`.
//! 3. `hill_radius`: `q = mu_body / (T::from(3) * mu_central)`, `(a * (1 - e)) * cbrt(q)` (the
//!    Hill radius at the periapsis distance).
//! 4. `virial_ratio`: `2 K / |W|` = `k2 / pot` with `k2 = k2 + mu[i] * dot(v, v)` in body order
//!    and `pot = pot + (mu[i] * mu[j]) / sqrt(d2)` as in `crate::gravity::energy` (same `d2`
//!    with the softening; `d2` not above 0 gives `Error::NoValue`). `pot == 0` (test with
//!    `!(pot > 0)`) gives `Error::NoValue`.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, the functions of the same
//! names; result vector `[value]`. `hill_radius`: no system, `args` = `a,e,mu_body,mu_central`.
//! `virial_ratio`: `args` = `softening`.

use crate::error::{Error, check_mu, check_softening, check_vectors, invalid, no_value};
use crate::float::Float;
use crate::vector::{dot, norm, scale, sub};

/// The smallest pair time `r * sqrt(r / (mu_i + mu_j))` over pairs with positive total mass.
///
/// # Usage
///
/// Use this gravitational time scale to help choose a step; use [`min_crossing_time`]
/// for a scale based on relative velocities instead. The result is in time units `t`.
/// Supply `mu = G m` in `L^3 / t^2`, not masses alone, and `pos` in the same length unit `L`.
/// `mu` must be nonempty, finite and nonnegative; `pos` must have the same length
/// with finite components. Zero `mu` denotes a test particle.
/// Coincident bodies give zero, which is not a usable positive step size.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty `mu`, nonfinite or negative `mu` values, a
/// `pos` length mismatch, or nonfinite position components, checked in that order.
/// [`Error::NoValue`] when fewer than two bodies or only test particles leave no
/// pair with positive total mass, a pair time is NaN, or the minimum is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::min_free_fall_time;
/// let t = min_free_fall_time(&[1.0_f64; 2], &[[0.0; 3], [2.0, 0.0, 0.0]])?;
/// assert!((t - 2.0).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
///
/// # See also
///
/// [`min_crossing_time`] uses relative velocities; [`hill_radius`] gives a periapsis length scale.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` in `L`; the result in `t`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body. At least
/// one pair has positive total `mu`.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so squares and
/// products of large inputs reach infinity sooner in `f32`; the `# Errors` section names the
/// nonfinite results that are reported as `Error::NoValue`.
pub fn min_free_fall_time<T: Float>(mu: &[T], pos: &[[T; 3]]) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&[[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |

**Result:** `Result<T, Error>
//! pub fn min_crossing_time<T: Float>(pos: &[[T; 3]], vel: &[[T; 3]]) -> Result<T, Error>
//! pub fn hill_radius<T: Float>(a: T, e: T, mu_body: T, mu_central: T) -> Result<T, Error>
//! pub fn virial_ratio<T: Float>(mu: &[T], pos: &[[T; 3]], vel: &[[T; 3]], softening: T) -> Result<T, Error>
//! ```
//!
//! Inputs, checked first in this order (helpers of `src/error.rs`):
//! `min_free_fall_time`: `check_mu(mu)`, `check_vectors("pos", pos, n)`.
//! `min_crossing_time`: `pos` not empty and each part finite (`invalid("pos", ..)`), then
//! `check_vectors("vel", vel, pos.len())`.
//! `hill_radius`: `a` finite and > 0 (`"a"`); `e` finite, `0 <= e < 1` (`"e"`); `mu_body`
//! finite and >= 0 (`"mu_body"`); `mu_central` finite and > 0 (`"mu_central"`).
//! `virial_ratio`: `check_mu`, `check_vectors("pos", ..)`, `check_vectors("vel", ..)`,
//! `check_softening`.
//!
//! Method (design point N12 of `PLAN.md`; the fixtures were measured with this operation
//! order; pairs `(i, j > i)` in order, `dot` and `sub` of `crate::vector`):
//!
//! 1. `min_free_fall_time`: for each pair with `m = mu[i] + mu[j] > 0`: `d = sub(pos[j],
//!    pos[i])`, `r = sqrt(dot(d, d))`, `t = r * sqrt(r / m)` (that is `sqrt(r^3 / m)` without
//!    the overflow of `r^3`); the smallest `t`. No such pair (fewer than 2 bodies, or only test
//!    particles): `Error::NoValue`.
//! 2. `min_crossing_time`: for each pair: `dv = sub(vel[j], vel[i])`, `w = dot(dv, dv)`; when
//!    `w > 0`: `dr = sub(pos[j], pos[i])`, `t = sqrt(dot(dr, dr) / w)`; the smallest `t`. No
//!    pair with `w > 0`: `Error::NoValue`.
//! 3. `hill_radius`: `q = mu_body / (T::from(3) * mu_central)`, `(a * (1 - e)) * cbrt(q)` (the
//!    Hill radius at the periapsis distance).
//! 4. `virial_ratio`: `2 K / |W|` = `k2 / pot` with `k2 = k2 + mu[i] * dot(v, v)` in body order
//!    and `pot = pot + (mu[i] * mu[j]) / sqrt(d2)` as in `crate::gravity::energy` (same `d2`
//!    with the softening; `d2` not above 0 gives `Error::NoValue`). `pot == 0` (test with
//!    `!(pot > 0)`) gives `Error::NoValue`.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, the functions of the same
//! names; result vector `[value]`. `hill_radius`: no system, `args` = `a,e,mu_body,mu_central`.
//! `virial_ratio`: `args` = `softening`.

use crate::error::{Error, check_mu, check_softening, check_vectors, invalid, no_value};
use crate::float::Float;
use crate::vector::{dot, norm, scale, sub};

/// The smallest pair time `r * sqrt(r / (mu_i + mu_j))` over pairs with positive total mass.
///
/// # Usage
///
/// Use this gravitational time scale to help choose a step; use [`min_crossing_time`]
/// for a scale based on relative velocities instead. The result is in time units `t`.
/// Supply `mu = G m` in `L^3 / t^2`, not masses alone, and `pos` in the same length unit `L`.
/// `mu` must be nonempty, finite and nonnegative; `pos` must have the same length
/// with finite components. Zero `mu` denotes a test particle.
/// Coincident bodies give zero, which is not a usable positive step size.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty `mu`, nonfinite or negative `mu` values, a
/// `pos` length mismatch, or nonfinite position components, checked in that order.
/// [`Error::NoValue`] when fewer than two bodies or only test particles leave no
/// pair with positive total mass, a pair time is NaN, or the minimum is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::min_free_fall_time;
/// let t = min_free_fall_time(&[1.0_f64; 2], &[[0.0; 3], [2.0, 0.0, 0.0]])?;
/// assert!((t - 2.0).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
///
/// # See also
///
/// [`min_crossing_time`] uses relative velocities; [`hill_radius`] gives a periapsis length scale.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` in `L`; the result in `t`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body. At least
/// one pair has positive total `mu`.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so squares and
/// products of large inputs reach infinity sooner in `f32`; the `# Errors` section names the
/// nonfinite results that are reported as `Error::NoValue`.
pub fn min_free_fall_time<T: Float>(mu: &[T], pos: &[[T; 3]]) -> Result<T, Error>`. Units: t. One time. It is 0 when two bodies sit at the same place.

**Errors:** 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::min_free_fall_time;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
println!("{:?}", min_free_fall_time(&mu, &pos)?);
```

```text
0.9995003746877733
```

**Method:** Takes the smallest pair time over all pairs with mass.

### min_crossing_time

**In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

**Call:**

```text
pub fn min_crossing_time<T: Float>(pos: &[[T; 3]], vel: &[[T; 3]]) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pos` | `&[[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list holds at least one body. | One entry per body; same length as the system. |
| `vel` | `&[[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `pos`. | One entry per body; same length as the system. |

**Result:** `Result<T, Error>`. Units: t. One time.

**Errors:**  `Error::InvalidInput` for empty `pos` or nonfinite position components, then for a `vel` length mismatch or nonfinite velocity components. `Error::NoValue` when no pair has positive squared relative speed (including fewer than two bodies or underflow to zero), a pair time is NaN, or the minimum is nonfinite. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::min_crossing_time;
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
println!("{:?}", min_crossing_time(&pos, &vel)?);
```

```text
1.0
```

**Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### hill_radius

**In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

**Call:**

```text
pub fn hill_radius<T: Float>(a: T, e: T, mu_body: T, mu_central: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | L | the orbit size (semi-major axis). It is finite and above 0. | Finite; obey the limits in the meaning column. |
| `e` | `T` | 1 | the orbit shape (eccentricity). It is finite, at least 0 and below 1. | Finite; obey the limits in the meaning column. |
| `mu_body` | `T` | L³/t² | the body mass times `G`. It is finite and at least 0. | Finite; obey the limits in the meaning column. |
| `mu_central` | `T` | L³/t² | the central mass times `G`. It is finite and above 0. | Finite; obey the limits in the meaning column. |

**Result:** `Result<T, Error>`. Units: L. One length. It is 0 for a body with no mass.

**Errors:**  `Error::InvalidInput` for nonfinite or nonpositive `a`, nonfinite `e` or `e` outside `[0, 1)`, nonfinite or negative `mu_body`, or nonfinite or nonpositive `mu_central`, checked in that order. `Error::NoValue` when arithmetic produces a nonfinite radius. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::hill_radius;
println!("{:?}", hill_radius(1.0_f64, 0.0167, 3e-6, 1.0)?);
```

```text
0.009833
```

**Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### virial_ratio

**In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

**Call:**

```text
pub fn virial_ratio<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
    softening: T,
) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&[[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |
| `vel` | `&[[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |
| `softening` | `T` | L | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. | Finite; obey the limits in the meaning column. |

**Result:** `Result<T, Error>`. Units: 1. One number without unit.

**Errors:**  `Error::InvalidInput` for empty `mu` or nonfinite or negative `mu` values, mismatched `pos` or `vel` lengths or nonfinite components, then nonfinite or negative `softening`, checked in argument order. `Error::NoValue` for a squared softened distance not above zero (including coincidence with zero softening or underflow), a potential sum not above zero (including a single body or only test particles), or a nonfinite ratio. 

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::virial_ratio;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
println!("{:?}", virial_ratio(&mu, &pos, &vel, 0.0)?);
```

```text
1.0
```

**Method:** Divides twice the motion energy by the size of the pull energy.

### pair_semi_major_axis

**In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

**Call:**

```text
pub fn pair_semi_major_axis<T: Float>(mu_pair: T, dr: [T; 3], dv: [T; 3]) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu_pair` | `T` | L³/t² | the gravity constant times the sum of the two masses. It is finite and above 0. | Finite; obey the limits in the meaning column. |
| `dr` | `[T; 3]` | L | the relative position of the two bodies. It is finite and not all zero. | Finite; obey the limits in the meaning column. |
| `dv` | `[T; 3]` | L/t | the relative velocity. It is finite. | Finite; obey the limits in the meaning column. |

**Result:** `Result<T, Error>`. Units: L. One length. It is positive for a bound pair and negative for a free pair.

**Errors:** `Error::InvalidInput` for invalid `mu_pair`, `dr`, then `dv` in that order. `Error::NoValue` for zero reciprocal axis or unrepresentable intermediate or result.

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::pair_semi_major_axis;
println!("{:?}", pair_semi_major_axis(1.0_f64, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])?);
```

```text
1.0
```

**Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### pair_eccentricity

**In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

**Call:**

```text
pub fn pair_eccentricity<T: Float>(mu_pair: T, dr: [T; 3], dv: [T; 3]) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu_pair` | `T` | L³/t² | the gravity constant times the sum of the two masses. It is finite and above 0. | Finite; obey the limits in the meaning column. |
| `dr` | `[T; 3]` | L | the relative position of the two bodies. It is finite and not all zero. | Finite; obey the limits in the meaning column. |
| `dv` | `[T; 3]` | L/t | the relative velocity. It is finite. | Finite; obey the limits in the meaning column. |

**Result:** `Result<T, Error>`. Units: 1. One number without unit.

**Errors:** `Error::InvalidInput` for invalid `mu_pair`, `dr`, then `dv` in that order. `Error::NoValue` for unrepresentable radius, intermediate arithmetic or result.

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::pair_eccentricity;
println!("{:?}", pair_eccentricity(1.0_f64, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])?);
```

```text
0.0
```

**Method:** Takes the length of the eccentricity vector of the pair.

### min_pair_period

**In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

**Call:**

```text
pub fn min_pair_period<T: Float>(mu: &[T], pos: &[[T; 3]], vel: &[[T; 3]]) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `&[T]` | L³/t² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. | Nonempty; finite and nonnegative. Zero is a test particle. |
| `pos` | `&[[T; 3]]` | L | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |
| `vel` | `&[[T; 3]]` | L/t | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. | One entry per body; same length as the system. |

**Result:** `Result<T, Error>`. Units: t. One time.

**Errors:** `Error::InvalidInput` for invalid `mu`, `pos`, then `vel` in that order. `Error::NoValue` for no bound pair, zero radius or unrepresentable arithmetic or minimum.

Correct invalid argument values or slice lengths for `InvalidInput`. For `NoValue`, choose a system in the stated domain and units that keep intermediate values representable.

**Example:** Use a function that returns `Result<(), ricemath_nbody::Error>`. Lengths and times use the same units throughout.

```rust
use ricemath_nbody::min_pair_period;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
println!("{:?}", min_pair_period(&mu, &pos, &vel)?);
```

```text
6.270647148204407
```

**Method:** Computes the Kepler period of each bound pair and keeps the smallest.

### add

**In plain words:** Adds two vectors, part by part.

**Call:**

```text
pub fn add<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[T; 3]` | L | First vector. | Unchecked. Use finite values; avoid overflow. |
| `b` | `[T; 3]` | same as input | Second vector. | Unchecked. Use finite values; avoid overflow. |

**Result:** `[T; 3]`. Units: written positions: L; written velocities: L/t; work acc: L/t². Each component is a + b.

**Errors:** No `Result` and no input checks. Non-finite inputs or overflow can give non-finite output. Use finite inputs with representable intermediate values.

**Example:** Lengths and times use the same units throughout.

```rust
use ricemath_nbody::vector::add;
println!("{:?}", add([1.0_f64, 2.0, 3.0], [0.0, 1.0, 0.0]));
```

```text
[1.0, 3.0, 3.0]
```

**Method:** Vector addition.

### sub

**In plain words:** Subtracts the second vector from the first, part by part.

**Call:**

```text
pub fn sub<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[T; 3]` | L | First vector. | Unchecked. Use finite values; avoid overflow. |
| `b` | `[T; 3]` | same as input | Second vector. | Unchecked. Use finite values; avoid overflow. |

**Result:** `[T; 3]`. Units: written positions: L; written velocities: L/t; work acc: L/t². Each component is a - b.

**Errors:** No `Result` and no input checks. Non-finite inputs or overflow can give non-finite output. Use finite inputs with representable intermediate values.

**Example:** Lengths and times use the same units throughout.

```rust
use ricemath_nbody::vector::sub;
println!("{:?}", sub([1.0_f64, 2.0, 3.0], [0.0, 1.0, 0.0]));
```

```text
[1.0, 1.0, 3.0]
```

**Method:** Vector subtraction.

### scale

**In plain words:** Multiplies each part of a vector by one number.

**Call:**

```text
pub fn scale<T: Float>(s: T, a: [T; 3]) -> [T; 3]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `T` | same as input | Scale factor. | Unchecked. Use finite values; avoid overflow. |
| `a` | `[T; 3]` | L | First vector. | Unchecked. Use finite values; avoid overflow. |

**Result:** `[T; 3]`. Units: written positions: L; written velocities: L/t; work acc: L/t². Each component is s * a.

**Errors:** No `Result` and no input checks. Non-finite inputs or overflow can give non-finite output. Use finite inputs with representable intermediate values.

**Example:** Lengths and times use the same units throughout.

```rust
use ricemath_nbody::vector::scale;
println!("{:?}", scale(2.0_f64, [1.0_f64, 2.0, 3.0]));
```

```text
[2.0, 4.0, 6.0]
```

**Method:** Scalar multiplication.

### dot

**In plain words:** Multiplies matching parts of two vectors and adds the products.

**Call:**

```text
pub fn dot<T: Float>(a: [T; 3], b: [T; 3]) -> T
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[T; 3]` | L | First vector. | Unchecked. Use finite values; avoid overflow. |
| `b` | `[T; 3]` | same as input | Second vector. | Unchecked. Use finite values; avoid overflow. |

**Result:** `T`. Units: written positions: L; written velocities: L/t; work acc: L/t². The sum of the three products.

**Errors:** No `Result` and no input checks. Non-finite inputs or overflow can give non-finite output. Use finite inputs with representable intermediate values.

**Example:** Lengths and times use the same units throughout.

```rust
use ricemath_nbody::vector::dot;
println!("{:?}", dot([1.0_f64, 2.0, 3.0], [0.0, 1.0, 0.0]));
```

```text
2.0
```

**Method:** Dot product in x, y, z order.

### cross

**In plain words:** Makes a vector perpendicular to both input vectors.

**Call:**

```text
pub fn cross<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[T; 3]` | L | First vector. | Unchecked. Use finite values; avoid overflow. |
| `b` | `[T; 3]` | same as input | Second vector. | Unchecked. Use finite values; avoid overflow. |

**Result:** `[T; 3]`. Units: written positions: L; written velocities: L/t; work acc: L/t². The right-hand cross product.

**Errors:** No `Result` and no input checks. Non-finite inputs or overflow can give non-finite output. Use finite inputs with representable intermediate values.

**Example:** Lengths and times use the same units throughout.

```rust
use ricemath_nbody::vector::cross;
println!("{:?}", cross([1.0_f64, 2.0, 3.0], [0.0, 1.0, 0.0]));
```

```text
[-3.0, 0.0, 1.0]
```

**Method:** Three-dimensional cross product.

### norm

**In plain words:** Tells you the length of a vector.

**Call:**

```text
pub fn norm<T: Float>(a: [T; 3]) -> T
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[T; 3]` | L | First vector. | Unchecked. Use finite values; avoid overflow. |

**Result:** `T`. Units: written positions: L; written velocities: L/t; work acc: L/t². The vector length.

**Errors:** No `Result` and no input checks. Non-finite inputs or overflow can give non-finite output. Use finite inputs with representable intermediate values.

**Example:** Lengths and times use the same units throughout.

```rust
use ricemath_nbody::vector::norm;
println!("{:?}", norm([1.0_f64, 2.0, 3.0]));
```

```text
3.7416573867739413
```

**Method:** Square root of the dot product with itself.

### kick

**In plain words:** Changes velocities with fixed accelerations over a time interval.

**Call:**

```text
pub fn kick<T: Float>(vel: &mut [[T; 3]], acc: &[[T; 3]], h: T)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vel` | `&mut [[T; 3]]` | L/t | vel. | Unchecked. Use finite values; avoid overflow. |
| `acc` | `&[[T; 3]]` | L/t² | acc. | Unchecked. Use finite values; avoid overflow. |
| `h` | `T` | t | Signed time interval. | Unchecked. Use finite values; avoid overflow. |

**Result:** `()`. Units: written positions: L; written velocities: L/t; work acc: L/t². Writes updated velocities in L/t.

**Errors:** No `Result` and no input checks. Only entries up to the shorter slice length change. Non-finite arithmetic is not reported. Supply matching lengths and finite values for a complete stage.

**Example:** Lengths and times use the same units throughout.

```rust
use ricemath_nbody::stages::kick;
let mut vel = [[0.0_f64; 3]];
kick(&mut vel, &[[0.5, 0.0, 0.0]], 2.0);
println!("{vel:?}");
```

```text
[[1.0, 0.0, 0.0]]
```

**Method:** Uses v = v + h a for each paired entry.

### drift

**In plain words:** Changes positions with fixed velocities over a time interval.

**Call:**

```text
pub fn drift<T: Float>(pos: &mut [[T; 3]], vel: &[[T; 3]], h: T)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pos` | `&mut [[T; 3]]` | L | pos. | Unchecked. Use finite values; avoid overflow. |
| `vel` | `&[[T; 3]]` | L/t | vel. | Unchecked. Use finite values; avoid overflow. |
| `h` | `T` | t | Signed time interval. | Unchecked. Use finite values; avoid overflow. |

**Result:** `()`. Units: written positions: L; written velocities: L/t; work acc: L/t². Writes updated positions in L.

**Errors:** No `Result` and no input checks. Only entries up to the shorter slice length change. Non-finite arithmetic is not reported. Supply matching lengths and finite values for a complete stage.

**Example:** Lengths and times use the same units throughout.

```rust
use ricemath_nbody::stages::drift;
let mut pos = [[0.0_f64; 3]];
drift(&mut pos, &[[0.5, 0.0, 0.0]], 2.0);
println!("{pos:?}");
```

```text
[[1.0, 0.0, 0.0]]
```

**Method:** Uses x = x + h v for each paired entry.

## Errors

[`Error`](https://github.com/ricemath/ricemath-nbody/blob/main/src/error.rs) is non-exhaustive.
It implements `Display` and `core::error::Error`.
All functions check inputs first, in argument order.
`Error::InvalidInput { name, reason }` identifies the first invalid argument.
The cause is a non-finite value, a value out of its domain or an incorrect slice length.
`Error::NoValue { reason }` means that valid inputs have no finite result.

The next rules apply to the original 19 functions:

- System slices are nonempty and have the same body count.
- Input vectors must be finite.
- Gravitational parameters are finite and nonnegative. Zero denotes a test particle.
- Work and output slices have one slot for each body. Their initial contents need not be finite.
- Softening is a finite, nonnegative Plummer length. Zero gives the unsoftened field.

| Functions | Additional input rules or `NoValue` cases |
|---|---|
| `accelerations`, `energy`, the five original leapfrog and triple-jump integrators, `virial_ratio` | Unresolved coincident bodies with zero softening, including squared-distance underflow, give `NoValue`. |
| `momentum`, `angular_momentum` | Finite velocities, and positions for angular momentum; non-finite computed sums give `NoValue`. |
| `center_of_mass`, `to_center_of_mass_frame` | Zero total mass gives `NoValue`. |
| `to_jacobi`, `from_jacobi` | `mu[0]` must be positive, otherwise `InvalidInput`. |
| The five original leapfrog and triple-jump integrators | Finite `dt` may be zero or negative; steps is any `u32`. Zero steps or zero `dt` preserves the state after input checks. |
| `closest_pair` | Fewer than two positions gives `InvalidInput`; a non-finite distance gives `NoValue`. |
| `linear_closest_approach` | `dt` must be finite and nonnegative; non-finite computed time or distance gives `NoValue`. |
| `min_free_fall_time` | No pair with positive total gravitational parameter gives `NoValue`. |
| `min_crossing_time` | No pair with positive squared relative speed gives `NoValue`. |
| `hill_radius` | Finite `a > 0`, `0 <= e < 1`, `mu_body >= 0`, `mu_central > 0`; violations give `InvalidInput`. |
| `virial_ratio` | Zero potential magnitude gives `NoValue`. |

Non-finite computed results also give `NoValue`.
See [`spec/`](https://github.com/ricemath/ricemath-nbody/blob/main/spec/) and the module rustdoc for each check and its order.
A call that changes slices can leave partial output when the calculation fails.
Keep a copy if you must restore the original state.

## Number types

Every calculation function uses the sealed `Float` trait.
Only `f32` and `f64` implement it.
Choose the type through inputs such as `1.0_f32` or `1.0_f64`.

`f32` has about seven decimal digits of precision. `f64` has about sixteen.
Large squares and products overflow sooner in `f32`.
Use `default-features = false` for `no_std`. No function allocates memory.
The public `VERSION` constant gives the crate version as `&str`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-nbody/blob/main/docs/validation-report.json) covers the original 19 functions in both number types.
Each type has 1,638 reference cases, with 161 expected errors and 1,307 independent float64 comparisons.
The calculations were compared with mpmath at 60 decimal digits.
An independent mpmath calculation checks the reference mathematics.
NumPy vector calculations and SciPy DOP853 orbit integration give a coarse independent comparison.
Property tests check time reversal, coordinate round trips and other relations.
The report does not count the property tests or the independent mpmath checks.

The largest reported error is 4.607e6 units of `eps * scale` for `f64` (`triple_jump8`).
For `f32`, it is 4.707e5 units for the same function.
Here `eps` is the spacing above 1: `2^-52` for `f64` and `2^-23` for `f32`.
`scale` is the reference size of the quantity or system in that case.
These values are not relative errors. Each case has its own scale and allowed error factor.
High-order steps can have large rounding errors near close pairs or far from the coordinate origin.
These checks measure agreement with the specified operations.
They do not measure long-run energy conservation or speed.

## Sources

The force and energy use Newtonian point-mass relations with Plummer softening.
Leapfrog splits motion into velocity kicks and position drifts.
Yoshida and triple-jump methods combine leapfrog steps to increase the order.
The Suzuki methods use a five-part composition.
The Kepler step solves the universal Kepler equation.
Wisdom-Holman uses orbit steps and interaction kicks in Jacobi coordinates.
The mathematics was written directly. No code from another N-body package was copied.
The source texts cited for these methods were not read.
See [PROVENANCE.md](https://github.com/ricemath/ricemath-nbody/blob/main/PROVENANCE.md) for sources, read states and validation packages.
IAS15 is not implemented. See [NOTICE](https://github.com/ricemath/ricemath-nbody/blob/main/NOTICE) for third-party material.

## Release notes

### Unreleased

- Plain-language pages explain each function.

### 0.1.1 — 2026-12-08

- Released on crates.io.
- Package files and documentation were corrected.

### 0.1.0 — 2026-12-08

- First Rust release on crates.io.
- Accelerations, energy, momentum and the center-of-mass frame.
- Leapfrog, Yoshida and triple-jump orbit steps of orders 2, 4, 6 and 8.
- Jacobi coordinates, close-encounter checks, time scales, Hill radius and virial ratio.
- Both number types, no allocation, no unsafe code and `no_std` support.
- High-precision comparisons check accuracy.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

## Help

Report a problem or ask for help on the [issues page](https://github.com/ricemath/ricemath-nbody/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
