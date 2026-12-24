# NBODY, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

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

## Install

Build from a checkout. Run the commands from the repository root. Install Cargo with the `wasm32-unknown-unknown` target and the TypeScript compiler before the build. These bindings have no package registry release. Choose one add-in; disable the other to avoid duplicate `NBODY` names.

- **Office add-in:** runs the functions in the browser part of Excel. Use Excel web, Mac or Windows with CustomFunctionsRuntime 1.1 and SharedRuntime 1.1 support. A local HTTPS server must serve the files. A minimum Excel build number is not established here.
- **XLL:** a native add-in file for 64-bit Excel on Windows desktop. It needs no web server. It does not run on Mac or Excel web. It is unsigned. Follow the [XLL build and install steps](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel-xll.md#build). No comparative speed measurement is available.

For Office.js, build the WebAssembly module and then the add-in:

```sh
cargo build --offline --locked --release -j 2 --target wasm32-unknown-unknown -p ricemath-nbody-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_nbody_wasm.wasm target/wasm/ricemath_nbody_wasm.wasm
node excel/tools/addin.mjs build target/excel/dist
```

Serve `target/excel/dist` over HTTPS at `localhost:3000`. Trust the local server certificate. The manifest uses this local address. In Excel choose **Insert > Add-ins > Upload My Add-in**, then select `target/excel/dist/excel/manifest.xml`. Excel support for this menu depends on the host and account policy. After installation, type `=NBODY.NORM({3,4,12})` in a cell. No import line is needed. For the XLL, copy the built file to a folder you trust. Unblock it in Windows file Properties if that option is present. Then use **File > Options > Add-ins > Manage: Excel Add-ins > Go > Browse** to select it. Follow your organization's policy for unsigned add-ins.

## Quick start

Type this formula in an empty cell. The array constant holds one vector. These examples use English formula separators. Use your locale's separators when needed.

```excel
=NBODY.NORM({3,4,12})
```

```text
13
```

This formula uses an invalid orbit shape. The cell shows an error. Change eccentricity to a value from 0 up to, but below, 1.

```excel
=NBODY.HILL_RADIUS(1,1,0.001,1)
```

```text
#NUM!
```

## Functions

A range is a group of cells. `n` is the number of bodies. Every function is `=NBODY.<ID>(...)`. Calculation is in double precision only (f64); there is no
f32 variant. Vector arguments are ranges with three components per body, read in row-major order.
Office.js vector results are columns, or one row for records. The XLL returns rows. Units are the units of the caller (L for length,
t for time); the functions are scale free. The functions check system ranges. Basic vector formulas do not check finite values.

| Excel name                                                                 | Arguments (units and ranges)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | Rust function                             |
| -------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------- |
| [`NBODY.KICK`](#nbodykick)                                                 | vel: Velocities in L/t; finite values, matching acc length, three components per body; acc: Accelerations in L/t^2; finite values, matching vel length; h: Signed finite interval in t                                                                                                                                                                                                                                                                                                                                                                                                                                             | `stages::kick`                            |
| [`NBODY.DRIFT`](#nbodydrift)                                               | pos: Positions in L; finite values, matching vel length, three components per body; vel: Velocities in L/t; finite values, matching pos length; h: Signed finite interval in t                                                                                                                                                                                                                                                                                                                                                                                                                                                     | `stages::drift`                           |
| [`NBODY.ADD`](#nbodyadd)                                                   | a: Three components in the same units as b; no checked range; b: Three components in the same units as a; no checked range                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | `vector::add`                             |
| [`NBODY.SUB`](#nbodysub)                                                   | a: Three components in the same units as b; no checked range; b: Three components in the same units as a; no checked range                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | `vector::sub`                             |
| [`NBODY.SCALE`](#nbodyscale)                                               | s: Scalar; no checked range, in scalar units; a: Three components; no checked range, in input units                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | `vector::scale`                           |
| [`NBODY.DOT`](#nbodydot)                                                   | a: Three components; no checked range, in input units; b: Three components; no checked range, in input units                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | `vector::dot`                             |
| [`NBODY.CROSS`](#nbodycross)                                               | a: Three components; no checked range, in input units; b: Three components; no checked range, in input units                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | `vector::cross`                           |
| [`NBODY.NORM`](#nbodynorm)                                                 | a: Three components; no checked range, in input units                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | `vector::norm`                            |
| [`NBODY.CLOSEST_PAIR`](#nbodyclosest_pair)                                 | pos: Finite positions in L; at least two bodies, three components each                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | `encounter::closest_pair`                 |
| [`NBODY.LINEAR_CLOSEST_APPROACH`](#nbodylinear_closest_approach)           | r1: Finite position in L; three components; v1: Finite velocity in L/t; three components; r2: Finite position in L; three components; v2: Finite velocity in L/t; three components; dt: Finite search duration in t, at least zero                                                                                                                                                                                                                                                                                                                                                                                                 | `encounter::linear_closest_approach`      |
| [`NBODY.LINEAR_COLLISION_TIME`](#nbodylinear_collision_time)               | r1: Finite position in L; three components; v1: Finite velocity in L/t; three components; r2: Finite position in L; three components; v2: Finite velocity in L/t; three components; radius_sum: Finite sum of radii in L, at least zero; dt: Finite search duration in t, at least zero                                                                                                                                                                                                                                                                                                                                            | `encounter::linear_collision_time`        |
| [`NBODY.MERGE_PAIR`](#nbodymerge_pair)                                     | mu1: Finite nonnegative G times mass in L^3/t^2; total must be positive; r1: Finite position in L; three components; v1: Finite velocity in L/t; three components; mu2: Finite nonnegative G times mass in L^3/t^2; total must be positive; r2: Finite position in L; three components; v2: Finite velocity in L/t; three components                                                                                                                                                                                                                                                                                               | `encounter::merge_pair`                   |
| [`NBODY.CHANGEOVER_WEIGHT`](#nbodychangeover_weight)                       | r: Finite separation in L, at least zero; r_crit: Finite critical radius in L, greater than zero                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | `encounter::changeover_weight`            |
| [`NBODY.CHANGEOVER_WEIGHT_DERIVATIVE`](#nbodychangeover_weight_derivative) | r: Finite separation in L, at least zero; r_crit: Finite critical radius in L, greater than zero                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | `encounter::changeover_weight_derivative` |
| [`NBODY.MUTUAL_HILL_RADIUS`](#nbodymutual_hill_radius)                     | a1: Finite positive semimajor axis in L; a2: Finite positive semimajor axis in L; mu1: Finite nonnegative G times mass in L^3/t^2; mu2: Finite nonnegative G times mass in L^3/t^2; mu_central: Finite positive G times mass in L^3/t^2                                                                                                                                                                                                                                                                                                                                                                                            | `encounter::mutual_hill_radius`           |
| [`NBODY.ACCELERATIONS`](#nbodyaccelerations)                               | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; softening: Finite Plummer length in L, at least zero; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored                                                                                                                                                                                                                                                                                                                                              | `gravity::accelerations`                  |
| [`NBODY.ENERGY`](#nbodyenergy)                                             | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; softening: Finite Plummer length in L, at least zero                                                                                                                                                                                                                                                                                                                                                                         | `gravity::energy`                         |
| [`NBODY.YOSHIDA4`](#nbodyyoshida4)                                         | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; softening: Finite Plummer length in L, at least zero; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration                                                                                                                                      | `composition::yoshida4`                   |
| [`NBODY.TRIPLE_JUMP6`](#nbodytriple_jump6)                                 | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; softening: Finite Plummer length in L, at least zero; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration                                                                                                                                      | `composition::triple_jump6`               |
| [`NBODY.TRIPLE_JUMP8`](#nbodytriple_jump8)                                 | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; softening: Finite Plummer length in L, at least zero; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration                                                                                                                                      | `composition::triple_jump8`               |
| [`NBODY.SUZUKI4`](#nbodysuzuki4)                                           | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; softening: Finite Plummer length in L, at least zero; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration                                                                                                                                      | `composition::suzuki4`                    |
| [`NBODY.SUZUKI6`](#nbodysuzuki6)                                           | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; softening: Finite Plummer length in L, at least zero; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration                                                                                                                                      | `composition::suzuki6`                    |
| [`NBODY.MOMENTUM`](#nbodymomentum)                                         | mu: Nonempty finite nonnegative G times masses in L^3/t^2; vel: Finite velocities in L/t; three components per body, matching mu                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | `invariants::momentum`                    |
| [`NBODY.ANGULAR_MOMENTUM`](#nbodyangular_momentum)                         | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu                                                                                                                                                                                                                                                                                                                                                                                                                               | `invariants::angular_momentum`            |
| [`NBODY.CENTER_OF_MASS`](#nbodycenter_of_mass)                             | mu: Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu                                                                                                                                                                                                                                                                                                                                                                                                       | `invariants::center_of_mass`              |
| [`NBODY.TO_CENTER_OF_MASS_FRAME`](#nbodyto_center_of_mass_frame)           | mu: Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu                                                                                                                                                                                                                                                                                                                                                                                                       | `invariants::to_center_of_mass_frame`     |
| [`NBODY.MOMENT_OF_INERTIA`](#nbodymoment_of_inertia)                       | mu: Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive; pos: Finite positions in L; three components per body, matching mu                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | `invariants::moment_of_inertia`           |
| [`NBODY.MOMENT_OF_INERTIA_RATE`](#nbodymoment_of_inertia_rate)             | mu: Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu                                                                                                                                                                                                                                                                                                                                                                                                       | `invariants::moment_of_inertia_rate`      |
| [`NBODY.INERTIA_TENSOR`](#nbodyinertia_tensor)                             | mu: Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive; pos: Finite positions in L; three components per body, matching mu                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | `invariants::inertia_tensor`              |
| [`NBODY.TO_JACOBI`](#nbodyto_jacobi)                                       | mu: Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; out_pos: Output positions in L; three components per body; contents ignored; out_vel: Output velocities in L/t; three components per body; contents ignored                                                                                                                                                                                                                                     | `jacobi::to_jacobi`                       |
| [`NBODY.FROM_JACOBI`](#nbodyfrom_jacobi)                                   | mu: Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; out_pos: Output positions in L; three components per body; contents ignored; out_vel: Output velocities in L/t; three components per body; contents ignored                                                                                                                                                                                                                                     | `jacobi::from_jacobi`                     |
| [`NBODY.KEPLER_DRIFT`](#nbodykepler_drift)                                 | gm: Finite positive gravitational parameter in L^3/t^2; pos: Three finite components in L; nonzero position; vel: Three finite components in L/t; dt: Signed finite interval in t; zero allowed                                                                                                                                                                                                                                                                                                                                                                                                                                    | `jacobi::kepler_drift`                    |
| [`NBODY.LEAPFROG_KDK`](#nbodyleapfrog_kdk)                                 | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; softening: Finite nonnegative Plummer length in L; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration                                                                                                                                         | `leapfrog::leapfrog_kdk`                  |
| [`NBODY.LEAPFROG_DKD`](#nbodyleapfrog_dkd)                                 | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; softening: Finite nonnegative Plummer length in L; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration                                                                                                                                         | `leapfrog::leapfrog_dkd`                  |
| [`NBODY.WISDOM_HOLMAN`](#nbodywisdom_holman)                               | mu: Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; jpos: Jacobi workspace in L; three components per body, contents unspecified; jvel: Jacobi workspace in L/t; three components per body, contents unspecified; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration | `jacobi::wisdom_holman`                   |
| [`NBODY.LEAPFROG_KDK_COMPENSATED`](#nbodyleapfrog_kdk_compensated)         | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; corr: Finite corrections: 3n position values (L), then 3n velocity values (L/t); initialize to zero, retain across calls; softening: Finite nonnegative Plummer length in L; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration               | `leapfrog::leapfrog_kdk_compensated`      |
| [`NBODY.MIN_FREE_FALL_TIME`](#nbodymin_free_fall_time)                     | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | `timescales::min_free_fall_time`          |
| [`NBODY.MIN_CROSSING_TIME`](#nbodymin_crossing_time)                       | pos: Nonempty finite positions in L; three components per body; vel: Finite velocities in L/t; three components per body, matching pos                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | `timescales::min_crossing_time`           |
| [`NBODY.HILL_RADIUS`](#nbodyhill_radius)                                   | a: Finite positive semimajor axis in L; e: Finite dimensionless eccentricity in [0, 1); mu_body: Finite nonnegative G times mass in L^3/t^2; mu_central: Finite positive G times mass in L^3/t^2                                                                                                                                                                                                                                                                                                                                                                                                                                   | `timescales::hill_radius`                 |
| [`NBODY.VIRIAL_RATIO`](#nbodyvirial_ratio)                                 | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; softening: Finite nonnegative Plummer length in L                                                                                                                                                                                                                                                                                                                                                                            | `timescales::virial_ratio`                |
| [`NBODY.PAIR_SEMI_MAJOR_AXIS`](#nbodypair_semi_major_axis)                 | mu_pair: Finite positive total G times mass in L^3/t^2; dr: Three finite relative position components in L; nonzero; dv: Three finite relative velocity components in L/t                                                                                                                                                                                                                                                                                                                                                                                                                                                          | `timescales::pair_semi_major_axis`        |
| [`NBODY.PAIR_ECCENTRICITY`](#nbodypair_eccentricity)                       | mu_pair: Finite positive total G times mass in L^3/t^2; dr: Three finite relative position components in L; nonzero; dv: Three finite relative velocity components in L/t                                                                                                                                                                                                                                                                                                                                                                                                                                                          | `timescales::pair_eccentricity`           |
| [`NBODY.MIN_PAIR_PERIOD`](#nbodymin_pair_period)                           | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching pos                                                                                                                                                                                                                                                                                                                                                                                                                              | `timescales::min_pair_period`             |

Office.js vector results spill down a column. Records spill across one row. The XLL spills all nonscalar results across one row. Leave the output cells empty. Ranges are read in row order. Put x, y, z for each body next to each other, then the next body. Each range cell must be numeric and finite. `steps` is a whole number from 0 through 4294967295.

### NBODY.KICK

**In plain words:** Changes velocity with a fixed acceleration over a time interval.

**Call:** `=NBODY.KICK(vel, acc, h)`

**Inputs:**

| Name  | Type and size              | Unit | Meaning                   | Limits                                                                            |
| ----- | -------------------------- | ---- | ------------------------- | --------------------------------------------------------------------------------- |
| `vel` | numeric range; 3n values   | L/t  | Velocities, in body order | Velocities in L/t; finite values, matching acc length, three components per body. |
| `acc` | numeric range; 3n values   | L/t² | Work accelerations        | Accelerations in L/t^2; finite values, matching vel length.                       |
| `h`   | number or one numeric cell | t    | Time interval             | Signed finite interval in t.                                                      |

**Result:** Velocities in L/t, as a column in body and component order. Result unit: L/t.

**Errors:** `#NUM!` means invalid input or no finite result. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.KICK({0,0,0,0,1,0}, {0,0,0,0,0,0}, 0.1)
```

```text
0 0 0 0 1 0
```

**Method:** Uses velocity plus interval times acceleration.

### NBODY.DRIFT

**In plain words:** Changes position with a fixed velocity over a time interval.

**Call:** `=NBODY.DRIFT(pos, vel, h)`

**Inputs:**

| Name  | Type and size              | Unit | Meaning                   | Limits                                                                         |
| ----- | -------------------------- | ---- | ------------------------- | ------------------------------------------------------------------------------ |
| `pos` | numeric range; 3n values   | L    | Positions, in body order  | Positions in L; finite values, matching vel length, three components per body. |
| `vel` | numeric range; 3n values   | L/t  | Velocities, in body order | Velocities in L/t; finite values, matching pos length.                         |
| `h`   | number or one numeric cell | t    | Time interval             | Signed finite interval in t.                                                   |

**Result:** Positions in L, as a column in body and component order. Result unit: L.

**Errors:** `#NUM!` means invalid input or no finite result. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.DRIFT({0,0,0,1,0,0}, {0,0,0,0,1,0}, 0.1)
```

```text
0 0 0 1 0.1 0
```

**Method:** Uses position plus interval times velocity.

### NBODY.ADD

**In plain words:** Adds two vectors, one component at a time.

**Call:** `=NBODY.ADD(a, b)`

**Inputs:**

| Name | Type and size           | Unit       | Meaning                                  | Limits                                                     |
| ---- | ----------------------- | ---------- | ---------------------------------------- | ---------------------------------------------------------- |
| `a`  | numeric range; 3 values | input unit | First vector; orbit size for HILL_RADIUS | Three components in the same units as b; no checked range. |
| `b`  | numeric range; 3 values | input unit | Second vector                            | Three components in the same units as a; no checked range. |

**Result:** Three components in the input units, as a column. Result unit: input unit.

**Errors:** `#NUM!` means invalid input or no finite result. Supply complete three-component vectors. These vector formulas do not check finite values; a nonfinite result can propagate. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.ADD({3,4,0}, {1,0,0})
```

```text
4 4 0
```

**Method:** Uses component sums.

### NBODY.SUB

**In plain words:** Subtracts the second vector from the first, one component at a time.

**Call:** `=NBODY.SUB(a, b)`

**Inputs:**

| Name | Type and size           | Unit       | Meaning                                  | Limits                                                     |
| ---- | ----------------------- | ---------- | ---------------------------------------- | ---------------------------------------------------------- |
| `a`  | numeric range; 3 values | input unit | First vector; orbit size for HILL_RADIUS | Three components in the same units as b; no checked range. |
| `b`  | numeric range; 3 values | input unit | Second vector                            | Three components in the same units as a; no checked range. |

**Result:** Three components in the input units, as a column. Result unit: input unit.

**Errors:** `#NUM!` means invalid input or no finite result. Supply complete three-component vectors. These vector formulas do not check finite values; a nonfinite result can propagate. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.SUB({3,4,0}, {1,0,0})
```

```text
2 4 0
```

**Method:** Uses component differences.

### NBODY.SCALE

**In plain words:** Multiplies each component of a vector by a number.

**Call:** `=NBODY.SCALE(s, a)`

**Inputs:**

| Name | Type and size              | Unit        | Meaning                                  | Limits                                              |
| ---- | -------------------------- | ----------- | ---------------------------------------- | --------------------------------------------------- |
| `s`  | number or one numeric cell | factor unit | Scale factor                             | Scalar; no checked range, in scalar units.          |
| `a`  | numeric range; 3 values    | input unit  | First vector; orbit size for HILL_RADIUS | Three components; no checked range, in input units. |

**Result:** Column in scalar times input units. Result unit: factor times input unit.

**Errors:** `#NUM!` means invalid input or no finite result. Supply complete three-component vectors. These vector formulas do not check finite values; a nonfinite result can propagate. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.SCALE(2, {3,4,0})
```

```text
6 8 0
```

**Method:** Uses scalar multiplication.

### NBODY.DOT

**In plain words:** Multiplies matching vector components and adds the three products.

**Call:** `=NBODY.DOT(a, b)`

**Inputs:**

| Name | Type and size           | Unit       | Meaning                                  | Limits                                              |
| ---- | ----------------------- | ---------- | ---------------------------------------- | --------------------------------------------------- |
| `a`  | numeric range; 3 values | input unit | First vector; orbit size for HILL_RADIUS | Three components; no checked range, in input units. |
| `b`  | numeric range; 3 values | input unit | Second vector                            | Three components; no checked range, in input units. |

**Result:** Scalar in the product of input units. Result unit: product of input units.

**Errors:** `#NUM!` means invalid input or no finite result. Supply complete three-component vectors. These vector formulas do not check finite values; a nonfinite result can propagate. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.DOT({3,4,0}, {1,0,0})
```

```text
3
```

**Method:** Uses the sum of three component products.

### NBODY.CROSS

**In plain words:** Gives a vector at right angles to both input vectors.

**Call:** `=NBODY.CROSS(a, b)`

**Inputs:**

| Name | Type and size           | Unit       | Meaning                                  | Limits                                              |
| ---- | ----------------------- | ---------- | ---------------------------------------- | --------------------------------------------------- |
| `a`  | numeric range; 3 values | input unit | First vector; orbit size for HILL_RADIUS | Three components; no checked range, in input units. |
| `b`  | numeric range; 3 values | input unit | Second vector                            | Three components; no checked range, in input units. |

**Result:** Column in the product of input units. Result unit: product of input units.

**Errors:** `#NUM!` means invalid input or no finite result. Supply complete three-component vectors. These vector formulas do not check finite values; a nonfinite result can propagate. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.CROSS({3,4,0}, {1,0,0})
```

```text
0 0 -4
```

**Method:** Uses the right-handed vector cross product.

### NBODY.NORM

**In plain words:** Tells you the length of a vector.

**Call:** `=NBODY.NORM(a)`

**Inputs:**

| Name | Type and size           | Unit       | Meaning                                  | Limits                                              |
| ---- | ----------------------- | ---------- | ---------------------------------------- | --------------------------------------------------- |
| `a`  | numeric range; 3 values | input unit | First vector; orbit size for HILL_RADIUS | Three components; no checked range, in input units. |

**Result:** Length in input units. Result unit: input unit.

**Errors:** `#NUM!` means invalid input or no finite result. Supply complete three-component vectors. These vector formulas do not check finite values; a nonfinite result can propagate. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.NORM({3,4,0})
```

```text
5
```

**Method:** Uses the square root of the sum of squared components.

### NBODY.CLOSEST_PAIR

**In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

**Call:** `=NBODY.CLOSEST_PAIR(pos)`

**Inputs:**

| Name  | Type and size            | Unit | Meaning                  | Limits                                                             |
| ----- | ------------------------ | ---- | ------------------------ | ------------------------------------------------------------------ |
| `pos` | numeric range; 3n values | L    | Positions, in body order | Finite positions in L; at least two bodies, three components each. |

**Result:** One row: i, j (zero-based), distance (L). Three entries: zero-based i, zero-based j, distance (L). The first pair wins a tie.

**Errors:** `#NUM!` means invalid input or no finite result. A value is not finite, or there are fewer than two bodies, or the distance is not finite. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.CLOSEST_PAIR({0,0,0,1,0,0})
```

```text
0 1 1
```

**Method:** Compares the squared distance of every pair.

### NBODY.LINEAR_CLOSEST_APPROACH

**In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

**Call:** `=NBODY.LINEAR_CLOSEST_APPROACH(r1, v1, r2, v2, dt)`

**Inputs:**

| Name | Type and size              | Unit | Meaning                      | Limits                                      |
| ---- | -------------------------- | ---- | ---------------------------- | ------------------------------------------- |
| `r1` | numeric range; 3 values    | L    | First position               | Finite position in L; three components.     |
| `v1` | numeric range; 3 values    | L/t  | First velocity               | Finite velocity in L/t; three components.   |
| `r2` | numeric range; 3 values    | L    | Second position              | Finite position in L; three components.     |
| `v2` | numeric range; 3 values    | L/t  | Second velocity              | Finite velocity in L/t; three components.   |
| `dt` | number or one numeric cell | t    | Time step or search interval | Finite search duration in t, at least zero. |

**Result:** One row: time (t), distance (L). Two entries: time (t), distance (L).

**Errors:** `#NUM!` means invalid input or no finite result. A value is not finite, `dt` is below 0, or the result is not finite. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.LINEAR_CLOSEST_APPROACH({0,0,0}, {0,0,0}, {1,0,0}, {-1,0,0}, 2)
```

```text
1 0
```

**Method:** Finds the minimum of the distance on a straight path, within the time window.

### NBODY.LINEAR_COLLISION_TIME

**In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

**Call:** `=NBODY.LINEAR_COLLISION_TIME(r1, v1, r2, v2, radius_sum, dt)`

**Inputs:**

| Name         | Type and size              | Unit | Meaning                      | Limits                                      |
| ------------ | -------------------------- | ---- | ---------------------------- | ------------------------------------------- |
| `r1`         | numeric range; 3 values    | L    | First position               | Finite position in L; three components.     |
| `v1`         | numeric range; 3 values    | L/t  | First velocity               | Finite velocity in L/t; three components.   |
| `r2`         | numeric range; 3 values    | L    | Second position              | Finite position in L; three components.     |
| `v2`         | numeric range; 3 values    | L/t  | Second velocity              | Finite velocity in L/t; three components.   |
| `radius_sum` | number or one numeric cell | L    | Sum of body radii            | Finite sum of radii in L, at least zero.    |
| `dt`         | number or one numeric cell | t    | Time step or search interval | Finite search duration in t, at least zero. |

**Result:** Contact time in t, or FALSE when there is no contact. The XLL gives `#NUM!` when no contact occurs within dt.

**Errors:** `#NUM!` means invalid input or no finite result. A value is not finite, `radius_sum` or `dt` is below 0, or the time is not finite. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.LINEAR_COLLISION_TIME({0,0,0}, {0,0,0}, {1,0,0}, {-1,0,0}, 0.1, 2)
```

```text
0.9
```

When the bodies move apart, Office.js returns `FALSE`. The XLL returns `#NUM!` for the same inputs.

```excel
=NBODY.LINEAR_COLLISION_TIME({0,0,0},{0,0,0},{1,0,0},{1,0,0},0.1,2)
```

```text
FALSE
```

**Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### NBODY.MERGE_PAIR

**In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

**Call:** `=NBODY.MERGE_PAIR(mu1, r1, v1, mu2, r2, v2)`

**Inputs:**

| Name  | Type and size              | Unit  | Meaning             | Limits                                                              |
| ----- | -------------------------- | ----- | ------------------- | ------------------------------------------------------------------- |
| `mu1` | number or one numeric cell | L³/t² | First mass times G  | Finite nonnegative G times mass in L^3/t^2; total must be positive. |
| `r1`  | numeric range; 3 values    | L     | First position      | Finite position in L; three components.                             |
| `v1`  | numeric range; 3 values    | L/t   | First velocity      | Finite velocity in L/t; three components.                           |
| `mu2` | number or one numeric cell | L³/t² | Second mass times G | Finite nonnegative G times mass in L^3/t^2; total must be positive. |
| `r2`  | numeric range; 3 values    | L     | Second position     | Finite position in L; three components.                             |
| `v2`  | numeric range; 3 values    | L/t   | Second velocity     | Finite velocity in L/t; three components.                           |

**Result:** One row: mu (L^3/t^2), pos x/y/z (L), vel x/y/z (L/t). Seven entries: mu (L³/t²), position x/y/z (L), velocity x/y/z (L/t).

**Errors:** `#NUM!` means invalid input or no finite result. A value is not finite, a mass is below 0, or both masses are 0. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.MERGE_PAIR(0.001, {0,0,0}, {0,0,0}, 0.002, {1,0,0}, {-1,0,0})
```

```text
0.003 0.666666666667 0 0 -0.666666666667 0 0
```

**Method:** Takes the mass-weighted average of the positions and of the velocities.

### NBODY.CHANGEOVER_WEIGHT

**In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

**Call:** `=NBODY.CHANGEOVER_WEIGHT(r, r_crit)`

**Inputs:**

| Name     | Type and size              | Unit | Meaning                 | Limits                                          |
| -------- | -------------------------- | ---- | ----------------------- | ----------------------------------------------- |
| `r`      | number or one numeric cell | L    | Separation              | Finite separation in L, at least zero.          |
| `r_crit` | number or one numeric cell | L    | Outer changeover radius | Finite critical radius in L, greater than zero. |

**Result:** Dimensionless weight. Result unit: 1.

**Errors:** `#NUM!` means invalid input or no finite result. A value is not finite, `r` is below 0, or `r_crit` is not above 0. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.CHANGEOVER_WEIGHT(0.5, 1)
```

```text
0.396687496825
```

**Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### NBODY.CHANGEOVER_WEIGHT_DERIVATIVE

**In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

**Call:** `=NBODY.CHANGEOVER_WEIGHT_DERIVATIVE(r, r_crit)`

**Inputs:**

| Name     | Type and size              | Unit | Meaning                 | Limits                                          |
| -------- | -------------------------- | ---- | ----------------------- | ----------------------------------------------- |
| `r`      | number or one numeric cell | L    | Separation              | Finite separation in L, at least zero.          |
| `r_crit` | number or one numeric cell | L    | Outer changeover radius | Finite critical radius in L, greater than zero. |

**Result:** Radial slope in 1/L. Result unit: 1/L.

**Errors:** `#NUM!` means invalid input or no finite result. A value is not finite, `r` is below 0, `r_crit` is not above 0, or the result is not finite. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.CHANGEOVER_WEIGHT_DERIVATIVE(0.5, 1)
```

```text
2.03221053701
```

**Method:** Takes the exact slope of the same polynomial.

### NBODY.MUTUAL_HILL_RADIUS

**In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

**Call:** `=NBODY.MUTUAL_HILL_RADIUS(a1, a2, mu1, mu2, mu_central)`

**Inputs:**

| Name         | Type and size              | Unit  | Meaning              | Limits                                      |
| ------------ | -------------------------- | ----- | -------------------- | ------------------------------------------- |
| `a1`         | number or one numeric cell | L     | First orbit size     | Finite positive semimajor axis in L.        |
| `a2`         | number or one numeric cell | L     | Second orbit size    | Finite positive semimajor axis in L.        |
| `mu1`        | number or one numeric cell | L³/t² | First mass times G   | Finite nonnegative G times mass in L^3/t^2. |
| `mu2`        | number or one numeric cell | L³/t² | Second mass times G  | Finite nonnegative G times mass in L^3/t^2. |
| `mu_central` | number or one numeric cell | L³/t² | Central mass times G | Finite positive G times mass in L^3/t^2.    |

**Result:** Radius in L. Result unit: L.

**Errors:** `#NUM!` means invalid input or no finite result. A value is not finite, an orbit size is not above 0, a mass is below 0, `mu_central` is not above 0, or the result is not finite. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.MUTUAL_HILL_RADIUS(1, 1.2, 0.001, 0.002, 1)
```

```text
0.11
```

**Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### NBODY.ACCELERATIONS

**In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

**Call:** `=NBODY.ACCELERATIONS(mu, pos, softening, acc)`

**Inputs:**

| Name        | Type and size              | Unit  | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------- | ----- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | numeric range; n values    | L³/t² | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | numeric range; 3n values   | L     | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `softening` | number or one numeric cell | L     | Length to soften close forces | Finite Plummer length in L, at least zero.                                                   |
| `acc`       | numeric range; 3n values   | L/t²  | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |

**Result:** Acceleration column in L/t^2, body then component order. Result unit: L/t².

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.ACCELERATIONS({1,0.001}, {0,0,0,1,0,0}, 0, {0,0,0,0,0,0})
```

```text
0.001 0 0 -1 0 0
```

**Method:** Adds up the pull of every other body on each body, pair by pair.

### NBODY.ENERGY

**In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

**Call:** `=NBODY.ENERGY(mu, pos, vel, softening)`

**Inputs:**

| Name        | Type and size              | Unit  | Meaning                       | Limits                                                            |
| ----------- | -------------------------- | ----- | ----------------------------- | ----------------------------------------------------------------- |
| `mu`        | numeric range; n values    | L³/t² | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.            |
| `pos`       | numeric range; 3n values   | L     | Positions, in body order      | Finite positions in L; three components per body, matching mu.    |
| `vel`       | numeric range; 3n values   | L/t   | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu. |
| `softening` | number or one numeric cell | L     | Length to soften close forces | Finite Plummer length in L, at least zero.                        |

**Result:** G times energy in L^5/t^4. Result unit: L⁵/t⁴.

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.ENERGY({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, 0)
```

```text
-0.0005
```

**Method:** Adds the motion energy of each body to the pull energy of each pair.

### NBODY.YOSHIDA4

**In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

**Call:** `=NBODY.YOSHIDA4(mu, pos, vel, acc, softening, dt, steps)`

**Inputs:**

| Name        | Type and size              | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | numeric range; n values    | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | numeric range; 3n values   | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | numeric range; 3n values   | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | numeric range; 3n values   | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | number or one numeric cell | L           | Length to soften close forces | Finite Plummer length in L, at least zero.                                                   |
| `dt`        | number or one numeric cell | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | number or one numeric cell | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** One row: pos (L), vel (L/t), acc (L/t^2), each in body/component order. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries.

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. Your input cells remain unchanged after an error. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.YOSHIDA4({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0,0,0,0,0,0}, 0, 0.01, 1)
```

```text
4.9999583901e-8 1.66674363967e-10 0 0.999950000416 0.00999983332564 0 0.0000099998336226 4.99995864009e-8 0 -0.0099998336226 0.999950000414 0 0.000999949061201 0.00000324391306466 0 -0.999949061201 -0.00324391306466 0
```

**Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### NBODY.TRIPLE_JUMP6

**In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

**Call:** `=NBODY.TRIPLE_JUMP6(mu, pos, vel, acc, softening, dt, steps)`

**Inputs:**

| Name        | Type and size              | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | numeric range; n values    | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | numeric range; 3n values   | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | numeric range; 3n values   | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | numeric range; 3n values   | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | number or one numeric cell | L           | Length to soften close forces | Finite Plummer length in L, at least zero.                                                   |
| `dt`        | number or one numeric cell | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | number or one numeric cell | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** One row: pos (L), vel (L/t), acc (L/t^2), each in body/component order. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries.

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. Your input cells remain unchanged after an error. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.TRIPLE_JUMP6({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0,0,0,0,0,0}, 0, 0.01, 1)
```

```text
4.99995841679e-8 1.666658418e-10 0 0.999950000416 0.00999983333416 0 0.00000999983366746 4.99995866679e-8 0 -0.00999983366746 0.999950000413 0 0.000999934833173 0.0000020639105597 0 -0.999934833173 -0.0020639105597 0
```

**Method:** Sixth-order triple-jump composition built on `yoshida4`.

### NBODY.TRIPLE_JUMP8

**In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

**Call:** `=NBODY.TRIPLE_JUMP8(mu, pos, vel, acc, softening, dt, steps)`

**Inputs:**

| Name        | Type and size              | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | numeric range; n values    | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | numeric range; 3n values   | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | numeric range; 3n values   | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | numeric range; 3n values   | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | number or one numeric cell | L           | Length to soften close forces | Finite Plummer length in L, at least zero.                                                   |
| `dt`        | number or one numeric cell | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | number or one numeric cell | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** One row: pos (L), vel (L/t), acc (L/t^2), each in body/component order. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries.

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. Your input cells remain unchanged after an error. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.TRIPLE_JUMP8({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0,0,0,0,0,0}, 0, 0.01, 1)
```

```text
4.9999584168e-8 1.66665840002e-10 0 0.999950000416 0.00999983333416 0 0.00000999983366748 4.9999586668e-8 0 -0.00999983366748 0.999950000413 0 0.000999920809773 0.00000114197504304 0 -0.999920809773 -0.00114197504304 0
```

**Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### NBODY.SUZUKI4

**In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

**Call:** `=NBODY.SUZUKI4(mu, pos, vel, acc, softening, dt, steps)`

**Inputs:**

| Name        | Type and size              | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | numeric range; n values    | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | numeric range; 3n values   | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | numeric range; 3n values   | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | numeric range; 3n values   | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | number or one numeric cell | L           | Length to soften close forces | Finite Plummer length in L, at least zero.                                                   |
| `dt`        | number or one numeric cell | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | number or one numeric cell | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** One row: pos (L), vel (L/t), acc (L/t^2), each in body/component order. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries.

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. Your input cells remain unchanged after an error. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.SUZUKI4({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0,0,0,0,0,0}, 0, 0.01, 1)
```

```text
4.99995841631e-8 1.66666113114e-10 0 0.999950000416 0.00999983333389 0 0.00000999983366677 4.99995866631e-8 0 -0.00999983366677 0.999950000413 0 0.000999964340782 0.00000792743265663 0 -0.999964340782 -0.00792743265663 0
```

**Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### NBODY.SUZUKI6

**In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

**Call:** `=NBODY.SUZUKI6(mu, pos, vel, acc, softening, dt, steps)`

**Inputs:**

| Name        | Type and size              | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | numeric range; n values    | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | numeric range; 3n values   | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | numeric range; 3n values   | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | numeric range; 3n values   | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | number or one numeric cell | L           | Length to soften close forces | Finite Plummer length in L, at least zero.                                                   |
| `dt`        | number or one numeric cell | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | number or one numeric cell | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** One row: pos (L), vel (L/t), acc (L/t^2), each in body/component order. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries.

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. Your input cells remain unchanged after an error. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.SUZUKI6({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0,0,0,0,0,0}, 0, 0.01, 1)
```

```text
4.9999584168e-8 1.66665840002e-10 0 0.999950000416 0.00999983333416 0 0.00000999983366748 4.9999586668e-8 0 -0.00999983366748 0.999950000413 0 0.000999956919805 0.00000922670304627 0 -0.999956919805 -0.00922670304627 0
```

**Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### NBODY.MOMENTUM

**In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

**Call:** `=NBODY.MOMENTUM(mu, vel)`

**Inputs:**

| Name  | Type and size            | Unit  | Meaning                   | Limits                                                            |
| ----- | ------------------------ | ----- | ------------------------- | ----------------------------------------------------------------- |
| `mu`  | numeric range; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2.            |
| `vel` | numeric range; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching mu. |

**Result:** Three-component column in L^4/t^3. Result unit: L⁴/t³.

**Errors:** `#NUM!` means invalid input or no finite result. Wrong list length, or a value that is not finite or is below its limit. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.MOMENTUM({1,0.001}, {0,0,0,0,1,0})
```

```text
0 0.001 0
```

**Method:** Adds the mass times the velocity of every body.

### NBODY.ANGULAR_MOMENTUM

**In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

**Call:** `=NBODY.ANGULAR_MOMENTUM(mu, pos, vel)`

**Inputs:**

| Name  | Type and size            | Unit  | Meaning                   | Limits                                                            |
| ----- | ------------------------ | ----- | ------------------------- | ----------------------------------------------------------------- |
| `mu`  | numeric range; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2.            |
| `pos` | numeric range; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.    |
| `vel` | numeric range; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching mu. |

**Result:** Three-component column in L^5/t^3. Result unit: L⁵/t³.

**Errors:** `#NUM!` means invalid input or no finite result. Wrong list length, or a value that is not finite or is below its limit. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.ANGULAR_MOMENTUM({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0})
```

```text
0 0 0.001
```

**Method:** Adds the mass times the cross product of position and velocity of every body.

### NBODY.CENTER_OF_MASS

**In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

**Call:** `=NBODY.CENTER_OF_MASS(mu, pos, vel)`

**Inputs:**

| Name  | Type and size            | Unit  | Meaning                   | Limits                                                                         |
| ----- | ------------------------ | ----- | ------------------------- | ------------------------------------------------------------------------------ |
| `mu`  | numeric range; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | numeric range; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.                 |
| `vel` | numeric range; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching mu.              |

**Result:** One row: pos (L), vel (L/t), each in body/component order. Position components have unit L. Velocity components have unit L/t. All positions come before all velocities.

**Errors:** `#NUM!` means invalid input or no finite result. Wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.CENTER_OF_MASS({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0})
```

```text
0.000999000999001 0 0 0 0.000999000999001 0
```

**Method:** Takes the mass-weighted average of the positions and of the velocities.

### NBODY.TO_CENTER_OF_MASS_FRAME

**In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

**Call:** `=NBODY.TO_CENTER_OF_MASS_FRAME(mu, pos, vel)`

**Inputs:**

| Name  | Type and size            | Unit  | Meaning                   | Limits                                                                         |
| ----- | ------------------------ | ----- | ------------------------- | ------------------------------------------------------------------------------ |
| `mu`  | numeric range; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | numeric range; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.                 |
| `vel` | numeric range; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching mu.              |

**Result:** One row: pos (L), vel (L/t), each in body/component order. Position components have unit L. Velocity components have unit L/t. All positions come before all velocities.

**Errors:** `#NUM!` means invalid input or no finite result. Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.TO_CENTER_OF_MASS_FRAME({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0})
```

```text
-0.000999000999001 0 0 0.999000999001 0 0 0 -0.000999000999001 0 0 0.999000999001 0
```

**Method:** Subtracts the balance point from each position and its velocity from each velocity.

### NBODY.MOMENT_OF_INERTIA

**In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

**Call:** `=NBODY.MOMENT_OF_INERTIA(mu, pos)`

**Inputs:**

| Name  | Type and size            | Unit  | Meaning                   | Limits                                                                         |
| ----- | ------------------------ | ----- | ------------------------- | ------------------------------------------------------------------------------ |
| `mu`  | numeric range; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | numeric range; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.                 |

**Result:** L^5/t^2. Result unit: L⁵/t².

**Errors:** `#NUM!` means invalid input or no finite result. Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.MOMENT_OF_INERTIA({1,0.001}, {0,0,0,1,0,0})
```

```text
0.000999000999001
```

**Method:** Adds the mass times the squared distance from the balance point.

### NBODY.MOMENT_OF_INERTIA_RATE

**In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

**Call:** `=NBODY.MOMENT_OF_INERTIA_RATE(mu, pos, vel)`

**Inputs:**

| Name  | Type and size            | Unit  | Meaning                   | Limits                                                                         |
| ----- | ------------------------ | ----- | ------------------------- | ------------------------------------------------------------------------------ |
| `mu`  | numeric range; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | numeric range; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.                 |
| `vel` | numeric range; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching mu.              |

**Result:** L^5/t^3. Result unit: L⁵/t³.

**Errors:** `#NUM!` means invalid input or no finite result. Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.MOMENT_OF_INERTIA_RATE({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0})
```

```text
0
```

**Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### NBODY.INERTIA_TENSOR

**In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

**Call:** `=NBODY.INERTIA_TENSOR(mu, pos)`

**Inputs:**

| Name  | Type and size            | Unit  | Meaning                   | Limits                                                                         |
| ----- | ------------------------ | ----- | ------------------------- | ------------------------------------------------------------------------------ |
| `mu`  | numeric range; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | numeric range; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.                 |

**Result:** L^5/t^2, as a column in tensor row order. Nine entries in row order: Ixx, Ixy, Ixz, Iyx, Iyy, Iyz, Izx, Izy, Izz. Unit L⁵/t².

**Errors:** `#NUM!` means invalid input or no finite result. Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.INERTIA_TENSOR({1,0.001}, {0,0,0,1,0,0})
```

```text
0 0 0 0 0.000999000999001 0 0 0 0.000999000999001
```

**Method:** Builds the table from the offsets of the bodies from the balance point.

### NBODY.TO_JACOBI

**In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

**Call:** `=NBODY.TO_JACOBI(mu, pos, vel, out_pos, out_vel)`

**Inputs:**

| Name      | Type and size            | Unit  | Meaning                   | Limits                                                                              |
| --------- | ------------------------ | ----- | ------------------------- | ----------------------------------------------------------------------------------- |
| `mu`      | numeric range; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive. |
| `pos`     | numeric range; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.                      |
| `vel`     | numeric range; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching mu.                   |
| `out_pos` | numeric range; 3n values | L     | Work output positions     | Output positions in L; three components per body; contents ignored.                 |
| `out_vel` | numeric range; 3n values | L/t   | Work output velocities    | Output velocities in L/t; three components per body; contents ignored.              |

**Result:** One row: out_pos (L), out_vel (L/t), in body/component order. Position components have unit L. Velocity components have unit L/t. All positions come before all velocities.

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.TO_JACOBI({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0,0,0,1,0,0}, {0,0,0,0,1,0})
```

```text
0.000999000999001 0 0 1 0 0 0 0.000999000999001 0 0 1 0
```

**Method:** Builds each coordinate from the balance point of the earlier bodies.

### NBODY.FROM_JACOBI

**In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

**Call:** `=NBODY.FROM_JACOBI(mu, pos, vel, out_pos, out_vel)`

**Inputs:**

| Name      | Type and size            | Unit  | Meaning                   | Limits                                                                              |
| --------- | ------------------------ | ----- | ------------------------- | ----------------------------------------------------------------------------------- |
| `mu`      | numeric range; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive. |
| `pos`     | numeric range; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.                      |
| `vel`     | numeric range; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching mu.                   |
| `out_pos` | numeric range; 3n values | L     | Work output positions     | Output positions in L; three components per body; contents ignored.                 |
| `out_vel` | numeric range; 3n values | L/t   | Work output velocities    | Output velocities in L/t; three components per body; contents ignored.              |

**Result:** One row: out_pos (L), out_vel (L/t), in body/component order. Position components have unit L. Velocity components have unit L/t. All positions come before all velocities.

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.FROM_JACOBI({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0,0,0,1,0,0}, {0,0,0,0,1,0})
```

```text
-0.000999000999001 0 0 0.999000999001 0 0 0 -0.000999000999001 0 0 0.999000999001 0
```

**Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### NBODY.KEPLER_DRIFT

**In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

**Call:** `=NBODY.KEPLER_DRIFT(gm, pos, vel, dt)`

**Inputs:**

| Name  | Type and size              | Unit  | Meaning                      | Limits                                              |
| ----- | -------------------------- | ----- | ---------------------------- | --------------------------------------------------- |
| `gm`  | number or one numeric cell | L³/t² | Total mass times G           | Finite positive gravitational parameter in L^3/t^2. |
| `pos` | numeric range; 3n values   | L     | Positions, in body order     | Three finite components in L; nonzero position.     |
| `vel` | numeric range; 3n values   | L/t   | Velocities, in body order    | Three finite components in L/t.                     |
| `dt`  | number or one numeric cell | t     | Time step or search interval | Signed finite interval in t; zero allowed.          |

**Result:** One row: pos x/y/z (L), vel x/y/z (L/t). Position components have unit L. Velocity components have unit L/t. All positions come before all velocities.

**Errors:** `#NUM!` means invalid input or no finite result. `gm` is not above 0, or a value is not finite, or `pos` is zero. The solver does not converge in 50 steps, or the result is too big for the type. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.KEPLER_DRIFT(1, {1,0,0}, {0,1,0}, 0.01)
```

```text
0.999950000417 0.00999983333417 0 -0.00999983333417 0.999950000417 0
```

**Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### NBODY.LEAPFROG_KDK

**In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

**Call:** `=NBODY.LEAPFROG_KDK(mu, pos, vel, acc, softening, dt, steps)`

**Inputs:**

| Name        | Type and size              | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | numeric range; n values    | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | numeric range; 3n values   | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | numeric range; 3n values   | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | numeric range; 3n values   | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | number or one numeric cell | L           | Length to soften close forces | Finite nonnegative Plummer length in L.                                                      |
| `dt`        | number or one numeric cell | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | number or one numeric cell | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** One row: pos (L), vel (L/t), acc (L/t^2), in body/component order. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries.

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. Your input cells remain unchanged after an error. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.LEAPFROG_KDK({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0,0,0,0,0,0}, 0, 0.01, 1)
```

```text
5e-8 0 0 0.99995 0.01 0 0.00000999975048118 5.00000073121e-8 0 -0.00999975048118 0.999949999993 0 0.000999950096235 0.0000100000014624 0 -0.999950096235 -0.0100000014624 0
```

**Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### NBODY.LEAPFROG_DKD

**In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

**Call:** `=NBODY.LEAPFROG_DKD(mu, pos, vel, acc, softening, dt, steps)`

**Inputs:**

| Name        | Type and size              | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | numeric range; n values    | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | numeric range; 3n values   | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | numeric range; 3n values   | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | numeric range; 3n values   | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | number or one numeric cell | L           | Length to soften close forces | Finite nonnegative Plummer length in L.                                                      |
| `dt`        | number or one numeric cell | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | number or one numeric cell | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** One row: pos (L), vel (L/t), acc (L/t^2), in body/component order. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries.

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. Your input cells remain unchanged after an error. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.LEAPFROG_DKD({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0,0,0,0,0,0}, 0, 0.01, 1)
```

```text
4.99981250586e-8 2.49990625293e-10 0 0.999950001875 0.00999975000937 0 0.00000999962501172 4.99981250586e-8 0 -0.00999962501172 0.999950001875 0 0.000999962501172 0.00000499981250586 0 -0.999962501172 -0.00499981250586 0
```

**Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### NBODY.WISDOM_HOLMAN

**In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

**Call:** `=NBODY.WISDOM_HOLMAN(mu, pos, vel, acc, jpos, jvel, dt, steps)`

**Inputs:**

| Name    | Type and size              | Unit        | Meaning                      | Limits                                                                                       |
| ------- | -------------------------- | ----------- | ---------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`    | numeric range; n values    | L³/t²       | Mass of each body times G    | Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive.          |
| `pos`   | numeric range; 3n values   | L           | Positions, in body order     | Finite positions in L; three components per body, matching mu.                               |
| `vel`   | numeric range; 3n values   | L/t         | Velocities, in body order    | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`   | numeric range; 3n values   | L/t²        | Work accelerations           | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `jpos`  | numeric range; 3n values   | L           | Work Jacobi positions        | Jacobi workspace in L; three components per body, contents unspecified.                      |
| `jvel`  | numeric range; 3n values   | L/t         | Work Jacobi velocities       | Jacobi workspace in L/t; three components per body, contents unspecified.                    |
| `dt`    | number or one numeric cell | t           | Time step or search interval | Signed finite step size in t; zero allowed.                                                  |
| `steps` | number or one numeric cell | 1 (no unit) | Number of steps              | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** One row: pos (L), vel (L/t), acc (L/t^2), jpos (L), jvel (L/t), in body/component order. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries. Then Jacobi positions (L) and velocities (L/t).

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.WISDOM_HOLMAN({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0,0,0,0,0,0}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, 0.01, 1)
```

```text
4.99995841681e-8 1.6666584e-10 0 0.999950000416 0.00999983333416 0 0.00000999983366748 4.9999586668e-8 0 -0.00999983366748 0.999950000413 0 0.000999950100408 0.00000999983466746 0 -0.999950100408 -0.00999983466746 0 0.000999000999001 0.00000999000999001 0 0.999949950416 0.00999983316749 0 0 0.000999000999001 0 -0.0100098335011 0.999949950414 0
```

**Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### NBODY.LEAPFROG_KDK_COMPENSATED

**In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

**Call:** Office.js: `=NBODY.LEAPFROG_KDK_COMPENSATED(mu, pos, vel, acc, corr, softening, dt, steps)`. XLL: `=NBODY.LEAPFROG_KDK_COMPENSATED(mu, pos, vel, acc, pos_c, vel_c, softening, dt, steps)`.

**Inputs:**

| Name                        | Type and size                                                 | Unit        | Meaning                            | Limits                                                                                                              |
| --------------------------- | ------------------------------------------------------------- | ----------- | ---------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `mu`                        | numeric range; n values                                       | L³/t²       | Mass of each body times G          | Nonempty finite nonnegative G times masses in L^3/t^2.                                                              |
| `pos`                       | numeric range; 3n values                                      | L           | Positions, in body order           | Finite positions in L; three components per body, matching mu.                                                      |
| `vel`                       | numeric range; 3n values                                      | L/t         | Velocities, in body order          | Finite velocities in L/t; three components per body, matching mu.                                                   |
| `acc`                       | numeric range; 3n values                                      | L/t²        | Work accelerations                 | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored.                        |
| `pos_c`, `vel_c` (XLL only) | two numeric ranges; 3n values each                            | L, L/t      | Position corrections               | Finite corrections. Start at zero and retain the returned values between calls.                                     |
| `corr` (Office.js only)     | numeric range; 6n values (position then velocity corrections) | L then L/t  | Position then velocity corrections | Finite corrections: 3n position values (L), then 3n velocity values (L/t); initialize to zero, retain across calls. |
| `softening`                 | number or one numeric cell                                    | L           | Length to soften close forces      | Finite nonnegative Plummer length in L.                                                                             |
| `dt`                        | number or one numeric cell                                    | t           | Time step or search interval       | Signed finite step size in t; zero allowed.                                                                         |
| `steps`                     | number or one numeric cell                                    | 1 (no unit) | Number of steps                    | Dimensionless whole count in [0, 4294967295], checked before integration.                                           |

**Result:** One row: pos (L), vel (L/t), acc (L/t^2), pos_c (L), vel_c (L/t), in body/component order. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries. Then position corrections (L) and velocity corrections (L/t).

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. Your input cells remain unchanged after an error. A `corr` list has the wrong length or a value that is not finite. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.LEAPFROG_KDK_COMPENSATED({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0,0,0,0,0,0}, {0,0,0,0,0,0,0,0,0,0,0,0}, 0, 0.01, 1)
```

```text
5e-8 0 0 0.99995 0.01 0 0.00000999975048118 5.00000073121e-8 0 -0.00999975048118 0.999949999993 0 0.000999950096235 0.0000100000014624 0 -0.999950096235 -0.0100000014624 0 0 0 0 5.50910228894e-18 0 0 -8.47032947254e-22 0 0 8.67361737988e-19 -1.9671493167e-17 0
```

**Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### NBODY.MIN_FREE_FALL_TIME

**In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

**Call:** `=NBODY.MIN_FREE_FALL_TIME(mu, pos)`

**Inputs:**

| Name  | Type and size            | Unit  | Meaning                   | Limits                                                         |
| ----- | ------------------------ | ----- | ------------------------- | -------------------------------------------------------------- |
| `mu`  | numeric range; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2.         |
| `pos` | numeric range; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu. |

**Result:** t. Result unit: t.

**Errors:** `#NUM!` means invalid input or no finite result. Wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.MIN_FREE_FALL_TIME({1,0.001}, {0,0,0,1,0,0})
```

```text
0.999500374688
```

**Method:** Takes the smallest pair time over all pairs with mass.

### NBODY.MIN_CROSSING_TIME

**In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

**Call:** `=NBODY.MIN_CROSSING_TIME(pos, vel)`

**Inputs:**

| Name  | Type and size            | Unit | Meaning                   | Limits                                                             |
| ----- | ------------------------ | ---- | ------------------------- | ------------------------------------------------------------------ |
| `pos` | numeric range; 3n values | L    | Positions, in body order  | Nonempty finite positions in L; three components per body.         |
| `vel` | numeric range; 3n values | L/t  | Velocities, in body order | Finite velocities in L/t; three components per body, matching pos. |

**Result:** t. Result unit: t.

**Errors:** `#NUM!` means invalid input or no finite result. A list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.MIN_CROSSING_TIME({0,0,0,1,0,0}, {0,0,0,0,1,0})
```

```text
1
```

**Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### NBODY.HILL_RADIUS

**In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

**Call:** `=NBODY.HILL_RADIUS(a, e, mu_body, mu_central)`

**Inputs:**

| Name         | Type and size              | Unit        | Meaning                                  | Limits                                       |
| ------------ | -------------------------- | ----------- | ---------------------------------------- | -------------------------------------------- |
| `a`          | number or one numeric cell | L           | First vector; orbit size for HILL_RADIUS | Finite positive semimajor axis in L.         |
| `e`          | number or one numeric cell | 1 (no unit) | Orbit shape                              | Finite dimensionless eccentricity in [0, 1). |
| `mu_body`    | number or one numeric cell | L³/t²       | Orbiting mass times G                    | Finite nonnegative G times mass in L^3/t^2.  |
| `mu_central` | number or one numeric cell | L³/t²       | Central mass times G                     | Finite positive G times mass in L^3/t^2.     |

**Result:** L. Result unit: L.

**Errors:** `#NUM!` means invalid input or no finite result. A value is not finite, or one is outside its range. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.HILL_RADIUS(1, 0.1, 0.001, 1)
```

```text
0.0624025146916
```

**Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### NBODY.VIRIAL_RATIO

**In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

**Call:** `=NBODY.VIRIAL_RATIO(mu, pos, vel, softening)`

**Inputs:**

| Name        | Type and size              | Unit  | Meaning                       | Limits                                                            |
| ----------- | -------------------------- | ----- | ----------------------------- | ----------------------------------------------------------------- |
| `mu`        | numeric range; n values    | L³/t² | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.            |
| `pos`       | numeric range; 3n values   | L     | Positions, in body order      | Finite positions in L; three components per body, matching mu.    |
| `vel`       | numeric range; 3n values   | L/t   | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu. |
| `softening` | number or one numeric cell | L     | Length to soften close forces | Finite nonnegative Plummer length in L.                           |

**Result:** dimensionless units. Result unit: 1.

**Errors:** `#NUM!` means invalid input or no finite result. Wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and `softening` is 0, or the pull energy is not above 0. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.VIRIAL_RATIO({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, 0)
```

```text
1
```

**Method:** Divides twice the motion energy by the size of the pull energy.

### NBODY.PAIR_SEMI_MAJOR_AXIS

**In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

**Call:** `=NBODY.PAIR_SEMI_MAJOR_AXIS(mu_pair, dr, dv)`

**Inputs:**

| Name      | Type and size              | Unit  | Meaning                        | Limits                                                   |
| --------- | -------------------------- | ----- | ------------------------------ | -------------------------------------------------------- |
| `mu_pair` | number or one numeric cell | L³/t² | Sum of the pair masses times G | Finite positive total G times mass in L^3/t^2.           |
| `dr`      | numeric range; 3 values    | L     | Relative position              | Three finite relative position components in L; nonzero. |
| `dv`      | numeric range; 3 values    | L/t   | Relative velocity              | Three finite relative velocity components in L/t.        |

**Result:** L. Result unit: L.

**Errors:** `#NUM!` means invalid input or no finite result. A value is not finite, `mu_pair` is not above 0, or `dr` is zero. The result is not finite. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.PAIR_SEMI_MAJOR_AXIS(1, {1,0,0}, {0,1,0})
```

```text
1
```

**Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### NBODY.PAIR_ECCENTRICITY

**In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

**Call:** `=NBODY.PAIR_ECCENTRICITY(mu_pair, dr, dv)`

**Inputs:**

| Name      | Type and size              | Unit  | Meaning                        | Limits                                                   |
| --------- | -------------------------- | ----- | ------------------------------ | -------------------------------------------------------- |
| `mu_pair` | number or one numeric cell | L³/t² | Sum of the pair masses times G | Finite positive total G times mass in L^3/t^2.           |
| `dr`      | numeric range; 3 values    | L     | Relative position              | Three finite relative position components in L; nonzero. |
| `dv`      | numeric range; 3 values    | L/t   | Relative velocity              | Three finite relative velocity components in L/t.        |

**Result:** dimensionless units. Result unit: 1.

**Errors:** `#NUM!` means invalid input or no finite result. A value is not finite, `mu_pair` is not above 0, or `dr` is zero. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.PAIR_ECCENTRICITY(1, {1,0,0}, {0,1,0})
```

```text
0
```

**Method:** Takes the length of the eccentricity vector of the pair.

### NBODY.MIN_PAIR_PERIOD

**In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

**Call:** `=NBODY.MIN_PAIR_PERIOD(mu, pos, vel)`

**Inputs:**

| Name  | Type and size            | Unit  | Meaning                   | Limits                                                             |
| ----- | ------------------------ | ----- | ------------------------- | ------------------------------------------------------------------ |
| `mu`  | numeric range; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2.             |
| `pos` | numeric range; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.     |
| `vel` | numeric range; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching pos. |

**Result:** t. Result unit: t.

**Errors:** `#NUM!` means invalid input or no finite result. Wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.MIN_PAIR_PERIOD({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0})
```

```text
6.2706471482
```

**Method:** Computes the Kepler period of each bound pair and keeps the smallest.

## Uncertainty

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

This section is for a sheet that has a measured number and its standard deviation for each input. Existing formulas do not change: every function above keeps its name, arguments and result.

A cell holds one number, so the same name cannot give a value and a standard deviation. A function with `_U` at the end is added beside the plain function. Its arguments are the inputs in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0, which is an exact input. The standard deviation has the unit of its input. The result is one row of three cells: value, std_dev, note. The value has the same bits as the plain result. When every standard deviation is 0, std_dev is 0.

The note cell is empty, or it has the text `near_limit: <input>`. That text means that the nominal value plus or minus 2 standard deviations of that input leaves the range of the input. The result is complete; the note is not a failure. A nominal value outside the range, or a standard deviation that is negative, infinite or not a number, gives `#NUM!`; the Office.js error text names the input (`std_dev` for a bad standard deviation). An output that is unavailable has `#N/A` in the first two cells and the reason in the note cell.

| Plain function                                           | Function with standard deviations                                                                  |
| -------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| `NBODY.CHANGEOVER_WEIGHT(r, r_crit)`                     | `NBODY.CHANGEOVER_WEIGHT_U(r, r_crit, u_r, u_r_crit)`                                              |
| `NBODY.CHANGEOVER_WEIGHT_DERIVATIVE(r, r_crit)`          | `NBODY.CHANGEOVER_WEIGHT_DERIVATIVE_U(r, r_crit, u_r, u_r_crit)`                                   |
| `NBODY.MUTUAL_HILL_RADIUS(a1, a2, mu1, mu2, mu_central)` | `NBODY.MUTUAL_HILL_RADIUS_U(a1, a2, mu1, mu2, mu_central, u_a1, u_a2, u_mu1, u_mu2, u_mu_central)` |
| `NBODY.HILL_RADIUS(a, e, mu_body, mu_central)`           | `NBODY.HILL_RADIUS_U(a, e, mu_body, mu_central, u_a, u_e, u_mu_body, u_mu_central)`                |

The four names are `NBODY.CHANGEOVER_WEIGHT_U`, `NBODY.CHANGEOVER_WEIGHT_DERIVATIVE_U`, `NBODY.MUTUAL_HILL_RADIUS_U` and `NBODY.HILL_RADIUS_U`.

The plain call, then the call with standard deviations:

```excel
=NBODY.HILL_RADIUS(1,0.2,0.0003,1.3)
```

```text
0.0340232296226
```

```excel
=NBODY.HILL_RADIUS_U(1,0.2,0.0003,1.3,0.01,0.02,0.00001,0.03)
```

```text
0.0340232296226 0.00102501346763 ""
```

Here `e` is within 2 standard deviations of its lower limit 0, so the note names it:

```excel
=NBODY.HILL_RADIUS_U(1,0.01,0.0003,1.3,0,0.01,0,0)
```

```text
0.042103746658 0.000425290370283 "near_limit: e"
```

A function that Excel does not have today has no `_U` function. `henon_units_hm86` is in the uncertainty scope but has no Excel function, so it is listed here and not added. The [Excel XLL page](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel-xll.md#uncertainty) has the same functions for the XLL.

## Errors

The Rust status of a failed call maps to an Excel error cell:

| Rust status             | Excel error |
| ----------------------- | ----------- |
| invalid input, no value | `#NUM!`     |
| any other status        | `#VALUE!`   |

The hover message of the cell is the text of the wrapper error: the name of the input, a colon and
the reason, for example `a must be finite and above 0`.

Office.js returns `FALSE` when straight paths do not collide within the interval. The XLL returns `#NUM!` for that case. The XLL also gives `#NUM!` for malformed vectors and nonnumeric or nonfinite range cells. A range conversion or allocation failure gives `#VALUE!`. The XLL does not show C error details in a hover message. Correct the named input, the range size or the units.

## Number types

Both add-ins calculate with 64-bit floating point numbers (double precision). There is no single precision function. Excel displays fewer digits when a cell is narrow. Example results below use 12 significant digits and list spill cells in their order. Use the same length and time units for a whole call. `mu` is G times mass, in L³/t²; a zero mass is a test particle. Energy and momentum outputs include a factor of G. Divide by your G for physical mass units.

## Accuracy

The binding preserves the bits of the core calculation. Tests compare the results with calculations at 60 decimal digits and with NumPy and SciPy results. The report covers 19 functions. Its largest scaled error is 4.607 million for double precision (single precision is not exposed in Excel). These are multiples of machine precision times the case scale, not relative errors. Machine precision is about 2.22 × 10⁻¹⁶ for double and 1.19 × 10⁻⁷ for single. Difficult close pairs and large absolute coordinates can lose more digits.

The [validation report](https://github.com/ricemath/ricemath-nbody/blob/main/docs/validation-report.json) gives the measured values. These checks do not measure long-run energy conservation or speed.

## Release notes

- Unreleased: MATLAB, Octave and Excel bindings are available in this repository. No package archive or store listing is released for these bindings.
- 0.1.1: package and documentation fixes. The bindings use library version 0.1.1.
- 0.1.0: gravity, energy, conserved quantities, fixed time steps, Jacobi coordinates, close-pair checks and time scales.

Read the full [change log](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-nbody/issues).

## Technical notes

**Status**

The add-ins are built and sideloaded locally. There is no AppSource listing. The XLL is available in this repository.

**How it works**

- One shared runtime page (`excel/src/functions.html`) loads the WebAssembly module once and
  associates every function name with its handler.
- `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts`
  (`@customfunction`, `@param`, `@returns`). The gate checks that the file is current.
- The handlers flatten the ranges and call the wrapper `wasm/js/nbody.js`. The wasm module wraps the
  Rust functions named in the table above.

**Build and sideload**

These are owner steps. The gate does not run them. The URLs in the manifest are placeholders.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel: Insert > Add-ins > Upload My Add-in, and select the built manifest.

The online `office-addin-manifest validate` is an owner check; the gate does not run it.

**Lint and tests**

The gate runs these steps on the Excel files:

- `node excel/tools/addin.mjs functions-json --check` and `check-manifest`.
- `tsc` with strict options, `eslint --max-warnings 0` and `prettier --check`.
- `node --experimental-strip-types --test excel/tests/*.test.ts`; no Excel is needed.

The host tool prefix is installed with:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

An exception to a lint rule needs a reason on the same line:
`// eslint-disable-next-line <rule> -- <reason>`. Other forms fail the gate.

**Example**

Source: [excel/examples/example.ts](https://github.com/ricemath/ricemath-nbody/blob/main/excel/examples/example.ts). It prints the cells that an Excel
user sees. Run from the repository root after building the wasm module:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_nbody_wasm.wasm
```

`docs.test.ts` runs the example and compares its output with the following block.

<!-- expected output of excel/examples/example.ts -->

```text
=NBODY.NORM(A1:C1) -> 13
=NBODY.ENERGY(D1:D2, A2:F2, A3:F3, 0) -> -0.05
=NBODY.HILL_RADIUS(1, 0.1, 0.001, 1) -> 0.0624025146916
=NBODY.CLOSEST_PAIR(A2:I2) -> 0 1 1
=NBODY.CHANGEOVER_WEIGHT(0.5, 1) -> 0.396687496825
=NBODY.HILL_RADIUS(-1, 0.1, 0.001, 1) -> #NUM! (a: must be finite and above 0)
=NBODY.ADD(A1:B1, A1:C1) -> #VALUE! (too few values)
```

The source:

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/nbody.js";
import { setEngine } from "../src/engine.ts";
import {
  add,
  changeover_weight,
  closest_pair,
  energy,
  hill_radius,
  norm,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: node example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

/** Show a number with 12 significant digits, as a wide Excel cell does. */
function show(value: number): string {
  return String(Number(value.toPrecision(12)));
}

/** Show a result or the error cell with its hover message. */
function cell(formula: string, run: () => number | number[][]): string {
  try {
    const value = run();
    const cells = typeof value === "number" ? [value] : value.flat();
    return `${formula} -> ${cells.map(show).join(" ")}`;
  } catch (error: unknown) {
    const code = (error as { code?: unknown }).code;
    const message = error instanceof Error ? error.message : String(error);
    return `${formula} -> ${String(code)} (${message})`;
  }
}

const mu = [[1], [0.1]];
const pos = [[0, 0, 0, 1, 0, 0]];
const vel = [[0, 0, 0, 0, 1, 0]];

const lines = [
  cell("=NBODY.NORM(A1:C1)", () => norm([[3, 4, 12]])),
  cell("=NBODY.ENERGY(D1:D2, A2:F2, A3:F3, 0)", () => energy(mu, pos, vel, 0)),
  cell("=NBODY.HILL_RADIUS(1, 0.1, 0.001, 1)", () => hill_radius(1, 0.1, 0.001, 1)),
  cell("=NBODY.CLOSEST_PAIR(A2:I2)", () => closest_pair([[0, 0, 0, 1, 0, 0, 0, 3, 0]])),
  cell("=NBODY.CHANGEOVER_WEIGHT(0.5, 1)", () => changeover_weight(0.5, 1)),
  cell("=NBODY.HILL_RADIUS(-1, 0.1, 0.001, 1)", () => hill_radius(-1, 0.1, 0.001, 1)),
  cell("=NBODY.ADD(A1:B1, A1:C1)", () => add([[1, 2]], [[1, 2, 3]])),
];

console.log(lines.join("\n"));
```

---

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### NBODY.ACCELERATIONS_TILED_NHP07

**Name:** `NBODY.ACCELERATIONS_TILED_NHP07`

**In plain words:** Tells you how hard gravity pulls on each body, like ACCELERATIONS, but it works through the bodies in blocks. The answer is the same for any block size.

**Call:** `=NBODY.ACCELERATIONS_TILED_NHP07(mu, pos, softening, tile)`

**Inputs:**

| Name        | Type and size              | Unit  | Meaning                       | Limits                                            |
| ----------- | -------------------------- | ----- | ----------------------------- | ------------------------------------------------- |
| `mu`        | numeric range; n values    | L³/t² | Mass of each body times G     | Nonempty finite G times masses in L^3/t^2.        |
| `pos`       | numeric range; 3n values   | L     | Positions, in body order      | Finite positions in L; three components per body. |
| `softening` | number or one numeric cell | L     | Length to soften close forces | Finite Plummer length in L, at least zero.        |
| `tile`      | number or one numeric cell | none  | Bodies in one block           | Whole number, at least 1.                         |

**Result:** Acceleration column in L/t^2, body then component order. Result unit: L/t².

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length, a value is not finite, `mu` is negative, `softening` is negative, `tile` is below 1, or two bodies sit at the same place and `softening` is 0. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.ACCELERATIONS_TILED_NHP07({1,0.001}, {0,0,0,1,0,0}, 0, 1)
```

```text
0.001 0 0 -1 0 0
```

**Method:** Adds up the pull of the bodies block by block, pair by pair.

### NBODY.ACCELERATIONS_TREE_BH86

**Name:** `NBODY.ACCELERATIONS_TREE_BH86`

**In plain words:** Tells you the pull on each body with a tree of cells, which is faster for many bodies. With theta 0 it gives the exact sum.

**Call:** `=NBODY.ACCELERATIONS_TREE_BH86(mu, pos, softening, theta)`

**Inputs:**

| Name        | Type and size              | Unit  | Meaning                       | Limits                                            |
| ----------- | -------------------------- | ----- | ----------------------------- | ------------------------------------------------- |
| `mu`        | numeric range; n values    | L³/t² | Mass of each body times G     | Nonempty finite G times masses in L^3/t^2.        |
| `pos`       | numeric range; 3n values   | L     | Positions, in body order      | Finite positions in L; three components per body. |
| `softening` | number or one numeric cell | L     | Length to soften close forces | Finite Plummer length in L, at least zero.        |
| `theta`     | number or one numeric cell | none  | Opening angle                 | Finite, at least zero; 0 gives the direct sum.    |

**Result:** Acceleration column in L/t^2, body then component order. Result unit: L/t².

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length, a value is not finite, `mu` is negative, `softening` or `theta` is negative, or two bodies sit at the same place and `softening` is 0. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.ACCELERATIONS_TREE_BH86({1,0.001}, {0,0,0,1,0,0}, 0, 0)
```

```text
0.001 0 0 -1 0 0
```

**Method:** Groups far bodies into cells of a tree and uses one pull for each far cell.

### NBODY.TO_HENON_HM86

**Name:** `NBODY.TO_HENON_HM86`

**In plain words:** Rewrites a system in N-body (Henon) units, where the total mass is 1 and G is 1. You need it to compare systems of different size.

**Call:** `=NBODY.TO_HENON_HM86(mu, pos, vel)`

**Inputs:**

| Name  | Type and size            | Unit  | Meaning                   | Limits                                               |
| ----- | ------------------------ | ----- | ------------------------- | ---------------------------------------------------- |
| `mu`  | numeric range; n values  | L³/t² | Mass of each body times G | Nonempty finite G times masses in L^3/t^2.           |
| `pos` | numeric range; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body.    |
| `vel` | numeric range; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body. |

**Result:** One row: length (L), mass (M), time (t), then mu, pos and vel in Henon units. Result unit: mixed, as listed.

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length, a value is not finite, `mu` is negative or has a sum of 0, or the system is not bound. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.TO_HENON_HM86({1,1}, {-0.5,0,0,0.5,0,0}, {0,-0.5,0,0,0.5,0})
```

```text
1.33333333333 2 1.0886621079 0.5 0.5 -0.375 0 0 0.375 0 0 0 -0.408248290464 0 0 0.408248290464 0
```

**Method:** Moves to the centre of mass frame, then scales length, mass and time so that G, the total mass and the energy fit Henon units.

### NBODY.TO_PHYSICAL

**Name:** `NBODY.TO_PHYSICAL`

**In plain words:** Turns positions and velocities from system units into your own units.

**Call:** `=NBODY.TO_PHYSICAL(length, mass, time, pos, vel)`

**Inputs:**

| Name     | Type and size              | Unit         | Meaning     | Limits                                           |
| -------- | -------------------------- | ------------ | ----------- | ------------------------------------------------ |
| `length` | number or one numeric cell | L            | Length unit | Finite positive length unit in L.                |
| `mass`   | number or one numeric cell | M            | Mass unit   | Finite positive mass unit in M.                  |
| `time`   | number or one numeric cell | t            | Time unit   | Finite positive time unit in t.                  |
| `pos`    | numeric range; 3n values   | system units | Positions   | Finite positions in system units.                |
| `vel`    | numeric range; 3n values   | system units | Velocities  | Finite velocities in system units, matching pos. |

**Result:** One row: pos (L), then vel (L/t). Result unit: L and L/t.

**Errors:** `#NUM!` means invalid input or no finite result. A unit size is not above 0, a list has the wrong length, or a value or result is not finite. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.TO_PHYSICAL(2, 1, 4, {1,0,0}, {1,0,0})
```

```text
2 0 0 0.5 0 0
```

**Method:** Multiplies positions by the length unit and velocities by the length unit over the time unit.

### NBODY.FROM_PHYSICAL

**Name:** `NBODY.FROM_PHYSICAL`

**In plain words:** Turns positions and velocities from your own units into system units.

**Call:** `=NBODY.FROM_PHYSICAL(length, mass, time, pos, vel)`

**Inputs:**

| Name     | Type and size              | Unit | Meaning     | Limits                                  |
| -------- | -------------------------- | ---- | ----------- | --------------------------------------- |
| `length` | number or one numeric cell | L    | Length unit | Finite positive length unit in L.       |
| `mass`   | number or one numeric cell | M    | Mass unit   | Finite positive mass unit in M.         |
| `time`   | number or one numeric cell | t    | Time unit   | Finite positive time unit in t.         |
| `pos`    | numeric range; 3n values   | L    | Positions   | Finite positions in L.                  |
| `vel`    | numeric range; 3n values   | L/t  | Velocities  | Finite velocities in L/t, matching pos. |

**Result:** One row: pos and vel in system units. Result unit: system units.

**Errors:** `#NUM!` means invalid input or no finite result. A unit size is not above 0, a list has the wrong length, or a value or result is not finite. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.FROM_PHYSICAL(2, 1, 4, {2,0,0}, {0.5,0,0})
```

```text
1 0 0 1 0 0
```

**Method:** Divides positions by the length unit and velocities by the length unit over the time unit.

### NBODY.HYBRID_C99

**Name:** `NBODY.HYBRID_C99`

**In plain words:** Moves the bodies forward in time with a hybrid method that switches to small steps when two bodies come close. Body 0 is the central body.

**Call:** `=NBODY.HYBRID_C99(mu, pos, vel, r_crit, dt, steps, substeps)`

**Inputs:**

| Name       | Type and size              | Unit  | Meaning                        | Limits                                               |
| ---------- | -------------------------- | ----- | ------------------------------ | ---------------------------------------------------- |
| `mu`       | numeric range; n values    | L³/t² | Mass of each body times G      | Nonempty finite G times masses in L^3/t^2.           |
| `pos`      | numeric range; 3n values   | L     | Positions, in body order       | Finite positions in L; three components per body.    |
| `vel`      | numeric range; 3n values   | L/t   | Velocities, in body order      | Finite velocities in L/t; three components per body. |
| `r_crit`   | numeric range; n values    | L     | Changeover radius of each body | Finite positive radius in L.                         |
| `dt`       | number or one numeric cell | t     | Step size                      | Finite step size in t.                               |
| `steps`    | number or one numeric cell | none  | Number of steps                | Whole number in [0, 4294967295].                     |
| `substeps` | number or one numeric cell | none  | Substeps in a close encounter  | Whole number, at least 1.                            |

**Result:** One row: pos (L), then vel (L/t), after the steps. Result unit: L and L/t.

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length, a value is not finite, `r_crit` is not above 0, `substeps` is below 1, or `steps` is not a whole number in range. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.HYBRID_C99({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0.1,0.1}, 0.01, 10, 2)
```

```text
0.00000499584290023 1.66585676064e-7 0 0.9950041571 0.0998334143239 0 0.0000998337473235 0.00000499586785851 0 -0.0998337473235 0.995004132141 0
```

**Method:** Blends a smooth step and a close encounter step with a changeover weight that depends on the pair distance.

### NBODY.HYBRID_DLL98

**Name:** `NBODY.HYBRID_DLL98`

**In plain words:** Moves the bodies forward in time with a hybrid method that uses nested levels of changeover radii. Body 0 is the central body.

**Call:** `=NBODY.HYBRID_DLL98(mu, pos, vel, r_crit, dt, steps, levels, substeps, ratio)`

**Inputs:**

| Name       | Type and size              | Unit  | Meaning                        | Limits                                               |
| ---------- | -------------------------- | ----- | ------------------------------ | ---------------------------------------------------- |
| `mu`       | numeric range; n values    | L³/t² | Mass of each body times G      | Nonempty finite G times masses in L^3/t^2.           |
| `pos`      | numeric range; 3n values   | L     | Positions, in body order       | Finite positions in L; three components per body.    |
| `vel`      | numeric range; 3n values   | L/t   | Velocities, in body order      | Finite velocities in L/t; three components per body. |
| `r_crit`   | numeric range; n values    | L     | Changeover radius of each body | Finite positive radius in L.                         |
| `dt`       | number or one numeric cell | t     | Step size                      | Finite step size in t.                               |
| `steps`    | number or one numeric cell | none  | Number of steps                | Whole number in [0, 4294967295].                     |
| `levels`   | number or one numeric cell | none  | Number of levels               | Whole number in [0, 255].                            |
| `substeps` | number or one numeric cell | none  | Substeps in each level         | Whole number in [0, 255].                            |
| `ratio`    | number or one numeric cell | none  | Radius ratio between levels    | Finite number.                                       |

**Result:** One row: pos (L), then vel (L/t), after the steps. Result unit: L and L/t.

**Errors:** `#NUM!` means invalid input or no finite result. A list has the wrong length, a value is not finite, `r_crit` is not above 0, `levels` or `substeps` is out of range, or `steps` is not a whole number in range. Correct the values or the range size. Office.js gives `#VALUE!` for a vector that is too short. The XLL gives `#NUM!` for malformed vectors. See [Errors](#errors).

**Example:** Use one length unit and one time unit. The shown result uses Office.js.

```excel
=NBODY.HYBRID_DLL98({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0.1,0.1}, 0.01, 10, 2, 2, 0.5)
```

```text
0.00000499584290023 1.66585676064e-7 0 0.9950041571 0.0998334143239 0 0.0000998337473235 0.00000499586785851 0 -0.0998337473235 0.995004132141 0
```

**Method:** Blends steps over nested radius levels, each level with a smaller substep.
