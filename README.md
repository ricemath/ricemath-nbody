# ricemath-nbody

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nbody/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nbody/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nbody/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nbody/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

This crate calculates gravitational N-body accelerations and orbits in Rust.
It is for engineers and scientists.
It uses Newtonian direct pair sums, Plummer softening, and leapfrog and Yoshida symplectic integration.
You use consistent length and time units.

- `no_std` without the default feature `std`.
- No allocation except in the integrators: you supply the state, output and work slices. In the default build (feature `std`), each integrator copies the state once for each call; all other functions allocate nothing. Without `std` the crate allocates nothing, and the state is not restored after an overflow.
- No unsafe code with the default features.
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

The optional `simd` feature enables SIMD kernels for the three functions in `batch`.
It is off by default. Enable it with:

```toml
[dependencies]
ricemath-nbody = { version = "0.1", features = ["simd"] }
```

The batch functions use AVX2 on x86-64 with `std`, or NEON on ARM64.
They use the scalar kernel when SIMD is not available.
On the measured x86-64 processor the three AVX2 kernels are faster than the scalar batch at 64, 1,000 and 100,000 elements; NEON was not timed.
Each result has the same bits as the scalar function for that element.
The feature permits unsafe intrinsics only in the SIMD kernels.
See the [measurements and repeat commands](docs/benchmarks.md) for the measured speeds.

Worked examples: [see common calculations](docs/pages/examples.md).

- Versions: the crate is at version 0.1.2 on crates.io. It needs Rust 1.85 or newer (edition 2024).
- Platforms: the code does not depend on a platform. It gives the same bits on every platform that Rust supports, with or without `std`.
- The Rust crate has two dependencies: `libm` for elementary and transcendental functions, and
  `ricemath-core` for shared measured and uncertain value types.

Import the functions that you use:

```rust
use ricemath_nbody::{Error, accelerations, energy};
```

## Quick start

Each program below is complete. The tests of this crate run both programs and compare their printed text with the text here.

### A program that gets a result

This program calculates the acceleration and the energy of a star and a small orbiting body.

```rust
use ricemath_nbody::{Error, accelerations, energy};

fn main() -> Result<(), Error> {
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    accelerations(&mu, &pos, 0.0, &mut acc)?;
    println!("acceleration of the planet: {:?}", acc[1]);
    println!("scaled energy: {:?}", energy(&mu, &pos, &vel, 0.0)?);
    Ok(())
}
```

```text
acceleration of the planet: [-1.0, 0.0, 0.0]
scaled energy: -0.0005
```

### A program that shows an error

This program gives the function `accelerations` two bodies in `mu` and one body in `pos`. The function returns an error, and the program prints it.

```rust
use ricemath_nbody::accelerations;

fn main() {
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    match accelerations(&mu, &pos, 0.0, &mut acc) {
        Ok(()) => println!("done"),
        Err(error) => println!("{error}"),
    }
}
```

```text
invalid input pos: must have one entry for each body
```

## Functions

Use one length unit `L` and one time unit `t`.
Positions, distances, semimajor axis `a` and softening have units `L`.
Velocities have units `L/t`.
`mu = G m` has units `L³/t²`.
The crate does not convert units.
Divide scaled energy or momentum by your `G` to get the physical quantity.
In the sections below, `T` means `f32` or `f64`. A function that writes into a slice returns `()` when it succeeds.
Every function returns `Result<_, Error>`.

The words to know are on [the plain-words page](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/functions.md).
To choose a calculation, use the [guide index and “Which function do I need?” map](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/index.md).

### What you can compute

- [Compute gravitational accelerations and energy](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/gravitational-accelerations-and-energy.md): direct pair sums with Plummer softening.
- [Compute momentum and the center-of-mass frame](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/momentum-and-center-of-mass-frame.md): linear and angular momentum, frame shifts.
- [Integrate orbits with leapfrog and Yoshida methods](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/leapfrog-and-yoshida-orbits.md): fixed-step symplectic orders 2, 4, 6 and 8.
- [Convert body and Jacobi coordinates](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/body-and-jacobi-coordinates.md): positions and velocities in both directions.
- [Detect close encounters](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/close-encounter-detection.md): nearest pairs and straight-line closest approaches.
- [Compute time scales, Hill radius and virial ratio](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/time-scales-hill-radius-and-virial-ratio.md): pair time scales and system diagnostics.

### Index of functions

| Function | What it does |
|---|---|
| [`suzuki4`](#suzuki4) | Moves the bodies forward with a fourth-order method of another family. |
| [`suzuki6`](#suzuki6) | Moves the bodies forward with a sixth-order method of the Suzuki family. |
| [`triple_jump6`](#triple_jump6) | Moves the bodies forward with a still more exact method, at more work for each step. |
| [`triple_jump8`](#triple_jump8) | Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step. |
| [`yoshida6`](#yoshida6) | Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`. |
| [`yoshida4`](#yoshida4) | Moves the bodies forward with a more exact method. |
| [`changeover_weight`](#changeover_weight) | Tells you how much of a force to treat as a close force and how much as a far force. |
| [`changeover_weight_derivative`](#changeover_weight_derivative) | Tells you how fast `changeover_weight` changes with distance. |
| [`closest_pair`](#closest_pair) | Tells you which two bodies are nearest to each other. |
| [`linear_closest_approach`](#linear_closest_approach) | Tells you when two bodies pass closest, when you let them fly straight. |
| [`linear_collision_time`](#linear_collision_time) | Tells you when two balls first touch, when you let them fly straight. |
| [`merge_pair`](#merge_pair) | Joins two bodies into one and keeps the total mass and the total push. |
| [`mutual_hill_radius`](#mutual_hill_radius) | Tells you how close two planets must be before their pull on each other matters more than the star. |
| [`accelerations`](#accelerations) | Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. |
| [`energy`](#energy) | Tells you the total energy of the system: the motion energy plus the pull energy. |
| [`angular_momentum`](#angular_momentum) | Tells you how much the system spins about the origin. |
| [`center_of_mass`](#center_of_mass) | Tells you the balance point of the system and how fast it moves. |
| [`inertia_tensor`](#inertia_tensor) | Tells you the shape of the mass cloud as a 3 by 3 table. |
| [`moment_of_inertia`](#moment_of_inertia) | Tells you how spread out the mass is around the balance point. |
| [`moment_of_inertia_rate`](#moment_of_inertia_rate) | Tells you how fast the spread of the mass changes. |
| [`momentum`](#momentum) | Tells you the total push of the system in each direction. |
| [`to_center_of_mass_frame`](#to_center_of_mass_frame) | Moves the system so that its balance point sits at the origin and does not move. |
| [`from_jacobi`](#from_jacobi) | Turns the Jacobi coordinates back into the position and velocity of each body. |
| [`kepler_drift`](#kepler_drift) | Tells you where two bodies are after some time, when only their own pull counts. |
| [`to_jacobi`](#to_jacobi) | Describes each body relative to the group of bodies before it. |
| [`wisdom_holman`](#wisdom_holman) | Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. |
| [`leapfrog_dkd`](#leapfrog_dkd) | Moves the bodies forward in time with a simple, steady method. |
| [`leapfrog_kdk`](#leapfrog_kdk) | Moves the bodies forward in time with a simple, steady method. |
| [`leapfrog_kdk_compensated`](#leapfrog_kdk_compensated) | Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. |
| [`hill_radius`](#hill_radius) | Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre. |
| [`min_crossing_time`](#min_crossing_time) | Tells you the shortest time in which two bodies would reach each other at their present speeds. |
| [`min_free_fall_time`](#min_free_fall_time) | Tells you the shortest time in which two bodies would fall together. |
| [`min_pair_period`](#min_pair_period) | Tells you the shortest orbit time among the bound pairs. |
| [`pair_eccentricity`](#pair_eccentricity) | Tells you how stretched the orbit of two bodies is. |
| [`pair_semi_major_axis`](#pair_semi_major_axis) | Tells you the size of the orbit of two bodies. |
| [`virial_ratio`](#virial_ratio) | Tells you whether a system is in balance. |

### `suzuki4`

- **In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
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

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&mut [[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `vel` (`&mut [[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `acc` (`&mut [[T; 3]]`, L/t² (work)): a work list of one `[x, y, z]` triple for each body. Limits: The function writes into it. Its start values do not matter.
- `softening` (`T`, L): a small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.
- `dt` (`T`, t): the length of one time step, in time units. Limits: It is finite. It may be 0 or negative.
- `steps` (`u32`, count): how many steps to take, a whole number from 0 up. Limits: none

- **Result:** `Result<(), Error>`. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:**

- `Error::InvalidInput`. Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative; After an error the lists may hold a part-way result. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.
- After an error, a slice that the function writes can hold a part-way result. Keep a copy if you must restore the state.

- **Example:**

```rust
use ricemath_nbody::suzuki4;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
suzuki4(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
println!("{:?}", pos[1]);
println!("{:?}", vel[1]);
```

```text
[0.5402468204860553, 0.8414139735411467, 0.0]
[-0.8416423352009212, 0.5400353502851297, 0.0]
```

- **Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `suzuki6`

- **In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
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

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&mut [[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `vel` (`&mut [[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `acc` (`&mut [[T; 3]]`, L/t² (work)): a work list of one `[x, y, z]` triple for each body. Limits: The function writes into it. Its start values do not matter.
- `softening` (`T`, L): a small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.
- `dt` (`T`, t): the length of one time step, in time units. Limits: It is finite. It may be 0 or negative.
- `steps` (`u32`, count): how many steps to take, a whole number from 0 up. Limits: none

- **Result:** `Result<(), Error>`. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:**

- `Error::InvalidInput`. Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative; After an error the lists may hold a part-way result. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.
- After an error, a slice that the function writes can hold a part-way result. Keep a copy if you must restore the state.

- **Example:**

```rust
use ricemath_nbody::suzuki6;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
suzuki6(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
println!("{:?}", pos[1]);
println!("{:?}", vel[1]);
```

```text
[0.5402468204406543, 0.8414139735465196, 0.0]
[-0.8416423352597523, 0.5400353502304382, 0.0]
```

- **Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `triple_jump6`

- **In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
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

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&mut [[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `vel` (`&mut [[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `acc` (`&mut [[T; 3]]`, L/t² (work)): a work list of one `[x, y, z]` triple for each body. Limits: The function writes into it. Its start values do not matter.
- `softening` (`T`, L): a small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.
- `dt` (`T`, t): the length of one time step, in time units. Limits: It is finite. It may be 0 or negative.
- `steps` (`u32`, count): how many steps to take, a whole number from 0 up. Limits: none

- **Result:** `Result<(), Error>`. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:**

- `Error::InvalidInput`. Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative; After an error the lists may hold a part-way result. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.
- After an error, a slice that the function writes can hold a part-way result. Keep a copy if you must restore the state.

- **Example:**

```rust
use ricemath_nbody::triple_jump6;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
triple_jump6(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
println!("{:?}", pos[1]);
println!("{:?}", vel[1]);
```

```text
[0.5402468204416014, 0.8414139735467561, 0.0]
[-0.8416423352580833, 0.5400353502317158, 0.0]
```

- **Method:** Sixth-order triple-jump composition built on `yoshida4`.

### `triple_jump8`

- **In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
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

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&mut [[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `vel` (`&mut [[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `acc` (`&mut [[T; 3]]`, L/t² (work)): a work list of one `[x, y, z]` triple for each body. Limits: The function writes into it. Its start values do not matter.
- `softening` (`T`, L): a small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.
- `dt` (`T`, t): the length of one time step, in time units. Limits: It is finite. It may be 0 or negative.
- `steps` (`u32`, count): how many steps to take, a whole number from 0 up. Limits: none

- **Result:** `Result<(), Error>`. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:**

- `Error::InvalidInput`. Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative; After an error the lists may hold a part-way result. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.
- After an error, a slice that the function writes can hold a part-way result. Keep a copy if you must restore the state.

- **Example:**

```rust
use ricemath_nbody::triple_jump8;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
triple_jump8(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
println!("{:?}", pos[1]);
println!("{:?}", vel[1]);
```

```text
[0.5402468204406494, 0.8414139735465181, 0.0]
[-0.8416423352597555, 0.5400353502304347, 0.0]
```

- **Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### `yoshida6`

**In plain words:** Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`.

### `yoshida4`

- **In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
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

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&mut [[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `vel` (`&mut [[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `acc` (`&mut [[T; 3]]`, L/t² (work)): a work list of one `[x, y, z]` triple for each body. Limits: The function writes into it. Its start values do not matter.
- `softening` (`T`, L): a small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.
- `dt` (`T`, t): the length of one time step, in time units. Limits: It is finite. It may be 0 or negative.
- `steps` (`u32`, count): how many steps to take, a whole number from 0 up. Limits: none

- **Result:** `Result<(), Error>`. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:**

- `Error::InvalidInput`. Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative; After an error the lists may hold a part-way result. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.
- After an error, a slice that the function writes can hold a part-way result. Keep a copy if you must restore the state.

- **Example:**

```rust
use ricemath_nbody::yoshida4;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
yoshida4(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
println!("{:?}", pos[1]);
println!("{:?}", vel[1]);
```

```text
[0.5402468230327615, 0.8414139738703335, 0.0]
[-0.8416423311135177, 0.5400353535958266, 0.0]
```

- **Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### `changeover_weight`

- **In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn changeover_weight<T: Float>(
    r: T,
    r_crit: T,
) -> Result<T, Error>
```

- **Inputs:**

- `r` (`T`, L): the distance between the bodies. Limits: It is finite and at least 0.
- `r_crit` (`T`, L): the distance where the weight reaches 1. Limits: It is finite and above 0.

- **Result:** `Result<T, Error>`. One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`.

- **Errors:**

- `Error::InvalidInput`. Cause: A value is not finite; `r` is below 0; `r_crit` is not above 0. Correct the input that the field `name` gives, so that it meets its limits in the table above.

- **Example:**

```rust
use ricemath_nbody::changeover_weight;
let weight = changeover_weight(0.5_f64, 1.0)?;
println!("{:?}", weight);
```

```text
0.39668749682467114
```

- **Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### `changeover_weight_derivative`

- **In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn changeover_weight_derivative<T: Float>(
    r: T,
    r_crit: T,
) -> Result<T, Error>
```

- **Inputs:**

- `r` (`T`, L): the distance between the bodies. Limits: It is finite and at least 0.
- `r_crit` (`T`, L): the distance where the weight reaches 1. Limits: It is finite and above 0.

- **Result:** `Result<T, Error>`. One number: the slope, per length unit.

- **Errors:**

- `Error::InvalidInput`. Cause: A value is not finite; `r` is below 0; `r_crit` is not above 0. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: The result is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

```rust
use ricemath_nbody::changeover_weight_derivative;
let slope = changeover_weight_derivative(0.5_f64, 1.0)?;
println!("{:?}", slope);
```

```text
2.0322105370116343
```

- **Method:** Takes the exact slope of the same polynomial.

### `closest_pair`

- **In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn closest_pair<T: Float>(
    pos: &[[T; 3]],
) -> Result<(usize, usize, T), Error>
```

- **Inputs:**

- `pos` (`&[[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list holds at least two bodies.

- **Result:** `Result<(usize, usize, T), Error>`. The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie.

- **Errors:**

- `Error::InvalidInput`. Cause: A value is not finite; There are fewer than two bodies. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: The distance is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

```rust
use ricemath_nbody::closest_pair;
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.5, 0.0, 0.0]];
println!("{:?}", closest_pair(&pos)?);
```

```text
(1, 2, 0.5)
```

- **Method:** Compares the squared distance of every pair.

### `linear_closest_approach`

- **In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn linear_closest_approach<T: Float>(
    r1: [T; 3],
    v1: [T; 3],
    r2: [T; 3],
    v2: [T; 3],
    dt: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

- `r1` (`[T; 3]`, L): the positions of the two bodies. Limits: Each is finite.
- `v1` (`[T; 3]`, L/t): their velocities. Limits: Each is finite.
- `r2` (`[T; 3]`, L): the positions of the two bodies. Limits: Each is finite.
- `v2` (`[T; 3]`, L/t): their velocities. Limits: Each is finite.
- `dt` (`T`, t): the length of time to look at. Limits: It is finite and at least 0.

- **Result:** `Result<[T; 2], Error>`. Two numbers: the time of the closest pass, and the distance then.

- **Errors:**

- `Error::InvalidInput`. Cause: A value is not finite; `dt` is below 0. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: The result is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

```rust
use ricemath_nbody::linear_closest_approach;
let (r1, v1) = ([0.0_f64, 0.0, 0.0], [1.0, 0.0, 0.0]);
let (r2, v2) = ([10.0, 1.0, 0.0], [-1.0, 0.0, 0.0]);
let pass = linear_closest_approach(r1, v1, r2, v2, 20.0)?;
println!("{:?}", pass);
```

```text
[5.0, 1.0]
```

- **Method:** Finds the minimum of the distance on a straight path, within the time window.

### `linear_collision_time`

- **In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn linear_collision_time<T: Float>(
    r1: [T; 3],
    v1: [T; 3],
    r2: [T; 3],
    v2: [T; 3],
    radius_sum: T,
    dt: T,
) -> Result<Option<T>, Error>
```

- **Inputs:**

- `r1` (`[T; 3]`, L): the positions of the centres. Limits: Each is finite.
- `v1` (`[T; 3]`, L/t): their velocities. Limits: Each is finite.
- `r2` (`[T; 3]`, L): the positions of the centres. Limits: Each is finite.
- `v2` (`[T; 3]`, L/t): their velocities. Limits: Each is finite.
- `radius_sum` (`T`, L): the sum of the two radii. Limits: It is finite and at least 0.
- `dt` (`T`, t): the length of time to look at. Limits: It is finite and at least 0.

- **Result:** `Result<Option<T>, Error>`. The time of the first touch, or no value (`None`) when they do not touch within `dt`.

- **Errors:**

- `Error::InvalidInput`. Cause: A value is not finite; `radius_sum` or `dt` is below 0. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: The time is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

```rust
use ricemath_nbody::linear_collision_time;
let (r1, v1) = ([0.0_f64, 0.0, 0.0], [1.0, 0.0, 0.0]);
let (r2, v2) = ([10.0, 0.0, 0.0], [-1.0, 0.0, 0.0]);
let touch = linear_collision_time(r1, v1, r2, v2, 1.0, 20.0)?;
println!("{:?}", touch);
```

```text
Some(4.5)
```

- **Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### `merge_pair`

- **In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn merge_pair<T: Float>(
    mu1: T,
    r1: [T; 3],
    v1: [T; 3],
    mu2: T,
    r2: [T; 3],
    v2: [T; 3],
) -> Result<(T, [T; 3], [T; 3]), Error>
```

- **Inputs:**

- `mu1` (`T`, L³/t²): the mass of each body times `G`. Limits: Each is finite and at least 0. At least one is above 0.
- `r1` (`[T; 3]`, L): the positions. Limits: Each is finite.
- `v1` (`[T; 3]`, L/t): the velocities. Limits: Each is finite.
- `mu2` (`T`, L³/t²): the mass of each body times `G`. Limits: Each is finite and at least 0. At least one is above 0.
- `r2` (`[T; 3]`, L): the positions. Limits: Each is finite.
- `v2` (`[T; 3]`, L/t): the velocities. Limits: Each is finite.

- **Result:** `Result<(T, [T; 3], [T; 3]), Error>`. Three values: the joined mass times `G`, the new position and the new velocity.

- **Errors:**

- `Error::InvalidInput`. Cause: A value is not finite; A mass is below 0. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: Both masses are 0. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

```rust
use ricemath_nbody::merge_pair;
let (mu1, r1, v1) = (1.0_f64, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]);
let (mu2, r2, v2) = (1e-3, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
let merged = merge_pair(mu1, r1, v1, mu2, r2, v2)?;
println!("{:?}", merged);
```

```text
(1.001, [0.0009990009990009992, 0.0, 0.0], [0.0, 0.0009990009990009992, 0.0])
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `mutual_hill_radius`

- **In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn mutual_hill_radius<T: Float>(
    a1: T,
    a2: T,
    mu1: T,
    mu2: T,
    mu_central: T,
) -> Result<T, Error>
```

- **Inputs:**

- `a1` (`T`, L): the orbit sizes (semi-major axes) of the two bodies. Limits: Each is finite and above 0.
- `a2` (`T`, L): the orbit sizes (semi-major axes) of the two bodies. Limits: Each is finite and above 0.
- `mu1` (`T`, L³/t²): the mass of each body times `G`. Limits: Each is finite and at least 0.
- `mu2` (`T`, L³/t²): the mass of each body times `G`. Limits: Each is finite and at least 0.
- `mu_central` (`T`, L³/t²): the mass of the central body times `G`. Limits: It is finite and above 0.

- **Result:** `Result<T, Error>`. One length.

- **Errors:**

- `Error::InvalidInput`. Cause: A value is not finite; An orbit size is not above 0; A mass is below 0; `mu_central` is not above 0. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: The result is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

```rust
use ricemath_nbody::mutual_hill_radius;
let radius = mutual_hill_radius(1.0_f64, 1.5, 1e-3, 1e-3, 1.0)?;
println!("{:?}", radius);
```

```text
0.10919755809203735
```

- **Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### `accelerations`

- **In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn accelerations<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    softening: T,
    acc: &mut [[T; 3]],
) -> Result<(), Error>
```

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&[[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`.
- `softening` (`T`, L): a small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.
- `acc` (`&mut [[T; 3]]`, L/t² (work)): a work list of one `[x, y, z]` triple for each body. Limits: The function writes into it. Its start values do not matter.

- **Result:** `Result<(), Error>`. The pull on each body, written into `acc`, in length per time².

- **Errors:**

- `Error` is an enum with two variants. `InvalidInput { name, reason }` has two fields: `name` is the name of the input that is wrong, and `reason` says what is wrong. `NoValue { reason }` has one field: `reason` says why there is no result. All fields are `&'static str`. See [Errors](#errors).
- `Error::InvalidInput`. Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: Two bodies sit at the same place and `softening` is 0. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.
- After an error, a slice that the function writes can hold a part-way result. Keep a copy if you must restore the state.

- **Example:**

```rust
use ricemath_nbody::accelerations;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
accelerations(&mu, &pos, 0.0, &mut acc)?;
println!("{:?}", acc);
```

```text
[[0.001, 0.0, 0.0], [-1.0, 0.0, 0.0]]
```

- **Method:** Adds up the pull of every other body on each body, pair by pair.

### `energy`

- **In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn energy<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
    softening: T,
) -> Result<T, Error>
```

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&[[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`.
- `vel` (`&[[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`.
- `softening` (`T`, L): a small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.

- **Result:** `Result<T, Error>`. One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units.

- **Errors:**

- `Error::InvalidInput`. Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: Two bodies sit at the same place and `softening` is 0. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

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

- **Method:** Adds the motion energy of each body to the pull energy of each pair.

### `angular_momentum`

- **In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn angular_momentum<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
) -> Result<[T; 3], Error>
```

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&[[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`.
- `vel` (`&[[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`.

- **Result:** `Result<[T; 3], Error>`. Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³.

- **Errors:**

- `Error::InvalidInput`. Cause: Wrong list length; A value that is not finite or is below its limit. Correct the input that the field `name` gives, so that it meets its limits in the table above.

- **Example:**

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

- **Method:** Adds the mass times the cross product of position and velocity of every body.

### `center_of_mass`

- **In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn center_of_mass<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
) -> Result<[[T; 3]; 2], Error>
```

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&[[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`.
- `vel` (`&[[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`.

- **Result:** `Result<[[T; 3]; 2], Error>`. Two triples: the balance point, then its velocity.

- **Errors:**

- `Error::InvalidInput`. Cause: Wrong list length; A value that is not finite or is below its limit. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: There is no balance point when the total mass is 0. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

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

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `inertia_tensor`

- **In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn inertia_tensor<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
) -> Result<[[T; 3]; 3], Error>
```

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&[[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`.

- **Result:** `Result<[[T; 3]; 3], Error>`. A 3 by 3 table, in length⁵ per time².

- **Errors:**

- `Error::InvalidInput`. Cause: Wrong list length; A value that is not finite or is below its limit. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: The total mass is 0. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

```rust
use ricemath_nbody::inertia_tensor;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
println!("{:?}", inertia_tensor(&mu, &pos)?);
```

```text
[[0.0, 0.0, 0.0], [0.0, 0.0009990009990009992, 0.0], [0.0, 0.0, 0.0009990009990009992]]
```

- **Method:** Builds the table from the offsets of the bodies from the balance point.

### `moment_of_inertia`

- **In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn moment_of_inertia<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
) -> Result<T, Error>
```

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&[[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`.

- **Result:** `Result<T, Error>`. One number, in length⁵ per time².

- **Errors:**

- `Error::InvalidInput`. Cause: Wrong list length; A value that is not finite or is below its limit. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: The total mass is 0. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

```rust
use ricemath_nbody::moment_of_inertia;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
println!("{:?}", moment_of_inertia(&mu, &pos)?);
```

```text
0.0009990009990009992
```

- **Method:** Adds the mass times the squared distance from the balance point.

### `moment_of_inertia_rate`

- **In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn moment_of_inertia_rate<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
) -> Result<T, Error>
```

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&[[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`.
- `vel` (`&[[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`.

- **Result:** `Result<T, Error>`. One number, in length⁵ per time³.

- **Errors:**

- `Error::InvalidInput`. Cause: Wrong list length; A value that is not finite or is below its limit. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: The total mass is 0. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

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

- **Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### `momentum`

- **In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn momentum<T: Float>(
    mu: &[T],
    vel: &[[T; 3]],
) -> Result<[T; 3], Error>
```

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `vel` (`&[[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`.

- **Result:** `Result<[T; 3], Error>`. Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³.

- **Errors:**

- `Error::InvalidInput`. Cause: Wrong list length; A value that is not finite or is below its limit. Correct the input that the field `name` gives, so that it meets its limits in the table above.

- **Example:**

```rust
use ricemath_nbody::momentum;
let mu = [1.0_f64, 1e-3];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
println!("{:?}", momentum(&mu, &vel)?);
```

```text
[0.0, 0.001, 0.0]
```

- **Method:** Adds the mass times the velocity of every body.

### `to_center_of_mass_frame`

- **In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn to_center_of_mass_frame<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
) -> Result<(), Error>
```

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&mut [[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `vel` (`&mut [[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`. The function updates it.

- **Result:** `Result<(), Error>`. Nothing is returned. `pos` and `vel` hold the shifted values.

- **Errors:**

- `Error::InvalidInput`. Cause: Wrong list length; A value that is not finite or is below its limit. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: The total mass is 0. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.
- After an error, a slice that the function writes can hold a part-way result. Keep a copy if you must restore the state.

- **Example:**

```rust
use ricemath_nbody::to_center_of_mass_frame;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
to_center_of_mass_frame(&mu, &mut pos, &mut vel)?;
println!("{:?}", pos);
println!("{:?}", vel);
```

```text
[[-0.0009990009990009992, 0.0, 0.0], [0.999000999000999, 0.0, 0.0]]
[[0.0, -0.0009990009990009992, 0.0], [0.0, 0.999000999000999, 0.0]]
```

- **Method:** Subtracts the balance point from each position and its velocity from each velocity.

### `from_jacobi`

- **In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn from_jacobi<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
    out_pos: &mut [[T; 3]],
    out_vel: &mut [[T; 3]],
) -> Result<(), Error>
```

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body. The first value is above 0.
- `pos` (`&[[T; 3]]`, L): the Jacobi positions from `to_jacobi`. Limits: none
- `vel` (`&[[T; 3]]`, L/t): the Jacobi velocities. Limits: none
- `out_pos` (`&mut [[T; 3]]`, L): a work list for the result, one triple for each body. Limits: none
- `out_vel` (`&mut [[T; 3]]`, L/t): the same for velocity. Limits: none

- **Result:** `Result<(), Error>`. Nothing is returned. `out_pos` and `out_vel` hold the body coordinates.

- **Errors:**

- `Error::InvalidInput`. Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; Its first value is not above 0. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: The result is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.
- After an error, a slice that the function writes can hold a part-way result. Keep a copy if you must restore the state.

- **Example:**

```rust
use ricemath_nbody::{from_jacobi, to_jacobi};
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut jpos = [[0.0; 3]; 2];
let mut jvel = [[0.0; 3]; 2];
to_jacobi(&mu, &pos, &vel, &mut jpos, &mut jvel)?;
let mut back_pos = [[0.0; 3]; 2];
let mut back_vel = [[0.0; 3]; 2];
from_jacobi(&mu, &jpos, &jvel, &mut back_pos, &mut back_vel)?;
println!("{:?}", back_pos);
println!("{:?}", back_vel);
```

```text
[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]
[[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
```

- **Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### `kepler_drift`

- **In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn kepler_drift<T: Float>(
    gm: T,
    pos: [T; 3],
    vel: [T; 3],
    dt: T,
) -> Result<[[T; 3]; 2], Error>
```

- **Inputs:**

- `gm` (`T`, L³/t²): the gravity constant times the sum of the two masses. Limits: It is finite and above 0.
- `pos` (`[T; 3]`, L): the start position of one body relative to the other. Limits: It is finite and not all zero.
- `vel` (`[T; 3]`, L/t): the start relative velocity. Limits: It is finite.
- `dt` (`T`, t): the time to move on, in time units. Limits: It is finite. It may be negative.

- **Result:** `Result<[[T; 3]; 2], Error>`. Two triples: the new relative position and the new relative velocity.

- **Errors:**

- `Error::InvalidInput`. Cause: `gm` is not above 0; A value is not finite; `pos` is zero. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: The solver does not converge in 50 steps; The result is too big for the type. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

```rust
use ricemath_nbody::kepler_drift;
let state = kepler_drift(
    1.0_f64,
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    0.5,
)?;
println!("{:?}", state);
```

```text
[[0.8775825618903728, 0.479425538604203, 0.0], [-0.479425538604203, 0.8775825618903728, 0.0]]
```

- **Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### `to_jacobi`

- **In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn to_jacobi<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
    out_pos: &mut [[T; 3]],
    out_vel: &mut [[T; 3]],
) -> Result<(), Error>
```

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body. The first value is above 0.
- `pos` (`&[[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`.
- `vel` (`&[[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`.
- `out_pos` (`&mut [[T; 3]]`, L): a work list for the result, one triple for each body. Limits: none
- `out_vel` (`&mut [[T; 3]]`, L/t): the same for velocity. Limits: none

- **Result:** `Result<(), Error>`. Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system.

- **Errors:**

- `Error::InvalidInput`. Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; Its first value is not above 0. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: The result is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.
- After an error, a slice that the function writes can hold a part-way result. Keep a copy if you must restore the state.

- **Example:**

```rust
use ricemath_nbody::to_jacobi;
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut jpos = [[0.0; 3]; 2];
let mut jvel = [[0.0; 3]; 2];
to_jacobi(&mu, &pos, &vel, &mut jpos, &mut jvel)?;
println!("{:?}", jpos);
println!("{:?}", jvel);
```

```text
[[0.0009990009990009992, 0.0, 0.0], [1.0, 0.0, 0.0]]
[[0.0, 0.0009990009990009992, 0.0], [0.0, 1.0, 0.0]]
```

- **Method:** Builds each coordinate from the balance point of the earlier bodies.

### `wisdom_holman`

- **In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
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

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body. The first value is above 0.
- `pos` (`&mut [[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `vel` (`&mut [[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `acc` (`&mut [[T; 3]]`, L/t² (work)): a work list of one `[x, y, z]` triple for each body. Limits: The function writes into it. Its start values do not matter.
- `jpos` (`&mut [[T; 3]]`, L): work lists for Jacobi positions and velocities, one triple for each body. Limits: none
- `jvel` (`&mut [[T; 3]]`, L/t): work lists for Jacobi positions and velocities, one triple for each body. Limits: none
- `dt` (`T`, t): the length of one time step, in time units. Limits: It is finite. It may be 0 or negative.
- `steps` (`u32`, count): how many steps to take, a whole number from 0 up. Limits: none

- **Result:** `Result<(), Error>`. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:**

- `Error::InvalidInput`. Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; Its first value is not above 0; The lists may hold a part-way result. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: The result is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.
- After an error, a slice that the function writes can hold a part-way result. Keep a copy if you must restore the state.

- **Example:**

```rust
use ricemath_nbody::wisdom_holman;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
let mut jpos = [[0.0; 3]; 2];
let mut jvel = [[0.0; 3]; 2];
wisdom_holman(
    &mu, &mut pos, &mut vel, &mut acc, &mut jpos, &mut jvel, 0.1, 100,
)?;
println!("{:?}", pos[1]);
println!("{:?}", vel[1]);
```

```text
[-0.8240642508793902, -0.5500422246145865, 0.0]
[0.5616166917693554, -0.8273975414068174, 0.0]
```

- **Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### `leapfrog_dkd`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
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

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&mut [[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `vel` (`&mut [[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `acc` (`&mut [[T; 3]]`, L/t² (work)): a work list of one `[x, y, z]` triple for each body. Limits: The function writes into it. Its start values do not matter.
- `softening` (`T`, L): a small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.
- `dt` (`T`, t): the length of one time step, in time units. Limits: It is finite. It may be 0 or negative.
- `steps` (`u32`, count): how many steps to take, a whole number from 0 up. Limits: none

- **Result:** `Result<(), Error>`. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:**

- `Error::InvalidInput`. Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative; After an error the lists may hold a part-way result. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.
- After an error, a slice that the function writes can hold a part-way result. Keep a copy if you must restore the state.

- **Example:**

```rust
use ricemath_nbody::leapfrog_dkd;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
leapfrog_dkd(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
println!("{:?}", pos[1]);
println!("{:?}", vel[1]);
```

```text
[0.5402602870172326, 0.8414121721156351, 0.0]
[-0.8416251422631098, 0.5400514952927185, 0.0]
```

- **Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### `leapfrog_kdk`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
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

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&mut [[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `vel` (`&mut [[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `acc` (`&mut [[T; 3]]`, L/t² (work)): a work list of one `[x, y, z]` triple for each body. Limits: The function writes into it. Its start values do not matter.
- `softening` (`T`, L): a small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.
- `dt` (`T`, t): the length of one time step, in time units. Limits: It is finite. It may be 0 or negative.
- `steps` (`u32`, count): how many steps to take, a whole number from 0 up. Limits: none

- **Result:** `Result<(), Error>`. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:**

- `Error::InvalidInput`. Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative; After an error the lists may hold a part-way result. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.
- After an error, a slice that the function writes can hold a part-way result. Keep a copy if you must restore the state.

- **Example:**

```rust
use ricemath_nbody::leapfrog_kdk;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
leapfrog_kdk(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
println!("{:?}", pos[1]);
println!("{:?}", vel[1]);
```

```text
[0.5402456823426115, 0.8414283747825476, 0.0]
[-0.8416259931483806, 0.5400394803934881, 0.0]
```

- **Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### `leapfrog_kdk_compensated`

- **In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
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

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&mut [[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `vel` (`&mut [[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`. The function updates it.
- `acc` (`&mut [[T; 3]]`, L/t² (work)): a work list of one `[x, y, z]` triple for each body. Limits: The function writes into it. Its start values do not matter.
- `corr` (`(&mut [[T; 3]], &mut [[T; 3]])`, L and L/t (work)): two work lists, `corr.0` and `corr.1`, with one `[x, y, z]` triple for each body. They hold the rounding loss of the positions and of the velocities. Limits: Start them at 0 and keep them between calls. Each list has one slot for each body.
- `softening` (`T`, L): a small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.
- `dt` (`T`, t): the length of one time step, in time units. Limits: It is finite. It may be 0 or negative.
- `steps` (`u32`, count): how many steps to take, a whole number from 0 up. Limits: none

- **Result:** `Result<(), Error>`. Nothing is returned. `pos`, `vel` and `corr` hold the new state.

- **Errors:**

- `Error::InvalidInput`. Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative; After an error the lists may hold a part-way result; A `corr` list has the wrong length or a value that is not finite. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.
- After an error, a slice that the function writes can hold a part-way result. Keep a copy if you must restore the state.

- **Example:**

```rust
use ricemath_nbody::leapfrog_kdk_compensated;
let mu = [1.0_f64, 1e-3];
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
let mut corr_pos = [[0.0; 3]; 2];
let mut corr_vel = [[0.0; 3]; 2];
let corr = (&mut corr_pos[..], &mut corr_vel[..]);
leapfrog_kdk_compensated(
    &mu,
    &mut pos,
    &mut vel,
    &mut acc,
    corr,
    0.0,
    0.01,
    100,
)?;
println!("{:?}", pos[1]);
println!("{:?}", vel[1]);
```

```text
[0.5402456823426107, 0.8414283747825471, 0.0]
[-0.8416259931483812, 0.5400394803934869, 0.0]
```

- **Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### `hill_radius`

- **In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn hill_radius<T: Float>(
    a: T,
    e: T,
    mu_body: T,
    mu_central: T,
) -> Result<T, Error>
```

- **Inputs:**

- `a` (`T`, L): the orbit size (semi-major axis). Limits: It is finite and above 0.
- `e` (`T`, none): the orbit shape (eccentricity). Limits: It is finite, at least 0 and below 1.
- `mu_body` (`T`, L³/t²): the body mass times `G`. Limits: It is finite and at least 0.
- `mu_central` (`T`, L³/t²): the central mass times `G`. Limits: It is finite and above 0.

- **Result:** `Result<T, Error>`. One length. It is 0 for a body with no mass.

- **Errors:**

- `Error::InvalidInput`. Cause: A value is not finite; One is outside its range. Correct the input that the field `name` gives, so that it meets its limits in the table above.

- **Example:**

```rust
use ricemath_nbody::hill_radius;
let radius = hill_radius(1.0_f64, 0.1, 1e-3, 1.0)?;
println!("{:?}", radius);
```

```text
0.06240251469155712
```

- **Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### `min_crossing_time`

- **In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn min_crossing_time<T: Float>(
    pos: &[[T; 3]],
    vel: &[[T; 3]],
) -> Result<T, Error>
```

- **Inputs:**

- `pos` (`&[[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list holds at least one body.
- `vel` (`&[[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `pos`.

- **Result:** `Result<T, Error>`. One time.

- **Errors:**

- `Error::InvalidInput`. Cause: A list is empty; Has the wrong length; Holds a value that is not finite. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: No pair has a speed difference. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

```rust
use ricemath_nbody::min_crossing_time;
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.5, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.8, 0.0]];
println!("{:?}", min_crossing_time(&pos, &vel)?);
```

```text
1.0
```

- **Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### `min_free_fall_time`

- **In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn min_free_fall_time<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
) -> Result<T, Error>
```

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&[[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`.

- **Result:** `Result<T, Error>`. One time. It is 0 when two bodies sit at the same place.

- **Errors:**

- `Error::InvalidInput`. Cause: Wrong list length; A value that is not finite or is below its limit. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: No pair has a positive total mass; A pair time is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

```rust
use ricemath_nbody::min_free_fall_time;
let mu = [1.0_f64, 1e-3, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.5, 0.0, 0.0]];
println!("{:?}", min_free_fall_time(&mu, &pos)?);
```

```text
0.9995003746877733
```

- **Method:** Takes the smallest pair time over all pairs with mass.

### `min_pair_period`

- **In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn min_pair_period<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
) -> Result<T, Error>
```

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&[[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`.
- `vel` (`&[[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`.

- **Result:** `Result<T, Error>`. One time.

- **Errors:**

- `Error::InvalidInput`. Cause: Wrong list length; A value that is not finite or is below its limit. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: No bound pair has a positive total mass. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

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

- **Method:** Computes the Kepler period of each bound pair and keeps the smallest. Every function takes `f32` or `f64` numbers. A failure returns an `Error`.

### `pair_eccentricity`

- **In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn pair_eccentricity<T: Float>(
    mu_pair: T,
    dr: [T; 3],
    dv: [T; 3],
) -> Result<T, Error>
```

- **Inputs:**

- `mu_pair` (`T`, L³/t²): the gravity constant times the sum of the two masses. Limits: It is finite and above 0.
- `dr` (`[T; 3]`, L): the relative position of the two bodies. Limits: It is finite and not all zero.
- `dv` (`[T; 3]`, L/t): the relative velocity. Limits: It is finite.

- **Result:** `Result<T, Error>`. One number without unit.

- **Errors:**

- `Error::InvalidInput`. Cause: A value is not finite; `mu_pair` is not above 0; `dr` is zero. Correct the input that the field `name` gives, so that it meets its limits in the table above.

- **Example:**

```rust
use ricemath_nbody::pair_eccentricity;
let shape = pair_eccentricity(
    1.001_f64,
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
)?;
println!("{:?}", shape);
```

```text
0.000999000999000889
```

- **Method:** Takes the length of the eccentricity vector of the pair.

### `pair_semi_major_axis`

- **In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn pair_semi_major_axis<T: Float>(
    mu_pair: T,
    dr: [T; 3],
    dv: [T; 3],
) -> Result<T, Error>
```

- **Inputs:**

- `mu_pair` (`T`, L³/t²): the gravity constant times the sum of the two masses. Limits: It is finite and above 0.
- `dr` (`[T; 3]`, L): the relative position of the two bodies. Limits: It is finite and not all zero.
- `dv` (`[T; 3]`, L/t): the relative velocity. Limits: It is finite.

- **Result:** `Result<T, Error>`. One length. It is positive for a bound pair and negative for a free pair.

- **Errors:**

- `Error::InvalidInput`. Cause: A value is not finite; `mu_pair` is not above 0; `dr` is zero. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: The result is not finite. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

```rust
use ricemath_nbody::pair_semi_major_axis;
let axis = pair_semi_major_axis(
    1.001_f64,
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
)?;
println!("{:?}", axis);
```

```text
0.9990019960079842
```

- **Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### `virial_ratio`

- **In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

- **Call:** `T` is `f32` or `f64`.

```rust,ignore
pub fn virial_ratio<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
    softening: T,
) -> Result<T, Error>
```

- **Inputs:**

- `mu` (`&[T]`, L³/t²): the mass of each body times the gravity constant `G`, in length³ per time². Limits: Each value is finite and at least 0. The list holds at least one body.
- `pos` (`&[[T; 3]]`, L): the position of each body, one `[x, y, z]` triple for each body, in length units. Limits: Each part is finite. The list is as long as `mu`.
- `vel` (`&[[T; 3]]`, L/t): the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Limits: Each part is finite. The list is as long as `mu`.
- `softening` (`T`, L): a small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.

- **Result:** `Result<T, Error>`. One number without unit.

- **Errors:**

- `Error::InvalidInput`. Cause: Wrong list length; A value that is not finite or is below its limit. Correct the input that the field `name` gives, so that it meets its limits in the table above.
- `Error::NoValue`. Cause: Two bodies sit at the same place and `softening` is 0; The pull energy is not above 0. The inputs are valid, but the result has no finite value. Change the inputs, for example move the bodies apart or give a positive softening.

- **Example:**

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

- **Method:** Divides twice the motion energy by the size of the pull energy.

## Numbers with an uncertainty

Plain calls do not change. If an input is a measurement, pass one `Measured` (value, `std_dev`) for each input to the function with the ending `_u`:

The `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` types are shared by the ricemath libraries: they come from `ricemath-core` (`ricemath_core::measured`), so a measured value goes from one library into another with no conversion. This is a Rust API change for release 0.2.0; `UncertainError` stays in this library.

```rust,ignore
let plain = hill_radius(1.0_f64, 0.1, 1e-3, 1.0)?;
let measured = hill_radius_u(Measured::new(1.0, 0.01)?, Measured::new(0.1, 0.01)?,
    Measured::exact(1e-3), Measured::exact(1.0))?;
println!("{} +/- {}", measured.value, measured.std_dev);
```

Read [Numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

## Fixed-field uncertainty forms in Rust

Each form takes independent `Measured<T>` fields and returns the plain value with a standard deviation in the same units. The nominal bits are unchanged.

| Form | Result fields and units |
|---|---|
| `encounter::linear_closest_approach_u` | time then distance; units follow `linear_closest_approach` |
| `encounter::linear_collision_time_u` | the contact time, or None when the nominal call reports no contact; units follow `linear_collision_time` |
| `encounter::merge_pair_u` | mass parameter, position xyz, velocity xyz; units follow `merge_pair` |
| `jacobi::kepler_drift_u` | position xyz then velocity xyz; units follow `kepler_drift` |
| `timescales::pair_semi_major_axis_u` | semi-major axis; units follow `pair_semi_major_axis` |
| `timescales::pair_eccentricity_u` | eccentricity; units follow `pair_eccentricity` |
| `vector::scale_u` | vector xyz; units follow `scale` |
| `vector::add_u` | vector xyz; units follow `add` |
| `vector::sub_u` | vector xyz; units follow `sub` |
| `vector::dot_u` | scalar; units follow `dot` |
| `vector::cross_u` | vector xyz; units follow `cross` |
| `vector::norm_u` | scalar; units follow `norm` |
| `invariants::momentum_u` | Marginal standard deviations; units follow `momentum` |
| `invariants::angular_momentum_u` | Marginal standard deviations; units follow `angular_momentum` |
| `invariants::center_of_mass_u` | Marginal standard deviations; units follow `center_of_mass` |
| `invariants::moment_of_inertia_u` | Marginal standard deviations; units follow `moment_of_inertia` |
| `invariants::moment_of_inertia_rate_u` | Marginal standard deviations; units follow `moment_of_inertia_rate` |

Precision: the vector and invariant forms use analytic derivatives; the other forms use checked f64 central differences. Output correlations are not returned. See [the uncertainty guide](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Errors

`Error` is non-exhaustive. It implements `Display` and `core::error::Error`.
All functions check inputs first, in argument order.

- `Error::InvalidInput { name, reason }` identifies the first invalid argument. `name` is the argument name and `reason` says what is wrong. The cause is a non-finite value, a value out of its domain or an incorrect slice length. Correct that argument and call again.
- `Error::NoValue { reason }` means that valid inputs have no finite result. Change the inputs.
- Non-finite computed results also give `NoValue`.

These rules apply to the functions that take body lists:

- System slices are nonempty and have the same body count.
- Input vectors must be finite.
- Gravitational parameters are finite and nonnegative. Zero denotes a test particle.
- Work and output slices have one slot for each body. Their initial contents need not be finite.
- Softening is a finite, nonnegative Plummer length. Zero gives the unsoftened field.

More cases:

- `accelerations`, `energy`, the integrators and `virial_ratio`: unresolved coincident bodies with zero softening, including squared-distance underflow, give `NoValue`.
- `momentum`, `angular_momentum`: non-finite computed sums give `NoValue`.
- `center_of_mass`, `to_center_of_mass_frame`: zero total mass gives `NoValue`.
- `to_jacobi`, `from_jacobi`: `mu[0]` must be positive, otherwise `InvalidInput`.
- The leapfrog and composition integrators: finite `dt` may be zero or negative, and `steps` is any `u32`. Zero steps or zero `dt` preserves the state after the input checks.
- `closest_pair`: fewer than two positions gives `InvalidInput`; a non-finite distance gives `NoValue`.
- `linear_closest_approach`: `dt` must be finite and nonnegative; a non-finite computed time or distance gives `NoValue`.
- `min_free_fall_time`: no pair with positive total gravitational parameter gives `NoValue`.
- `min_crossing_time`: no pair with positive squared relative speed gives `NoValue`.
- `hill_radius`: finite `a > 0`, `0 <= e < 1`, `mu_body >= 0` and `mu_central > 0`; violations give `InvalidInput`.
- `virial_ratio`: zero potential magnitude gives `NoValue`.

A call that changes slices can leave partial output when the calculation fails.
Keep a copy if you must restore the original state.
See [the specifications](https://github.com/ricemath/ricemath-nbody/blob/main/spec/) and the module rustdoc for each check and its order.

## Number types

Every function is generic over the sealed root `Float` trait.
Only `f32` and `f64` implement it.
Choose the type through inputs such as `1.0_f32` or `1.0_f64`.
The Rust compiler picks the type from your inputs. All floating-point inputs of one call have the same type.
The crate works with `no_std`. Without the default feature `std` it allocates nothing. With `std` (the default), each integrator copies the state once for each call; all other functions allocate nothing.

For scalar numeric inputs, `name` takes `f64`; `name_f32` takes `f32` and rounds its result one time; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. A ratio result is exact when the listed formula uses only exact arithmetic and fits the supported range. A 64-bit integer that `f64` cannot hold is an error. The complete list is in `docs/number-forms.tsv`.

For example, `hill_radius(2.0, 0.5, 3.0, 1000.0)` returns an `f64`; `hill_radius_f32(2.0, 0.5, 3.0, 1000.0)` returns an `f32`; `hill_radius_u(2.0, 0.5, 3.0, 1000.0)` returns the measured-number form; and `hill_radius_ratio(2, (1, 2), 3, 1000)` returns the exact ratio `Fraction(1, 2)`. See `docs/number-forms.tsv` for which forms each function provides.

## Accuracy

- The [validation report](https://github.com/ricemath/ricemath-nbody/blob/main/docs/validation-report.json) has an entry for each function that has reference rows, in both types where the reference data has both. The test `tests/validation_report_coverage.rs` lists the functions that have no entry, each with its reason.
  Each type has 1,638 rows, with 161 rows that expect an error and 1,307 rows that check a whole trajectory.
- Each function was compared with values from a high-precision calculation (mpmath, 60 digits) of the same operations.
- The mathematics of that reference calculation was checked in a second, independent way.
- A coarse trajectory check uses numpy `float64` forms or SciPy DOP853 integration.
- Property tests check, for example, time reversal and coordinate round trips.
- The report does not count the property tests or the second check.
- The report `worst` values give the error in units of `eps * scale`, not the relative error. `eps` is the machine epsilon of the type.
- The largest `worst` values in the report are for the integrators (the composition, leapfrog and hybrid steps), which add rounding and method error over many steps.
- Each reference value accepts `k * eps * scale`, with its own scale and tolerance factor `k`.
- These checks measure agreement with the specified operations.
- They do not measure long-run energy conservation or speed.
- High-order steps can have large rounding errors in sensitive systems.

## Sources

- The formulas are standard mathematics: the Newtonian pair force with Plummer softening and its potential, the kick and drift flows of leapfrog, the triple-jump composition of H. Yoshida (1990), Jacobi coordinates and the conserved quantities.
- No text source was read to write the formulas. The Rust code was written new from the mathematics. No code of another N-body package was read or copied.
- The reference values for the tests came from programs: mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause). The authors called these packages for values. Nobody read their source.
- The crate does not implement IAS15 (H. Rein and D. S. Spiegel, 2015).

[PROVENANCE.md](https://github.com/ricemath/ricemath-nbody/blob/main/PROVENANCE.md) gives the permitted sources, each citation and its read state.
The [bibliography](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/bibliography.md) names the source of each function.
See [NOTICE](https://github.com/ricemath/ricemath-nbody/blob/main/NOTICE) for third-party material.
Licence: **MIT OR Apache-2.0**, as [Cargo.toml](https://github.com/ricemath/ricemath-nbody/blob/main/Cargo.toml) declares.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

### Unreleased

- New plain-language pages in `docs/pages/` explain every function.

### 0.1.1 (2026-12-08)

- Rust crate `ricemath-nbody` on crates.io.
- Fixes to the package files and the documentation.

### 0.1.0 (2026-12-08)

First release of the Rust crate `ricemath-nbody` on crates.io.

- Direct-sum accelerations with Plummer softening and total energy: `accelerations`, `energy`.
- Invariants and center-of-mass frame: `momentum`, `angular_momentum`, `center_of_mass`, `to_center_of_mass_frame`.
- Second-order symplectic leapfrog: `leapfrog_kdk`, `leapfrog_dkd`.
- Symplectic compositions: `yoshida4`, `triple_jump6`, `triple_jump8` (orders 4, 6, 8).
- Jacobi coordinates and their inverse: `to_jacobi`, `from_jacobi`.
- Close-encounter detection: `closest_pair`, `linear_closest_approach`.
- Time and length scales: `min_free_fall_time`, `min_crossing_time`, `hill_radius`, `virial_ratio`.
- All functions work with `f32` and `f64`. Without `std` the library allocates nothing; with `std` (the default) each integrator copies the state once for each call and all other functions allocate nothing. It uses no unsafe code and works with `no_std`. The Rust crate has two dependencies: `libm` for elementary and transcendental functions, and `ricemath-core` for shared measured and uncertain value types.
- The validation report lists the measured errors.

The same library is also in other languages (state on 2026-12-13):

- Python: PyPI package `pyrmathnbody` 0.1.1 (2026-12-11). Run `pip install pyrmathnbody`. See [the Python page](https://github.com/ricemath/ricemath-nbody/blob/main/docs/python.md).
- JavaScript and TypeScript: npm package `@ricemath/nbody` 0.1.1 (2026-12-11). Run `npm install @ricemath/nbody`. See [the WebAssembly page](https://github.com/ricemath/ricemath-nbody/blob/main/docs/wasm.md).
- Go: module `ricemath.com/nbody` v0.1.2. Run `go get ricemath.com/nbody@v0.1.2`. You can also build from a checkout, as [the Go page](https://github.com/ricemath/ricemath-nbody/blob/main/docs/go.md) shows.
- Perl: package `Math::RiceMath::Nbody` 0.1.2. Run `cpanm Math::RiceMath::Nbody`. If the registry does not have this version, build it from the source, as [the Perl page](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) shows.
- C, MATLAB and Octave, Excel: in this repository, in no package registry. Build from a checkout. See [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md), [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md), [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md), [Excel add-in](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) and [Excel XLL add-in](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel-xll.md).

## Help

Report a fault or ask a question on [the issues page](https://github.com/ricemath/ricemath-nbody/issues).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
