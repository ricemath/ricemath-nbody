# NBODY, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

This page is for the Excel functions of `ricemath-nbody`. Each function is a formula with the name `NBODY.<NAME>`. They are in this repository only: no AppSource listing and no package registry holds them. There are two kinds of add-in. The [XLL page](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel-xll.md) has the install and technical text of the XLL.

## Install

Choose one add-in:

- **Office add-in** (Office.js custom functions). It runs in Excel on the web, on the Mac and on Windows. It calls the WebAssembly module in the browser runtime of Excel. It needs a local web server on `https://localhost:3000`. Choose it when you do not use Windows desktop only.
- **XLL add-in**. It runs in 64-bit Excel for Windows desktop only. It needs no web server and it is native code. Choose it for Windows desktop. Read the install steps in the [XLL page](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel-xll.md).

To install the Office add-in from a checkout (you need Node.js and the built WebAssembly module):

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, choose Insert, then Add-ins, then Upload My Add-in, and select the built manifest.

After the install, type a formula such as `=NBODY.NORM(A1:C1)` in a cell. All calculation uses double precision (`f64`).

## Quick start

One formula that gets a result. Put `3`, `4` and `12` in the cells A1, B1 and C1, then type this in a cell:

<!-- excel-example: quick_result -->
```text
=NBODY.NORM({3,4,12}) -> 13
```

One formula that shows an error. The semi-major axis `a` must be above 0, so the cell shows `#NUM!`:

<!-- excel-example: quick_error -->
```text
=NBODY.HILL_RADIUS(-1, 0.1, 0.001, 1) -> #NUM! (a: must be finite and above 0)
```

## Functions

Every function is `=NBODY.<NAME>(...)`. A vector argument is a range with three components per body (x, y, z), read row by row. Use one set of units for the whole call: `L` is length and `t` is time, and `mu` is the mass times the gravity constant `G`. In the examples below, an array constant such as `{1,2,3}` stands for a range of cells with these values.

| Function | Formula | Core function |
| --- | --- | --- |
| [`NBODY.KICK`](#nbodykick) | `=NBODY.KICK(vel, acc, h)` | `stages::kick` |
| [`NBODY.DRIFT`](#nbodydrift) | `=NBODY.DRIFT(pos, vel, h)` | `stages::drift` |
| [`NBODY.ADD`](#nbodyadd) | `=NBODY.ADD(a, b)` | `vector::add` |
| [`NBODY.SUB`](#nbodysub) | `=NBODY.SUB(a, b)` | `vector::sub` |
| [`NBODY.SCALE`](#nbodyscale) | `=NBODY.SCALE(s, a)` | `vector::scale` |
| [`NBODY.DOT`](#nbodydot) | `=NBODY.DOT(a, b)` | `vector::dot` |
| [`NBODY.CROSS`](#nbodycross) | `=NBODY.CROSS(a, b)` | `vector::cross` |
| [`NBODY.NORM`](#nbodynorm) | `=NBODY.NORM(a)` | `vector::norm` |
| [`NBODY.CLOSEST_PAIR`](#nbodyclosestpair) | `=NBODY.CLOSEST_PAIR(pos)` | `encounter::closest_pair` |
| [`NBODY.LINEAR_CLOSEST_APPROACH`](#nbodylinearclosestapproach) | `=NBODY.LINEAR_CLOSEST_APPROACH(r1, v1, r2, v2, dt)` | `encounter::linear_closest_approach` |
| [`NBODY.LINEAR_COLLISION_TIME`](#nbodylinearcollisiontime) | `=NBODY.LINEAR_COLLISION_TIME(r1, v1, r2, v2, radius_sum, dt)` | `encounter::linear_collision_time` |
| [`NBODY.MERGE_PAIR`](#nbodymergepair) | `=NBODY.MERGE_PAIR(mu1, r1, v1, mu2, r2, v2)` | `encounter::merge_pair` |
| [`NBODY.CHANGEOVER_WEIGHT`](#nbodychangeoverweight) | `=NBODY.CHANGEOVER_WEIGHT(r, r_crit)` | `encounter::changeover_weight` |
| [`NBODY.CHANGEOVER_WEIGHT_DERIVATIVE`](#nbodychangeoverweightderivative) | `=NBODY.CHANGEOVER_WEIGHT_DERIVATIVE(r, r_crit)` | `encounter::changeover_weight_derivative` |
| [`NBODY.MUTUAL_HILL_RADIUS`](#nbodymutualhillradius) | `=NBODY.MUTUAL_HILL_RADIUS(a1, a2, mu1, mu2, mu_central)` | `encounter::mutual_hill_radius` |
| [`NBODY.ACCELERATIONS`](#nbodyaccelerations) | `=NBODY.ACCELERATIONS(mu, pos, softening, acc)` | `gravity::accelerations` |
| [`NBODY.ENERGY`](#nbodyenergy) | `=NBODY.ENERGY(mu, pos, vel, softening)` | `gravity::energy` |
| [`NBODY.YOSHIDA4`](#nbodyyoshida4) | `=NBODY.YOSHIDA4(mu, pos, vel, acc, softening, dt, steps)` | `composition::yoshida4` |
| [`NBODY.TRIPLE_JUMP6`](#nbodytriplejump6) | `=NBODY.TRIPLE_JUMP6(mu, pos, vel, acc, softening, dt, steps)` | `composition::triple_jump6` |
| [`NBODY.TRIPLE_JUMP8`](#nbodytriplejump8) | `=NBODY.TRIPLE_JUMP8(mu, pos, vel, acc, softening, dt, steps)` | `composition::triple_jump8` |
| [`NBODY.SUZUKI4`](#nbodysuzuki4) | `=NBODY.SUZUKI4(mu, pos, vel, acc, softening, dt, steps)` | `composition::suzuki4` |
| [`NBODY.SUZUKI6`](#nbodysuzuki6) | `=NBODY.SUZUKI6(mu, pos, vel, acc, softening, dt, steps)` | `composition::suzuki6` |
| [`NBODY.MOMENTUM`](#nbodymomentum) | `=NBODY.MOMENTUM(mu, vel)` | `invariants::momentum` |
| [`NBODY.ANGULAR_MOMENTUM`](#nbodyangularmomentum) | `=NBODY.ANGULAR_MOMENTUM(mu, pos, vel)` | `invariants::angular_momentum` |
| [`NBODY.CENTER_OF_MASS`](#nbodycenterofmass) | `=NBODY.CENTER_OF_MASS(mu, pos, vel)` | `invariants::center_of_mass` |
| [`NBODY.TO_CENTER_OF_MASS_FRAME`](#nbodytocenterofmassframe) | `=NBODY.TO_CENTER_OF_MASS_FRAME(mu, pos, vel)` | `invariants::to_center_of_mass_frame` |
| [`NBODY.MOMENT_OF_INERTIA`](#nbodymomentofinertia) | `=NBODY.MOMENT_OF_INERTIA(mu, pos)` | `invariants::moment_of_inertia` |
| [`NBODY.MOMENT_OF_INERTIA_RATE`](#nbodymomentofinertiarate) | `=NBODY.MOMENT_OF_INERTIA_RATE(mu, pos, vel)` | `invariants::moment_of_inertia_rate` |
| [`NBODY.INERTIA_TENSOR`](#nbodyinertiatensor) | `=NBODY.INERTIA_TENSOR(mu, pos)` | `invariants::inertia_tensor` |
| [`NBODY.TO_JACOBI`](#nbodytojacobi) | `=NBODY.TO_JACOBI(mu, pos, vel, out_pos, out_vel)` | `jacobi::to_jacobi` |
| [`NBODY.FROM_JACOBI`](#nbodyfromjacobi) | `=NBODY.FROM_JACOBI(mu, pos, vel, out_pos, out_vel)` | `jacobi::from_jacobi` |
| [`NBODY.KEPLER_DRIFT`](#nbodykeplerdrift) | `=NBODY.KEPLER_DRIFT(gm, pos, vel, dt)` | `jacobi::kepler_drift` |
| [`NBODY.LEAPFROG_KDK`](#nbodyleapfrogkdk) | `=NBODY.LEAPFROG_KDK(mu, pos, vel, acc, softening, dt, steps)` | `leapfrog::leapfrog_kdk` |
| [`NBODY.LEAPFROG_DKD`](#nbodyleapfrogdkd) | `=NBODY.LEAPFROG_DKD(mu, pos, vel, acc, softening, dt, steps)` | `leapfrog::leapfrog_dkd` |
| [`NBODY.WISDOM_HOLMAN`](#nbodywisdomholman) | `=NBODY.WISDOM_HOLMAN(mu, pos, vel, acc, jpos, jvel, dt, steps)` | `jacobi::wisdom_holman` |
| [`NBODY.LEAPFROG_KDK_COMPENSATED`](#nbodyleapfrogkdkcompensated) | `=NBODY.LEAPFROG_KDK_COMPENSATED(mu, pos, vel, acc, corr, softening, dt, steps)` | `leapfrog::leapfrog_kdk_compensated` |
| [`NBODY.MIN_FREE_FALL_TIME`](#nbodyminfreefalltime) | `=NBODY.MIN_FREE_FALL_TIME(mu, pos)` | `timescales::min_free_fall_time` |
| [`NBODY.MIN_CROSSING_TIME`](#nbodymincrossingtime) | `=NBODY.MIN_CROSSING_TIME(pos, vel)` | `timescales::min_crossing_time` |
| [`NBODY.HILL_RADIUS`](#nbodyhillradius) | `=NBODY.HILL_RADIUS(a, e, mu_body, mu_central)` | `timescales::hill_radius` |
| [`NBODY.VIRIAL_RATIO`](#nbodyvirialratio) | `=NBODY.VIRIAL_RATIO(mu, pos, vel, softening)` | `timescales::virial_ratio` |
| [`NBODY.PAIR_SEMI_MAJOR_AXIS`](#nbodypairsemimajoraxis) | `=NBODY.PAIR_SEMI_MAJOR_AXIS(mu_pair, dr, dv)` | `timescales::pair_semi_major_axis` |
| [`NBODY.PAIR_ECCENTRICITY`](#nbodypaireccentricity) | `=NBODY.PAIR_ECCENTRICITY(mu_pair, dr, dv)` | `timescales::pair_eccentricity` |
| [`NBODY.MIN_PAIR_PERIOD`](#nbodyminpairperiod) | `=NBODY.MIN_PAIR_PERIOD(mu, pos, vel)` | `timescales::min_pair_period` |

### `NBODY.KICK`

- **In plain words:** Changes the velocity of each body from its acceleration over a time step `h`.

- **Call:** `=NBODY.KICK(vel, acc, h)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `vel` | cell or range of numbers, read row by row | L/t | Velocities in L/t; finite values, matching acc length, three components per body. |
| `acc` | cell or range of numbers, read row by row | L/t^2 | Accelerations in L/t^2; finite values, matching vel length. |
| `h` | one cell (number) | t | Signed finite interval in t. |

- **Result:** The new velocity, 3n values, in length per time. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: KICK -->
```text
=NBODY.KICK({0,-0.5,0,0,0.75,0}, {0,0,0,0,0,0}, 0.01) -> 0 -0.5 0 0 0.75 0
```

- **Method:** Adds `acc * h` to each velocity part.

### `NBODY.DRIFT`

- **In plain words:** Moves each body along its velocity for a time step `h`.

- **Call:** `=NBODY.DRIFT(pos, vel, h)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `pos` | cell or range of numbers, read row by row | L | Positions in L; finite values, matching vel length, three components per body. |
| `vel` | cell or range of numbers, read row by row | L/t | Velocities in L/t; finite values, matching pos length. |
| `h` | one cell (number) | t | Signed finite interval in t. |

- **Result:** The new position, 3n values, in length units. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: DRIFT -->
```text
=NBODY.DRIFT({-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}, 0.01) -> -0.4 -0.005 0 0.6 0.0075 0
```

- **Method:** Adds `vel * h` to each position part.

### `NBODY.ADD`

- **In plain words:** Adds two 3-part vectors.

- **Call:** `=NBODY.ADD(a, b)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a` | cell or range of numbers, read row by row | the same units as b | Three components in the same units as b; no checked range. |
| `b` | cell or range of numbers, read row by row | the same units as a | Three components in the same units as a; no checked range. |

- **Result:** The sum `a + b`, 3 values. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: ADD -->
```text
=NBODY.ADD({1,2,3}, {4,5,6}) -> 5 7 9
```

- **Method:** Adds each part.

### `NBODY.SUB`

- **In plain words:** Subtracts one 3-part vector from another.

- **Call:** `=NBODY.SUB(a, b)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a` | cell or range of numbers, read row by row | the same units as b | Three components in the same units as b; no checked range. |
| `b` | cell or range of numbers, read row by row | the same units as a | Three components in the same units as a; no checked range. |

- **Result:** The difference `a - b`, 3 values. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: SUB -->
```text
=NBODY.SUB({1,2,3}, {4,5,6}) -> -3 -3 -3
```

- **Method:** Subtracts each part.

### `NBODY.SCALE`

- **In plain words:** Multiplies a 3-part vector by a number.

- **Call:** `=NBODY.SCALE(s, a)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `s` | one cell (number) | scalar units | Scalar; no checked range, in scalar units. |
| `a` | cell or range of numbers, read row by row | input units | Three components; no checked range, in input units. |

- **Result:** The vector `s * a`, 3 values. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: SCALE -->
```text
=NBODY.SCALE(2, {1,2,3}) -> 2 4 6
```

- **Method:** Multiplies each part by `s`.

### `NBODY.DOT`

- **In plain words:** Gives the dot product of two 3-part vectors.

- **Call:** `=NBODY.DOT(a, b)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a` | cell or range of numbers, read row by row | input units | Three components; no checked range, in input units. |
| `b` | cell or range of numbers, read row by row | input units | Three components; no checked range, in input units. |

- **Result:** One number. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: DOT -->
```text
=NBODY.DOT({1,2,3}, {4,5,6}) -> 32
```

- **Method:** Adds the products of the matching parts.

### `NBODY.CROSS`

- **In plain words:** Gives the cross product of two 3-part vectors.

- **Call:** `=NBODY.CROSS(a, b)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a` | cell or range of numbers, read row by row | input units | Three components; no checked range, in input units. |
| `b` | cell or range of numbers, read row by row | input units | Three components; no checked range, in input units. |

- **Result:** The vector `a x b`, 3 values. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: CROSS -->
```text
=NBODY.CROSS({1,2,3}, {4,5,6}) -> -3 6 -3
```

- **Method:** Uses the cross product formula.

### `NBODY.NORM`

- **In plain words:** Gives the length of a 3-part vector.

- **Call:** `=NBODY.NORM(a)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a` | cell or range of numbers, read row by row | input units | Three components; no checked range, in input units. |

- **Result:** One number: the length. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: NORM -->
```text
=NBODY.NORM({3,4,12}) -> 13
```

- **Method:** Takes the square root of the dot product of the vector with itself.

### `NBODY.CLOSEST_PAIR`

- **In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

- **Call:** `=NBODY.CLOSEST_PAIR(pos)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; at least two bodies, three components each. |

- **Result:** The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite, or there are fewer than two bodies, or the distance is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: CLOSEST_PAIR -->
```text
=NBODY.CLOSEST_PAIR({-0.4,0,0,0.6,0,0}) -> 0 1 1
```

- **Method:** Compares the squared distance of every pair.

### `NBODY.LINEAR_CLOSEST_APPROACH`

- **In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

- **Call:** `=NBODY.LINEAR_CLOSEST_APPROACH(r1, v1, r2, v2, dt)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `r1` | cell or range of numbers, read row by row | L | Finite position in L; three components. |
| `v1` | cell or range of numbers, read row by row | L/t | Finite velocity in L/t; three components. |
| `r2` | cell or range of numbers, read row by row | L | Finite position in L; three components. |
| `v2` | cell or range of numbers, read row by row | L/t | Finite velocity in L/t; three components. |
| `dt` | one cell (number) | t | Finite search duration in t, at least zero. |

- **Result:** Two numbers: the time of the closest pass, and the distance then. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite, `dt` is below 0, or the result is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: LINEAR_CLOSEST_APPROACH -->
```text
=NBODY.LINEAR_CLOSEST_APPROACH({0,0,0}, {1,0,0}, {5,0,0}, {-1,0,0}, 10) -> 2.5 0
```

- **Method:** Finds the minimum of the distance on a straight path, within the time window.

### `NBODY.LINEAR_COLLISION_TIME`

- **In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

- **Call:** `=NBODY.LINEAR_COLLISION_TIME(r1, v1, r2, v2, radius_sum, dt)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `r1` | cell or range of numbers, read row by row | L | Finite position in L; three components. |
| `v1` | cell or range of numbers, read row by row | L/t | Finite velocity in L/t; three components. |
| `r2` | cell or range of numbers, read row by row | L | Finite position in L; three components. |
| `v2` | cell or range of numbers, read row by row | L/t | Finite velocity in L/t; three components. |
| `radius_sum` | one cell (number) | L | Finite sum of radii in L, at least zero. |
| `dt` | one cell (number) | t | Finite search duration in t, at least zero. |

- **Result:** The time of the first touch, or no value (`None`) when they do not touch within `dt`. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite, `radius_sum` or `dt` is below 0, or the time is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: LINEAR_COLLISION_TIME -->
```text
=NBODY.LINEAR_COLLISION_TIME({0,0,0}, {1,0,0}, {5,0,0}, {-1,0,0}, 1, 10) -> 1 2
```

- **Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### `NBODY.MERGE_PAIR`

- **In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

- **Call:** `=NBODY.MERGE_PAIR(mu1, r1, v1, mu2, r2, v2)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu1` | one cell (number) | L^3/t^2 | Finite nonnegative G times mass in L^3/t^2; total must be positive. |
| `r1` | cell or range of numbers, read row by row | L | Finite position in L; three components. |
| `v1` | cell or range of numbers, read row by row | L/t | Finite velocity in L/t; three components. |
| `mu2` | one cell (number) | L^3/t^2 | Finite nonnegative G times mass in L^3/t^2; total must be positive. |
| `r2` | cell or range of numbers, read row by row | L | Finite position in L; three components. |
| `v2` | cell or range of numbers, read row by row | L/t | Finite velocity in L/t; three components. |

- **Result:** Three values: the joined mass times `G`, the new position and the new velocity. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite, a mass is below 0, or both masses are 0. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: MERGE_PAIR -->
```text
=NBODY.MERGE_PAIR(0.6, {-0.4,0,0}, {0,-0.5,0}, 0.4, {0.6,0,0}, {0,0.75,0}) -> 1 0 0 0 0 0 0
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `NBODY.CHANGEOVER_WEIGHT`

- **In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

- **Call:** `=NBODY.CHANGEOVER_WEIGHT(r, r_crit)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `r` | one cell (number) | L | Finite separation in L, at least zero. |
| `r_crit` | one cell (number) | L | Finite critical radius in L, greater than zero. |

- **Result:** One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite, `r` is below 0, or `r_crit` is not above 0. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: CHANGEOVER_WEIGHT -->
```text
=NBODY.CHANGEOVER_WEIGHT(0.5, 1) -> 0.396687496825
```

- **Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### `NBODY.CHANGEOVER_WEIGHT_DERIVATIVE`

- **In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

- **Call:** `=NBODY.CHANGEOVER_WEIGHT_DERIVATIVE(r, r_crit)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `r` | one cell (number) | L | Finite separation in L, at least zero. |
| `r_crit` | one cell (number) | L | Finite critical radius in L, greater than zero. |

- **Result:** One number: the slope, per length unit. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite, `r` is below 0, `r_crit` is not above 0, or the result is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: CHANGEOVER_WEIGHT_DERIVATIVE -->
```text
=NBODY.CHANGEOVER_WEIGHT_DERIVATIVE(0.5, 1) -> 2.03221053701
```

- **Method:** Takes the exact slope of the same polynomial.

### `NBODY.MUTUAL_HILL_RADIUS`

- **In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

- **Call:** `=NBODY.MUTUAL_HILL_RADIUS(a1, a2, mu1, mu2, mu_central)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a1` | one cell (number) | L | Finite positive semimajor axis in L. |
| `a2` | one cell (number) | L | Finite positive semimajor axis in L. |
| `mu1` | one cell (number) | L^3/t^2 | Finite nonnegative G times mass in L^3/t^2. |
| `mu2` | one cell (number) | L^3/t^2 | Finite nonnegative G times mass in L^3/t^2. |
| `mu_central` | one cell (number) | L^3/t^2 | Finite positive G times mass in L^3/t^2. |

- **Result:** One length. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite, an orbit size is not above 0, a mass is below 0, `mu_central` is not above 0, or the result is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: MUTUAL_HILL_RADIUS -->
```text
=NBODY.MUTUAL_HILL_RADIUS(1, 2, 0.001, 0.001, 1) -> 0.13103706971
```

- **Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### `NBODY.ACCELERATIONS`

- **In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

- **Call:** `=NBODY.ACCELERATIONS(mu, pos, softening, acc)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `softening` | one cell (number) | L | Finite Plummer length in L, at least zero. |
| `acc` | cell or range of numbers, read row by row | L/t^2 | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |

- **Result:** The pull on each body, written into `acc`, in length per time². A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: ACCELERATIONS -->
```text
=NBODY.ACCELERATIONS({0.6,0.4}, {-0.4,0,0,0.6,0,0}, 0, {0,0,0,0,0,0}) -> 0.4 0 0 -0.6 0 0
```

- **Method:** Adds up the pull of every other body on each body, pair by pair.

### `NBODY.ENERGY`

- **In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

- **Call:** `=NBODY.ENERGY(mu, pos, vel, softening)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |
| `softening` | one cell (number) | L | Finite Plummer length in L, at least zero. |

- **Result:** One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: ENERGY -->
```text
=NBODY.ENERGY({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}, 0) -> -0.0525
```

- **Method:** Adds the motion energy of each body to the pull energy of each pair.

### `NBODY.YOSHIDA4`

- **In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

- **Call:** `=NBODY.YOSHIDA4(mu, pos, vel, acc, softening, dt, steps)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |
| `acc` | cell or range of numbers, read row by row | L/t^2 | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | one cell (number) | L | Finite Plummer length in L, at least zero. |
| `dt` | one cell (number) | t | Signed finite step size in t; zero allowed. |
| `steps` | one cell (number) | none | Dimensionless whole count in [0, 4294967295], checked before integration. |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: YOSHIDA4 -->
```text
=NBODY.YOSHIDA4({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}, {0,0,0,0,0,0}, 0, 0.01, 10) -> -0.398004463278 -0.0499169182202 0 0.597006694916 0.0748753773302 0 0.0398217856531 -0.497512559411 0 -0.0597326784796 0.746268839116 0 0.395344783493 0.046213356577 0 -0.59301717524 -0.0693200348654 0
```

- **Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### `NBODY.TRIPLE_JUMP6`

- **In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

- **Call:** `=NBODY.TRIPLE_JUMP6(mu, pos, vel, acc, softening, dt, steps)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |
| `acc` | cell or range of numbers, read row by row | L/t^2 | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | one cell (number) | L | Finite Plummer length in L, at least zero. |
| `dt` | one cell (number) | t | Signed finite step size in t; zero allowed. |
| `steps` | one cell (number) | none | Dimensionless whole count in [0, 4294967295], checked before integration. |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: TRIPLE_JUMP6 -->
```text
=NBODY.TRIPLE_JUMP6({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}, {0,0,0,0,0,0}, 0, 0.01, 10) -> -0.39800446327 -0.049916918258 0 0.597006694905 0.074875377387 0 0.0398217857742 -0.497512559402 0 -0.0597326786613 0.746268839102 0 0.395453729893 0.0456377546516 0 -0.59318059484 -0.0684566319774 0
```

- **Method:** Sixth-order triple-jump composition built on `yoshida4`.

### `NBODY.TRIPLE_JUMP8`

- **In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

- **Call:** `=NBODY.TRIPLE_JUMP8(mu, pos, vel, acc, softening, dt, steps)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |
| `acc` | cell or range of numbers, read row by row | L/t^2 | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | one cell (number) | L | Finite Plummer length in L, at least zero. |
| `dt` | one cell (number) | t | Signed finite step size in t; zero allowed. |
| `steps` | one cell (number) | none | Dimensionless whole count in [0, 4294967295], checked before integration. |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: TRIPLE_JUMP8 -->
```text
=NBODY.TRIPLE_JUMP8({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}, {0,0,0,0,0,0}, 0, 0.01, 10) -> -0.39800446327 -0.049916918258 0 0.597006694905 0.074875377387 0 0.0398217857743 -0.497512559402 0 -0.0597326786614 0.746268839102 0 0.395537092983 0.0451876877327 0 -0.593305639475 -0.0677815315991 0
```

- **Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### `NBODY.SUZUKI4`

- **In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

- **Call:** `=NBODY.SUZUKI4(mu, pos, vel, acc, softening, dt, steps)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |
| `acc` | cell or range of numbers, read row by row | L/t^2 | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | one cell (number) | L | Finite Plummer length in L, at least zero. |
| `dt` | one cell (number) | t | Signed finite step size in t; zero allowed. |
| `steps` | one cell (number) | none | Dimensionless whole count in [0, 4294967295], checked before integration. |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: SUZUKI4 -->
```text
=NBODY.SUZUKI4({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}, {0,0,0,0,0,0}, 0, 0.01, 10) -> -0.39800446327 -0.0499169182592 0 0.597006694904 0.0748753773888 0 0.0398217857729 -0.497512559402 0 -0.0597326786593 0.746268839103 0 0.394887506937 0.0484929435208 0 -0.592331260406 -0.0727394152812 0
```

- **Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `NBODY.SUZUKI6`

- **In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

- **Call:** `=NBODY.SUZUKI6(mu, pos, vel, acc, softening, dt, steps)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |
| `acc` | cell or range of numbers, read row by row | L/t^2 | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | one cell (number) | L | Finite Plummer length in L, at least zero. |
| `dt` | one cell (number) | t | Signed finite step size in t; zero allowed. |
| `steps` | one cell (number) | none | Dimensionless whole count in [0, 4294967295], checked before integration. |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: SUZUKI6 -->
```text
=NBODY.SUZUKI6({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}, {0,0,0,0,0,0}, 0, 0.01, 10) -> -0.39800446327 -0.049916918258 0 0.597006694905 0.074875377387 0 0.0398217857743 -0.497512559402 0 -0.0597326786614 0.746268839102 0 0.394753625473 0.0491238887807 0 -0.592130438209 -0.0736858331711 0
```

- **Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `NBODY.MOMENTUM`

- **In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

- **Call:** `=NBODY.MOMENTUM(mu, vel)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |

- **Result:** Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: MOMENTUM -->
```text
=NBODY.MOMENTUM({0.6,0.4}, {0,-0.5,0,0,0.75,0}) -> 0 5.55111512313e-17 0
```

- **Method:** Adds the mass times the velocity of every body.

### `NBODY.ANGULAR_MOMENTUM`

- **In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

- **Call:** `=NBODY.ANGULAR_MOMENTUM(mu, pos, vel)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |

- **Result:** Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: ANGULAR_MOMENTUM -->
```text
=NBODY.ANGULAR_MOMENTUM({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}) -> 0 0 0.3
```

- **Method:** Adds the mass times the cross product of position and velocity of every body.

### `NBODY.CENTER_OF_MASS`

- **In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

- **Call:** `=NBODY.CENTER_OF_MASS(mu, pos, vel)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |

- **Result:** Two triples: the balance point, then its velocity. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: CENTER_OF_MASS -->
```text
=NBODY.CENTER_OF_MASS({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}) -> 0 0 0 0 5.55111512313e-17 0
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `NBODY.TO_CENTER_OF_MASS_FRAME`

- **In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

- **Call:** `=NBODY.TO_CENTER_OF_MASS_FRAME(mu, pos, vel)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |

- **Result:** Nothing is returned. `pos` and `vel` hold the shifted values. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: TO_CENTER_OF_MASS_FRAME -->
```text
=NBODY.TO_CENTER_OF_MASS_FRAME({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}) -> -0.4 0 0 0.6 0 0 0 -0.5 0 0 0.75 0
```

- **Method:** Subtracts the balance point from each position and its velocity from each velocity.

### `NBODY.MOMENT_OF_INERTIA`

- **In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

- **Call:** `=NBODY.MOMENT_OF_INERTIA(mu, pos)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |

- **Result:** One number, in length⁵ per time². A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: MOMENT_OF_INERTIA -->
```text
=NBODY.MOMENT_OF_INERTIA({0.6,0.4}, {-0.4,0,0,0.6,0,0}) -> 0.24
```

- **Method:** Adds the mass times the squared distance from the balance point.

### `NBODY.MOMENT_OF_INERTIA_RATE`

- **In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

- **Call:** `=NBODY.MOMENT_OF_INERTIA_RATE(mu, pos, vel)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |

- **Result:** One number, in length⁵ per time³. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: MOMENT_OF_INERTIA_RATE -->
```text
=NBODY.MOMENT_OF_INERTIA_RATE({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}) -> 0
```

- **Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### `NBODY.INERTIA_TENSOR`

- **In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

- **Call:** `=NBODY.INERTIA_TENSOR(mu, pos)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |

- **Result:** A 3 by 3 table, in length⁵ per time². A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: INERTIA_TENSOR -->
```text
=NBODY.INERTIA_TENSOR({0.6,0.4}, {-0.4,0,0,0.6,0,0}) -> 0 0 0 0 0.24 0 0 0 0.24
```

- **Method:** Builds the table from the offsets of the bodies from the balance point.

### `NBODY.TO_JACOBI`

- **In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

- **Call:** `=NBODY.TO_JACOBI(mu, pos, vel, out_pos, out_vel)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |
| `out_pos` | cell or range of numbers, read row by row | L | Output positions in L; three components per body; contents ignored. |
| `out_vel` | cell or range of numbers, read row by row | L/t | Output velocities in L/t; three components per body; contents ignored. |

- **Result:** Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: TO_JACOBI -->
```text
=NBODY.TO_JACOBI({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0,0,0,0,0,0}, {0,0,0,0,0,0}) -> 0.000999000999001 0 0 1 0 0 0 0.000999000999001 0 0 1 0
```

- **Method:** Builds each coordinate from the balance point of the earlier bodies.

### `NBODY.FROM_JACOBI`

- **In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

- **Call:** `=NBODY.FROM_JACOBI(mu, pos, vel, out_pos, out_vel)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |
| `out_pos` | cell or range of numbers, read row by row | L | Output positions in L; three components per body; contents ignored. |
| `out_vel` | cell or range of numbers, read row by row | L/t | Output velocities in L/t; three components per body; contents ignored. |

- **Result:** Nothing is returned. `out_pos` and `out_vel` hold the body coordinates. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: FROM_JACOBI -->
```text
=NBODY.FROM_JACOBI({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0,0,0,0,0,0}, {0,0,0,0,0,0}) -> -0.000999000999001 0 0 0.999000999001 0 0 0 -0.000999000999001 0 0 0.999000999001 0
```

- **Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### `NBODY.KEPLER_DRIFT`

- **In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

- **Call:** `=NBODY.KEPLER_DRIFT(gm, pos, vel, dt)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `gm` | one cell (number) | L^3/t^2 | Finite positive gravitational parameter in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Three finite components in L; nonzero position. |
| `vel` | cell or range of numbers, read row by row | L/t | Three finite components in L/t. |
| `dt` | one cell (number) | t | Signed finite interval in t; zero allowed. |

- **Result:** Two triples: the new relative position and the new relative velocity. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** `gm` is not above 0, or a value is not finite, or `pos` is zero. The solver does not converge in 50 steps, or the result is too big for the type. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: KEPLER_DRIFT -->
```text
=NBODY.KEPLER_DRIFT(1, {1,0,0}, {0,1,0}, 0.5) -> 0.87758256189 0.479425538604 0 -0.479425538604 0.87758256189 0
```

- **Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### `NBODY.LEAPFROG_KDK`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

- **Call:** `=NBODY.LEAPFROG_KDK(mu, pos, vel, acc, softening, dt, steps)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |
| `acc` | cell or range of numbers, read row by row | L/t^2 | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | one cell (number) | L | Finite nonnegative Plummer length in L. |
| `dt` | one cell (number) | t | Signed finite step size in t; zero allowed. |
| `steps` | one cell (number) | none | Dimensionless whole count in [0, 4294967295], checked before integration. |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: LEAPFROG_KDK -->
```text
=NBODY.LEAPFROG_KDK({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}, {0,0,0,0,0,0}, 0, 0.01, 10) -> -0.398004419054 -0.0499177460751 0 0.597006628581 0.0748766191126 0 0.0398208983234 -0.49751264315 0 -0.0597313474851 0.746268964725 0 0.394672294241 0.0494998307144 0 -0.592008441361 -0.0742497460717 0
```

- **Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### `NBODY.LEAPFROG_DKD`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

- **Call:** `=NBODY.LEAPFROG_DKD(mu, pos, vel, acc, softening, dt, steps)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |
| `acc` | cell or range of numbers, read row by row | L/t^2 | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | one cell (number) | L | Finite nonnegative Plummer length in L. |
| `dt` | one cell (number) | t | Signed finite step size in t; zero allowed. |
| `steps` | one cell (number) | none | Dimensionless whole count in [0, 4294967295], checked before integration. |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: LEAPFROG_DKD -->
```text
=NBODY.LEAPFROG_DKD({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}, {0,0,0,0,0,0}, 0, 0.01, 10) -> -0.398004535276 -0.0499165064438 0 0.597006802915 0.0748747596657 0 0.039821233446 -0.497512579867 0 -0.059731850169 0.7462688698 0 0.39517799806 0.0470685674597 0 -0.59276699709 -0.0706028511896 0
```

- **Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### `NBODY.WISDOM_HOLMAN`

- **In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

- **Call:** `=NBODY.WISDOM_HOLMAN(mu, pos, vel, acc, jpos, jvel, dt, steps)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |
| `acc` | cell or range of numbers, read row by row | L/t^2 | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `jpos` | cell or range of numbers, read row by row | L | Jacobi workspace in L; three components per body, contents unspecified. |
| `jvel` | cell or range of numbers, read row by row | L/t | Jacobi workspace in L/t; three components per body, contents unspecified. |
| `dt` | one cell (number) | t | Signed finite step size in t; zero allowed. |
| `steps` | one cell (number) | none | Dimensionless whole count in [0, 4294967295], checked before integration. |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: WISDOM_HOLMAN -->
```text
=NBODY.WISDOM_HOLMAN({1,0.001}, {0,0,0,1,0,0}, {0,0,0,0,1,0}, {0,0,0,0,0,0}, {0,0,0,0,0,0}, {0,0,0,0,0,0}, 0.01, 10) -> 4.99584302481e-06 1.66584018811e-07 0 0.995004156975 0.0998334159812 0 9.98337481509e-05 4.99586798338e-06 0 -0.0998337481509 0.995004132017 0 0.00099501407386 9.98347456658e-05 0 -0.99501407386 -0.0998347456658 0 0.000999000999001 9.99000999001e-05 0 0.994999161132 0.0998332493972 0 0 0.000999000999001 0 -0.0999335818991 0.994999136149 0
```

- **Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### `NBODY.LEAPFROG_KDK_COMPENSATED`

- **In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

- **Call:** `=NBODY.LEAPFROG_KDK_COMPENSATED(mu, pos, vel, acc, corr, softening, dt, steps)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |
| `acc` | cell or range of numbers, read row by row | L/t^2 | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `corr` | cell or range of numbers, read row by row | none | Finite corrections: 3n position values (L), then 3n velocity values (L/t); initialize to zero, retain across calls. |
| `softening` | one cell (number) | L | Finite nonnegative Plummer length in L. |
| `dt` | one cell (number) | t | Signed finite step size in t; zero allowed. |
| `steps` | one cell (number) | none | Dimensionless whole count in [0, 4294967295], checked before integration. |

- **Result:** Nothing is returned. `pos`, `vel` and `corr` hold the new state. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. A `corr` list has the wrong length or a value that is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: LEAPFROG_KDK_COMPENSATED -->
```text
=NBODY.LEAPFROG_KDK_COMPENSATED({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}, {0,0,0,0,0,0}, {0,0,0,0,0,0,0,0,0,0,0,0}, 0, 0.01, 10) -> -0.398004419054 -0.0499177460751 0 0.597006628581 0.0748766191126 0 0.0398208983234 -0.49751264315 0 -0.0597313474851 0.746268964725 0 0.394672294241 0.0494998307144 0 -0.592008441361 -0.0742497460717 0 1.42030484596e-17 -1.73472347598e-18 0 -2.16840434497e-17 -2.60208521397e-18 0 3.03576608296e-18 1.31188462871e-17 0 3.46944695195e-18 7.8062556419e-18 0
```

- **Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### `NBODY.MIN_FREE_FALL_TIME`

- **In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

- **Call:** `=NBODY.MIN_FREE_FALL_TIME(mu, pos)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |

- **Result:** One time. It is 0 when two bodies sit at the same place. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: MIN_FREE_FALL_TIME -->
```text
=NBODY.MIN_FREE_FALL_TIME({0.6,0.4}, {-0.4,0,0,0.6,0,0}) -> 1
```

- **Method:** Takes the smallest pair time over all pairs with mass.

### `NBODY.MIN_CROSSING_TIME`

- **In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

- **Call:** `=NBODY.MIN_CROSSING_TIME(pos, vel)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `pos` | cell or range of numbers, read row by row | L | Nonempty finite positions in L; three components per body. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching pos. |

- **Result:** One time. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: MIN_CROSSING_TIME -->
```text
=NBODY.MIN_CROSSING_TIME({-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}) -> 0.8
```

- **Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### `NBODY.HILL_RADIUS`

- **In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

- **Call:** `=NBODY.HILL_RADIUS(a, e, mu_body, mu_central)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a` | one cell (number) | L | Finite positive semimajor axis in L. |
| `e` | one cell (number) | none | Finite dimensionless eccentricity in [0, 1). |
| `mu_body` | one cell (number) | L^3/t^2 | Finite nonnegative G times mass in L^3/t^2. |
| `mu_central` | one cell (number) | L^3/t^2 | Finite positive G times mass in L^3/t^2. |

- **Result:** One length. It is 0 for a body with no mass. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite, or one is outside its range. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: HILL_RADIUS -->
```text
=NBODY.HILL_RADIUS(1, 0.1, 0.001, 1) -> 0.0624025146916
```

- **Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### `NBODY.VIRIAL_RATIO`

- **In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

- **Call:** `=NBODY.VIRIAL_RATIO(mu, pos, vel, softening)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching mu. |
| `softening` | one cell (number) | L | Finite nonnegative Plummer length in L. |

- **Result:** One number without unit. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and `softening` is 0, or the pull energy is not above 0. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: VIRIAL_RATIO -->
```text
=NBODY.VIRIAL_RATIO({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}, 0) -> 1.5625
```

- **Method:** Divides twice the motion energy by the size of the pull energy.

### `NBODY.PAIR_SEMI_MAJOR_AXIS`

- **In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

- **Call:** `=NBODY.PAIR_SEMI_MAJOR_AXIS(mu_pair, dr, dv)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu_pair` | one cell (number) | L^3/t^2 | Finite positive total G times mass in L^3/t^2. |
| `dr` | cell or range of numbers, read row by row | L | Three finite relative position components in L; nonzero. |
| `dv` | cell or range of numbers, read row by row | L/t | Three finite relative velocity components in L/t. |

- **Result:** One length. It is positive for a bound pair and negative for a free pair. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite, `mu_pair` is not above 0, or `dr` is zero. The result is not finite. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: PAIR_SEMI_MAJOR_AXIS -->
```text
=NBODY.PAIR_SEMI_MAJOR_AXIS(1, {1,0,0}, {0,1,0}) -> 1
```

- **Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### `NBODY.PAIR_ECCENTRICITY`

- **In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

- **Call:** `=NBODY.PAIR_ECCENTRICITY(mu_pair, dr, dv)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu_pair` | one cell (number) | L^3/t^2 | Finite positive total G times mass in L^3/t^2. |
| `dr` | cell or range of numbers, read row by row | L | Three finite relative position components in L; nonzero. |
| `dv` | cell or range of numbers, read row by row | L/t | Three finite relative velocity components in L/t. |

- **Result:** One number without unit. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** A value is not finite, `mu_pair` is not above 0, or `dr` is zero. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: PAIR_ECCENTRICITY -->
```text
=NBODY.PAIR_ECCENTRICITY(1, {1,0,0}, {0,1,0}) -> 0
```

- **Method:** Takes the length of the eccentricity vector of the pair.

### `NBODY.MIN_PAIR_PERIOD`

- **In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

- **Call:** `=NBODY.MIN_PAIR_PERIOD(mu, pos, vel)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | cell or range of numbers, read row by row | L^3/t^2 | Nonempty finite nonnegative G times masses in L^3/t^2. |
| `pos` | cell or range of numbers, read row by row | L | Finite positions in L; three components per body, matching mu. |
| `vel` | cell or range of numbers, read row by row | L/t | Finite velocities in L/t; three components per body, matching pos. |

- **Result:** One time. A scalar fills one cell. A longer result fills a column or one row of cells: leave enough free cells.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass. The cell shows `#NUM!` when an input is invalid (the cause is in the hover message: the input name, a colon and the reason). The cell shows `#VALUE!` for any other fault, for example too few values in a range. Correct the input that the message names.

- **Example:**

<!-- excel-example: MIN_PAIR_PERIOD -->
```text
=NBODY.MIN_PAIR_PERIOD({0.6,0.4}, {-0.4,0,0,0.6,0,0}, {0,-0.5,0,0,0.75,0}) -> 21.7126475287
```

- **Method:** Computes the Kepler period of each bound pair and keeps the smallest.

## Errors

A failed call shows an Excel error in the cell:

| Cause | Cell error |
| --- | --- |
| an input is not valid (invalid input, no value) | `#NUM!` |
| any other fault | `#VALUE!` |

The hover message of the cell gives the name of the input, a colon and the reason, for example `a must be finite and above 0`.

## Number types

All calculation uses double precision (`f64`). There is no single precision variant. Each argument is a number in one cell or a range of cells. Step counts are whole numbers from 0 to 4294967295.

## Accuracy

The validation report checks each function at `f64`. It compares the results with mpmath at 60 digits, and with numpy or SciPy for trajectories. The report gives the error in units of `eps * scale`, not the relative error. The largest error at `f64` is 4.607e6 (`triple_jump8`). These checks measure agreement with the specified operations, not long-run energy conservation or speed. Read the [validation report](https://github.com/ricemath/ricemath-nbody/blob/main/docs/validation-report.json) for all numbers.

## Release notes

Newest first. Only changes that an Excel user can see:

- Unreleased: the Office add-in and the XLL add-in are in this repository. A new plain-language page explains every function.
- 0.1.1 (2026-12-08): fixes to the package files and the documentation.
- 0.1.0 (2026-12-08): first release of the Rust core.

Read the full [CHANGELOG.md](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-nbody/issues).

## Technical notes

These notes are for maintainers. The Office add-in is the main page. The XLL has its own page: [docs/excel-xll.md](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel-xll.md).

### How it works

- One shared runtime page (`excel/src/functions.html`) loads the WebAssembly module once and
  associates every function name with its handler.
- `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts`
  (`@customfunction`, `@param`, `@returns`). The gate checks that the file is current.
- The handlers flatten the ranges and call the wrapper `wasm/js/nbody.js`. The wasm module wraps the
  Rust functions named in the table above.

### Build and sideload

These are owner steps. The gate does not run them. The URLs in the manifest are placeholders.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel: Insert > Add-ins > Upload My Add-in, and select the built manifest.

The online `office-addin-manifest validate` is an owner check; the gate does not run it.

### Lint and tests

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

## Example

Source: [excel/examples/example.ts](../excel/examples/example.ts). It prints the cells that an Excel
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
