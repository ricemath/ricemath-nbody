# pyrmathnbody

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nbody/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nbody/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nbody/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nbody/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

`pyrmathnbody` is the Python package of this library. It needs no knowledge of Rust. All calculations run in compiled code that the package brings with it.

## Install

```sh
pip install pyrmathnbody
```

- Python 3.11 or later is required.
- The wheel is one file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).
- The package needs no other package.
- Import it with this line:

```python
import pyrmathnbody as nb
```

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS, Windows (abi3, Python 3.11 or later) | wheel | on PyPI |
| Any platform with Rust (for example FreeBSD, riscv64, ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | version-specific wheel | built by the release workflow, not on PyPI yet |

Read the [install guide](https://github.com/ricemath/ricemath-nbody/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-nbody/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-nbody/blob/main/docs/python-notes.md).
The [Python guide](https://github.com/ricemath/ricemath-nbody/blob/main/docs/python.md) describes the package in full, for example how it finds its library.

## Quick start

Each body has a `mu` value (the mass times the gravity constant `G`), a position and a velocity. This program finds the total energy and the closest pair of two bodies.

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(f"energy {nb.energy(mu, pos, vel, 0.0):.15g}")
i, j, distance = nb.closest_pair(pos)
print(f"closest_pair {i} {j} {distance:.15g}")
```

The program prints this:

```text
energy -0.0525
closest_pair 0 1 1
```

A bad call raises an error. This program asks for the closest pair of one body:

```python
import pyrmathnbody as nb

try:
    nb.closest_pair([[0.0, 0.0, 0.0]])
except nb.InvalidInputError as error:
    print("name:", error.name)
    print("position:", error.position)
    print("reason:", error.reason)
    print("status:", error.status)
    print("is a ValueError:", isinstance(error, ValueError))
```

The program prints this:

```text
name: pos
position: 0
reason: must hold at least two bodies
status: 257
is a ValueError: True
```

## Functions

Each function also has an `_f32` form that works at f32. A function that updates a list writes into it and returns `None`.

- Forces and energy: [`accelerations`](#accelerations), [`energy`](#energy).
- Conserved quantities and the centre-of-mass frame: [`momentum`](#momentum), [`angular_momentum`](#angular_momentum), [`center_of_mass`](#center_of_mass), [`to_center_of_mass_frame`](#to_center_of_mass_frame), [`moment_of_inertia`](#moment_of_inertia), [`moment_of_inertia_rate`](#moment_of_inertia_rate), [`inertia_tensor`](#inertia_tensor).
- Moving bodies forward in time: [`leapfrog_kdk`](#leapfrog_kdk), [`leapfrog_dkd`](#leapfrog_dkd), [`leapfrog_kdk_compensated`](#leapfrog_kdk_compensated), [`yoshida4`](#yoshida4), [`yoshida6`](#yoshida6), [`triple_jump6`](#triple_jump6), [`triple_jump8`](#triple_jump8), [`suzuki4`](#suzuki4), [`suzuki6`](#suzuki6), [`kick`](#kick), [`drift`](#drift).
- Jacobi coordinates and orbit steps: [`to_jacobi`](#to_jacobi), [`from_jacobi`](#from_jacobi), [`kepler_drift`](#kepler_drift), [`wisdom_holman`](#wisdom_holman).
- Close encounters: [`closest_pair`](#closest_pair), [`linear_closest_approach`](#linear_closest_approach), [`linear_collision_time`](#linear_collision_time), [`merge_pair`](#merge_pair), [`changeover_weight`](#changeover_weight), [`changeover_weight_derivative`](#changeover_weight_derivative), [`mutual_hill_radius`](#mutual_hill_radius).
- Time scales and orbit measures: [`min_free_fall_time`](#min_free_fall_time), [`min_crossing_time`](#min_crossing_time), [`hill_radius`](#hill_radius), [`virial_ratio`](#virial_ratio), [`pair_semi_major_axis`](#pair_semi_major_axis), [`pair_eccentricity`](#pair_eccentricity), [`min_pair_period`](#min_pair_period).
- Vector helpers: [`add`](#add), [`sub`](#sub), [`scale`](#scale), [`dot`](#dot), [`cross`](#cross), [`norm`](#norm).

### `accelerations`

- **In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.
- **Call:** `accelerations(mu: Masses, pos: Vectors, softening: float, acc: Work) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Vectors` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. |
| `softening` | `float` | - | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `acc` | `Work` | - | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |

- **Result:** `None`. The pull on each body, written into `acc`, in length per time².
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: Two bodies sit at the same place and `softening` is 0. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
- **Float32 form:** `accelerations_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.accelerations(mu, pos, 0.0, acc)
print([[round(x, 6) for x in p] for p in acc])
```

The program prints this:

```text
[[0.4, 0.0, 0.0], [-0.6, 0.0, 0.0]]
```

- **Method:** Adds up the pull of every other body on each body, pair by pair.

### `energy`

- **In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.
- **Call:** `energy(mu: Masses, pos: Vectors, vel: Vectors, softening: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Vectors` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. |
| `vel` | `Vectors` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. |
| `softening` | `float` | - | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |

- **Result:** `float`. One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: Two bodies sit at the same place and `softening` is 0. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
- **Float32 form:** `energy_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(round(nb.energy(mu, pos, vel, 0.0), 6))
```

The program prints this:

```text
-0.0525
```

- **Method:** Adds the motion energy of each body to the pull energy of each pair.

### `momentum`

- **In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.
- **Call:** `momentum(mu: Masses, vel: Vectors) -> list[float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `vel` | `Vectors` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. |

- **Result:** `list[float]`. Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: Wrong list length; a value that is not finite or is below its limit. Correct the argument that the `name` attribute of the error gives, then call again.
- **Float32 form:** `momentum_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print([round(x, 6) for x in nb.momentum(mu, vel)])
```

The program prints this:

```text
[0.0, 0.0, 0.0]
```

- **Method:** Adds the mass times the velocity of every body.

### `angular_momentum`

- **In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.
- **Call:** `angular_momentum(mu: Masses, pos: Vectors, vel: Vectors) -> list[float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Vectors` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. |
| `vel` | `Vectors` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. |

- **Result:** `list[float]`. Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: Wrong list length; a value that is not finite or is below its limit. Correct the argument that the `name` attribute of the error gives, then call again.
- **Float32 form:** `angular_momentum_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print([round(x, 6) for x in nb.angular_momentum(mu, pos, vel)])
```

The program prints this:

```text
[0.0, 0.0, 0.3]
```

- **Method:** Adds the mass times the cross product of position and velocity of every body.

### `center_of_mass`

- **In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.
- **Call:** `center_of_mass(mu: Masses, pos: Vectors, vel: Vectors) -> list[list[float]]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Vectors` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. |
| `vel` | `Vectors` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. |

- **Result:** `list[list[float]]`. Two triples: the balance point, then its velocity.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: Wrong list length; a value that is not finite or is below its limit; There is no balance point when the total mass is 0. Correct the argument that the `name` attribute of the error gives, then call again.
- **Float32 form:** `center_of_mass_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
centre, speed = nb.center_of_mass(mu, pos, vel)
print([round(x, 6) for x in centre])
print([round(x, 6) for x in speed])
```

The program prints this:

```text
[0.0, 0.0, 0.0]
[0.0, 0.0, 0.0]
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `to_center_of_mass_frame`

- **In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.
- **Call:** `to_center_of_mass_frame(mu: Masses, pos: Work, vel: Work) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Work` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Work` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. The function updates it. |

- **Result:** `None`. Nothing is returned. `pos` and `vel` hold the shifted values.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: Wrong list length; a value that is not finite or is below its limit; The total mass is 0. Correct the argument that the `name` attribute of the error gives, then call again.
- **Float32 form:** `to_center_of_mass_frame_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
nb.to_center_of_mass_frame(mu, pos, vel)
print([[round(x, 6) for x in p] for p in pos])
```

The program prints this:

```text
[[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
```

- **Method:** Subtracts the balance point from each position and its velocity from each velocity.

### `moment_of_inertia`

- **In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.
- **Call:** `moment_of_inertia(mu: Masses, pos: Vectors) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Vectors` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. |

- **Result:** `float`. One number, in length⁵ per time².
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: Wrong list length; a value that is not finite or is below its limit; The total mass is 0. Correct the argument that the `name` attribute of the error gives, then call again.
- **Float32 form:** `moment_of_inertia_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(round(nb.moment_of_inertia(mu, pos), 6))
```

The program prints this:

```text
0.24
```

- **Method:** Adds the mass times the squared distance from the balance point.

### `moment_of_inertia_rate`

- **In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.
- **Call:** `moment_of_inertia_rate(mu: Masses, pos: Vectors, vel: Vectors) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Vectors` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. |
| `vel` | `Vectors` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. |

- **Result:** `float`. One number, in length⁵ per time³.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: Wrong list length; a value that is not finite or is below its limit; The total mass is 0. Correct the argument that the `name` attribute of the error gives, then call again.
- **Float32 form:** `moment_of_inertia_rate_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(round(nb.moment_of_inertia_rate(mu, pos, vel), 6))
```

The program prints this:

```text
0.0
```

- **Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### `inertia_tensor`

- **In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.
- **Call:** `inertia_tensor(mu: Masses, pos: Vectors) -> list[list[float]]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Vectors` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. |

- **Result:** `list[list[float]]`. A 3 by 3 table, in length⁵ per time².
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: Wrong list length; a value that is not finite or is below its limit; The total mass is 0. Correct the argument that the `name` attribute of the error gives, then call again.
- **Float32 form:** `inertia_tensor_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print([[round(x, 6) for x in p] for p in nb.inertia_tensor(mu, pos)])
```

The program prints this:

```text
[[0.0, 0.0, 0.0], [0.0, 0.24, 0.0], [0.0, 0.0, 0.24]]
```

- **Method:** Builds the table from the offsets of the bodies from the balance point.

### `leapfrog_kdk`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.
- **Call:** `leapfrog_kdk(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Work` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Work` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Work` | - | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `float` | - | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `float` | time units | the length of one time step, in time units. | It is finite. It may be 0 or negative. |
| `steps` | `int` | - | how many steps to take, a whole number from 0 up. | - |

- **Result:** `None`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
  - After an error the lists may hold a part-way result.
- **Float32 form:** `leapfrog_kdk_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.leapfrog_kdk(mu, pos, vel, acc, 0.01, 0.01, 10)
print([[round(x, 6) for x in p] for p in pos])
```

The program prints this:

```text
[[-0.398005, -0.049918, 0.0], [0.597007, 0.074877, 0.0]]
```

- **Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### `leapfrog_dkd`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.
- **Call:** `leapfrog_dkd(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Work` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Work` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Work` | - | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `float` | - | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `float` | time units | the length of one time step, in time units. | It is finite. It may be 0 or negative. |
| `steps` | `int` | - | how many steps to take, a whole number from 0 up. | - |

- **Result:** `None`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
  - After an error the lists may hold a part-way result.
- **Float32 form:** `leapfrog_dkd_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.leapfrog_dkd(mu, pos, vel, acc, 0.01, 0.01, 10)
print([[round(x, 6) for x in p] for p in pos])
```

The program prints this:

```text
[[-0.398005, -0.049917, 0.0], [0.597007, 0.074875, 0.0]]
```

- **Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### `leapfrog_kdk_compensated`

- **In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.
- **Call:** `leapfrog_kdk_compensated(mu: Masses, pos: Work, vel: Work, acc: Work, corr: tuple[Work, Work], softening: float, dt: float, steps: int) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Work` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Work` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Work` | - | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `float` | - | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `corr` | `tuple[Work, Work]` | - | two work lists of one `[x, y, z]` triple for each body. They hold the rounding loss. Start them at 0 and keep them between calls. | - |
| `dt` | `float` | time units | the length of one time step, in time units. | It is finite. It may be 0 or negative. |
| `steps` | `int` | - | how many steps to take, a whole number from 0 up. | - |

- **Result:** `None`. Nothing is returned. `pos`, `vel` and `corr` hold the new state.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative; A `corr` list has the wrong length or a value that is not finite. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
  - After an error the lists may hold a part-way result.
- **Float32 form:** `leapfrog_kdk_compensated_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
corr = ([[0.0] * 3 for _ in mu], [[0.0] * 3 for _ in mu])
nb.leapfrog_kdk_compensated(mu, pos, vel, acc, corr, 0.01, 0.01, 10)
print([[round(x, 6) for x in p] for p in pos])
```

The program prints this:

```text
[[-0.398005, -0.049918, 0.0], [0.597007, 0.074877, 0.0]]
```

- **Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### `yoshida4`

- **In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.
- **Call:** `yoshida4(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Work` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Work` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Work` | - | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `float` | - | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `float` | time units | the length of one time step, in time units. | It is finite. It may be 0 or negative. |
| `steps` | `int` | - | how many steps to take, a whole number from 0 up. | - |

- **Result:** `None`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
  - After an error the lists may hold a part-way result.
- **Float32 form:** `yoshida4_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.yoshida4(mu, pos, vel, acc, 0.01, 0.01, 10)
print([[round(x, 6) for x in p] for p in pos])
```

The program prints this:

```text
[[-0.398005, -0.049917, 0.0], [0.597007, 0.074875, 0.0]]
```

- **Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### `yoshida6`

- **In plain words:** Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`.
- **Call:** `yoshida6(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Work` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Work` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Work` | - | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `float` | - | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `float` | time units | the length of one time step, in time units. | It is finite. It may be 0 or negative. |
| `steps` | `int` | - | how many steps to take, a whole number from 0 up. | - |

- **Result:** `None`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
  - After an error the lists may hold a part-way result.
- **Float32 form:** `yoshida6_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.yoshida6(mu, pos, vel, acc, 0.01, 0.01, 10)
print([[round(x, 6) for x in p] for p in pos])
```

The program prints this:

```text
[[-0.398005, -0.049917, 0.0], [0.597007, 0.074875, 0.0]]
```

- **Method:** Sixth-order composition of seven sub-steps (solution A of Yoshida, 1990). Some weights are negative.

### `triple_jump6`

- **In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.
- **Call:** `triple_jump6(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Work` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Work` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Work` | - | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `float` | - | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `float` | time units | the length of one time step, in time units. | It is finite. It may be 0 or negative. |
| `steps` | `int` | - | how many steps to take, a whole number from 0 up. | - |

- **Result:** `None`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
  - After an error the lists may hold a part-way result.
- **Float32 form:** `triple_jump6_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.triple_jump6(mu, pos, vel, acc, 0.01, 0.01, 10)
print([[round(x, 6) for x in p] for p in pos])
```

The program prints this:

```text
[[-0.398005, -0.049917, 0.0], [0.597007, 0.074875, 0.0]]
```

- **Method:** Sixth-order triple-jump composition built on `yoshida4`.

### `triple_jump8`

- **In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.
- **Call:** `triple_jump8(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Work` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Work` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Work` | - | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `float` | - | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `float` | time units | the length of one time step, in time units. | It is finite. It may be 0 or negative. |
| `steps` | `int` | - | how many steps to take, a whole number from 0 up. | - |

- **Result:** `None`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
  - After an error the lists may hold a part-way result.
- **Float32 form:** `triple_jump8_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.triple_jump8(mu, pos, vel, acc, 0.01, 0.01, 10)
print([[round(x, 6) for x in p] for p in pos])
```

The program prints this:

```text
[[-0.398005, -0.049917, 0.0], [0.597007, 0.074875, 0.0]]
```

- **Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### `suzuki4`

- **In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.
- **Call:** `suzuki4(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Work` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Work` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Work` | - | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `float` | - | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `float` | time units | the length of one time step, in time units. | It is finite. It may be 0 or negative. |
| `steps` | `int` | - | how many steps to take, a whole number from 0 up. | - |

- **Result:** `None`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
  - After an error the lists may hold a part-way result.
- **Float32 form:** `suzuki4_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.suzuki4(mu, pos, vel, acc, 0.01, 0.01, 10)
print([[round(x, 6) for x in p] for p in pos])
```

The program prints this:

```text
[[-0.398005, -0.049917, 0.0], [0.597007, 0.074875, 0.0]]
```

- **Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `suzuki6`

- **In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.
- **Call:** `suzuki6(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Work` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Work` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Work` | - | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `float` | - | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `float` | time units | the length of one time step, in time units. | It is finite. It may be 0 or negative. |
| `steps` | `int` | - | how many steps to take, a whole number from 0 up. | - |

- **Result:** `None`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; `softening` is negative. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: Two bodies sit at the same place and `softening` is 0; A force is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
  - After an error the lists may hold a part-way result.
- **Float32 form:** `suzuki6_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.suzuki6(mu, pos, vel, acc, 0.01, 0.01, 10)
print([[round(x, 6) for x in p] for p in pos])
```

The program prints this:

```text
[[-0.398005, -0.049917, 0.0], [0.597007, 0.074875, 0.0]]
```

- **Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `kick`

- **In plain words:** Changes the velocity of each body for a short time `h`, with the pull on each body that you give. It is the first half of a leapfrog step.
- **Call:** `kick(vel: Work, acc: Vectors, h: float) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vel` | `Work` | length units per time unit | the velocity of each body, in length units per time unit. | The function updates it. |
| `acc` | `Vectors` | length per time² | the pull on each body, one `[x, y, z]` triple for each body, in length per time². | Use `accelerations` to get it. |
| `h` | `float` | time units | the length of time to kick, in time units. | It is finite. |

- **Result:** `None`. Nothing is returned. `vel` holds the new velocities.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; a value is not finite. Correct the argument that the `name` attribute of the error gives, then call again.
- **Float32 form:** `kick_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.accelerations(mu, pos, 0.0, acc)
nb.kick(vel, acc, 0.01)
print([[round(x, 6) for x in p] for p in vel])
```

The program prints this:

```text
[[0.004, -0.5, 0.0], [-0.006, 0.75, 0.0]]
```

- **Method:** Adds `acc * h` to each velocity.

### `drift`

- **In plain words:** Moves each body in a straight line for a short time `h`, at its present velocity.
- **Call:** `drift(pos: Work, vel: Vectors, h: float) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pos` | `Work` | length units | the position of each body, in length units. | The function updates it. |
| `vel` | `Vectors` | length units per time unit | the velocity of each body, in length units per time unit. | - |
| `h` | `float` | time units | the length of time to drift, in time units. | It is finite. |

- **Result:** `None`. Nothing is returned. `pos` holds the new positions.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; a value is not finite. Correct the argument that the `name` attribute of the error gives, then call again.
- **Float32 form:** `drift_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
nb.drift(pos, vel, 0.01)
print([[round(x, 6) for x in p] for p in pos])
```

The program prints this:

```text
[[-0.4, -0.005, 0.0], [0.6, 0.0075, 0.0]]
```

- **Method:** Adds `vel * h` to each position.

### `to_jacobi`

- **In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.
- **Call:** `to_jacobi(mu: Masses, pos: Vectors, vel: Vectors, out_pos: Work, out_vel: Work) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². The first value is above 0. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Vectors` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. |
| `vel` | `Vectors` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. |
| `out_pos` | `Work` | - | a work list for the result, one triple for each body. `out_vel`: the same for velocity. | - |

- **Result:** `None`. Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; its first value is not above 0. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: The result is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
- **Float32 form:** `to_jacobi_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
jp = [[0.0] * 3 for _ in mu]
jv = [[0.0] * 3 for _ in mu]
nb.to_jacobi(mu, pos, vel, jp, jv)
print([[round(x, 6) for x in p] for p in jp])
```

The program prints this:

```text
[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]
```

- **Method:** Builds each coordinate from the balance point of the earlier bodies.

### `from_jacobi`

- **In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.
- **Call:** `from_jacobi(mu: Masses, pos: Vectors, vel: Vectors, out_pos: Work, out_vel: Work) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². The first value is above 0. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Vectors` | - | the Jacobi positions from `to_jacobi`. `vel`: the Jacobi velocities. | - |
| `out_pos` | `Work` | - | a work list for the result, one triple for each body. `out_vel`: the same for velocity. | - |

- **Result:** `None`. Nothing is returned. `out_pos` and `out_vel` hold the body coordinates.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; its first value is not above 0. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: The result is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
- **Float32 form:** `from_jacobi_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
jp = [[0.0] * 3 for _ in mu]
jv = [[0.0] * 3 for _ in mu]
nb.to_jacobi(mu, pos, vel, jp, jv)
back = [[0.0] * 3 for _ in mu]
back_v = [[0.0] * 3 for _ in mu]
nb.from_jacobi(mu, jp, jv, back, back_v)
print([[round(x, 6) for x in p] for p in back])
```

The program prints this:

```text
[[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
```

- **Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### `kepler_drift`

- **In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.
- **Call:** `kepler_drift(gm: float, pos: Sequence[float], vel: Sequence[float], dt: float) -> list[list[float]]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gm` | `float` | - | the gravity constant times the sum of the two masses. | It is finite and above 0. |
| `pos` | `Sequence[float]` | - | the start position of one body relative to the other. | It is finite and not all zero. |
| `vel` | `Sequence[float]` | - | the start relative velocity. | It is finite. |
| `dt` | `float` | time units | the time to move on, in time units. | It is finite. It may be negative. |

- **Result:** `list[list[float]]`. Two triples: the new relative position and the new relative velocity.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: `gm` is not above 0; a value is not finite; `pos` is zero; The solver does not converge in 50 steps; the result is too big for the type. Correct the argument that the `name` attribute of the error gives, then call again.
  - `ValueError`. Cause: a vector that must hold three values has a different number of values. Pass exactly three values.
- **Float32 form:** `kepler_drift_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

p, v = nb.kepler_drift(1.0, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.5)
print([round(x, 6) for x in p])
print([round(x, 6) for x in v])
```

The program prints this:

```text
[0.877583, 0.479426, 0.0]
[-0.479426, 0.877583, 0.0]
```

- **Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### `wisdom_holman`

- **In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.
- **Call:** `wisdom_holman(mu: Masses, pos: Work, vel: Work, acc: Work, jpos: Work, jvel: Work, dt: float, steps: int) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². The first value is above 0. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Work` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Work` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Work` | - | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `jpos` | `Work` | - | work lists for Jacobi positions and velocities, one triple for each body. | - |
| `jvel` | `Work` | - | work lists for Jacobi positions and velocities, one triple for each body. | - |
| `dt` | `float` | time units | the length of one time step, in time units. | It is finite. It may be 0 or negative. |
| `steps` | `int` | - | how many steps to take, a whole number from 0 up. | - |

- **Result:** `None`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list has the wrong length; A value is not finite; `mu` has a negative value; its first value is not above 0; The lists may hold a part-way result. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: The result is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
- **Float32 form:** `wisdom_holman_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [1.0, 0.001]
pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]
vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
acc = [[0.0] * 3 for _ in mu]
jp = [[0.0] * 3 for _ in mu]
jv = [[0.0] * 3 for _ in mu]
nb.wisdom_holman(mu, pos, vel, acc, jp, jv, 0.01, 10)
print([[round(x, 6) for x in p] for p in pos])
```

The program prints this:

```text
[[5e-06, 0.0, 0.0], [0.995004, 0.099833, 0.0]]
```

- **Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### `closest_pair`

- **In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.
- **Call:** `closest_pair(pos: Vectors) -> tuple[int, int, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pos` | `Vectors` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list holds at least two bodies. |

- **Result:** `tuple[int, int, float]`. The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A value is not finite; there are fewer than two bodies. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: the distance is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
- **Float32 form:** `closest_pair_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
i, j, distance = nb.closest_pair(pos)
print(i, j, round(distance, 6))
```

The program prints this:

```text
0 1 1.0
```

- **Method:** Compares the squared distance of every pair.

### `linear_closest_approach`

- **In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.
- **Call:** `linear_closest_approach(r1: Sequence[float], v1: Sequence[float], r2: Sequence[float], v2: Sequence[float], dt: float) -> list[float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `Sequence[float]` | - | the positions of the two bodies. | Each is finite. |
| `r2` | `Sequence[float]` | - | the positions of the two bodies. | Each is finite. |
| `v1` | `Sequence[float]` | - | their velocities. | Each is finite. |
| `v2` | `Sequence[float]` | - | their velocities. | Each is finite. |
| `dt` | `float` | - | the length of time to look at. | It is finite and at least 0. |

- **Result:** `list[float]`. Two numbers: the time of the closest pass, and the distance then.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A value is not finite; `dt` is below 0. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: the result is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
  - `ValueError`. Cause: a vector that must hold three values has a different number of values. Pass exactly three values.
- **Float32 form:** `linear_closest_approach_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

r1 = [0.0, 0.0, 0.0]
v1 = [1.0, 0.0, 0.0]
r2 = [5.0, 1.0, 0.0]
v2 = [-1.0, 0.0, 0.0]
t, d = nb.linear_closest_approach(r1, v1, r2, v2, 10.0)
print(round(t, 6), round(d, 6))
```

The program prints this:

```text
2.5 1.0
```

- **Method:** Finds the minimum of the distance on a straight path, within the time window.

### `linear_collision_time`

- **In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.
- **Call:** `linear_collision_time(r1: Sequence[float], v1: Sequence[float], r2: Sequence[float], v2: Sequence[float], radius_sum: float, dt: float) -> float | None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `Sequence[float]` | - | the positions of the centres. | Each is finite. |
| `r2` | `Sequence[float]` | - | the positions of the centres. | Each is finite. |
| `v1` | `Sequence[float]` | - | their velocities. | Each is finite. |
| `v2` | `Sequence[float]` | - | their velocities. | Each is finite. |
| `radius_sum` | `float` | - | the sum of the two radii. | It is finite and at least 0. |
| `dt` | `float` | - | the length of time to look at. | It is finite and at least 0. |

- **Result:** `float | None`. The time of the first touch, or no value (`None`) when they do not touch within `dt`.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A value is not finite; `radius_sum` or `dt` is below 0. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: the time is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
  - `ValueError`. Cause: a vector that must hold three values has a different number of values. Pass exactly three values.
- **Float32 form:** `linear_collision_time_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

r1 = [0.0, 0.0, 0.0]
v1 = [1.0, 0.0, 0.0]
r2 = [5.0, 1.0, 0.0]
v2 = [-1.0, 0.0, 0.0]
print(nb.linear_collision_time(r1, v1, r2, v2, 2.0, 10.0))
print(nb.linear_collision_time(r1, v1, r2, v2, 0.5, 10.0))
```

The program prints this:

```text
1.6339745962155607
None
```

- **Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### `merge_pair`

- **In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.
- **Call:** `merge_pair(mu1: float, r1: Sequence[float], v1: Sequence[float], mu2: float, r2: Sequence[float], v2: Sequence[float]) -> tuple[float, list[float], list[float]]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu1` | `float` | - | the mass of each body times `G`. At least one is above 0. | Each is finite and at least 0. |
| `mu2` | `float` | - | the mass of each body times `G`. At least one is above 0. | Each is finite and at least 0. |
| `r1` | `Sequence[float]` | - | the positions. | Each is finite. |
| `r2` | `Sequence[float]` | - | the positions. | Each is finite. |
| `v1` | `Sequence[float]` | - | the velocities. | Each is finite. |
| `v2` | `Sequence[float]` | - | the velocities. | Each is finite. |

- **Result:** `tuple[float, list[float], list[float]]`. Three values: the joined mass times `G`, the new position and the new velocity.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A value is not finite; a mass is below 0; both masses are 0. Correct the argument that the `name` attribute of the error gives, then call again.
  - `ValueError`. Cause: a vector that must hold three values has a different number of values. Pass exactly three values.
- **Float32 form:** `merge_pair_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

m, r, v = nb.merge_pair(
    0.6, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.4, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]
)
print(m)
print([round(x, 6) for x in r])
print([round(x, 6) for x in v])
```

The program prints this:

```text
1.0
[0.4, 0.0, 0.0]
[0.6, 0.4, 0.0]
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `changeover_weight`

- **In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.
- **Call:** `changeover_weight(r: float, r_crit: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | - | the distance between the bodies. | It is finite and at least 0. |
| `r_crit` | `float` | - | the distance where the weight reaches 1. | It is finite and above 0. |

- **Result:** `float`. One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A value is not finite; `r` is below 0; `r_crit` is not above 0. Correct the argument that the `name` attribute of the error gives, then call again.
- **Float32 form:** `changeover_weight_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

print([round(nb.changeover_weight(r, 1.0), 6) for r in (0.5, 1.0, 2.0, 5.0)])
```

The program prints this:

```text
[0.396687, 1.0, 1.0, 1.0]
```

- **Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### `changeover_weight_derivative`

- **In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.
- **Call:** `changeover_weight_derivative(r: float, r_crit: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | - | the distance between the bodies. | It is finite and at least 0. |
| `r_crit` | `float` | - | the distance where the weight reaches 1. | It is finite and above 0. |

- **Result:** `float`. One number: the slope, per length unit.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A value is not finite; `r` is below 0; `r_crit` is not above 0. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: the result is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
- **Float32 form:** `changeover_weight_derivative_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

print([round(nb.changeover_weight_derivative(r, 1.0), 6) for r in (0.5, 1.0, 2.0, 5.0)])
```

The program prints this:

```text
[2.032211, 0.0, 0.0, 0.0]
```

- **Method:** Takes the exact slope of the same polynomial.

### `mutual_hill_radius`

- **In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.
- **Call:** `mutual_hill_radius(a1: float, a2: float, mu1: float, mu2: float, mu_central: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a1` | `float` | - | the orbit sizes (semi-major axes) of the two bodies. | Each is finite and above 0. |
| `a2` | `float` | - | the orbit sizes (semi-major axes) of the two bodies. | Each is finite and above 0. |
| `mu1` | `float` | - | the mass of each body times `G`. | Each is finite and at least 0. |
| `mu2` | `float` | - | the mass of each body times `G`. | Each is finite and at least 0. |
| `mu_central` | `float` | - | the mass of the central body times `G`. | It is finite and above 0. |

- **Result:** `float`. One length.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A value is not finite; an orbit size is not above 0; a mass is below 0; `mu_central` is not above 0. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: the result is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
- **Float32 form:** `mutual_hill_radius_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

print(round(nb.mutual_hill_radius(1.0, 1.5, 3.0e-6, 1.0e-6, 1.0), 6))
```

The program prints this:

```text
0.013758
```

- **Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### `min_free_fall_time`

- **In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.
- **Call:** `min_free_fall_time(mu: Masses, pos: Vectors) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Vectors` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. |

- **Result:** `float`. One time. It is 0 when two bodies sit at the same place.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: Wrong list length; a value that is not finite or is below its limit; No pair has a positive total mass; a pair time is not finite. Correct the argument that the `name` attribute of the error gives, then call again.
- **Float32 form:** `min_free_fall_time_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(round(nb.min_free_fall_time(mu, pos), 6))
```

The program prints this:

```text
1.0
```

- **Method:** Takes the smallest pair time over all pairs with mass.

### `min_crossing_time`

- **In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.
- **Call:** `min_crossing_time(pos: Vectors, vel: Vectors) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pos` | `Vectors` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list holds at least one body. |
| `vel` | `Vectors` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `pos`. |

- **Result:** `float`. One time.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A list is empty; has the wrong length; holds a value that is not finite; No pair has a speed difference. Correct the argument that the `name` attribute of the error gives, then call again.
- **Float32 form:** `min_crossing_time_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(round(nb.min_crossing_time(pos, vel), 6))
```

The program prints this:

```text
0.8
```

- **Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### `hill_radius`

- **In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.
- **Call:** `hill_radius(a: float, e: float, mu_body: float, mu_central: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | - | the orbit size (semi-major axis). | It is finite and above 0. |
| `e` | `float` | - | the orbit shape (eccentricity). | It is finite, at least 0 and below 1. |
| `mu_body` | `float` | - | the body mass times `G`. | It is finite and at least 0. |
| `mu_central` | `float` | - | the central mass times `G`. | It is finite and above 0. |

- **Result:** `float`. One length. It is 0 for a body with no mass.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A value is not finite; one is outside its range. Correct the argument that the `name` attribute of the error gives, then call again.
- **Float32 form:** `hill_radius_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

print(round(nb.hill_radius(1.0, 0.1, 3.0e-6, 1.0), 6))
```

The program prints this:

```text
0.009
```

- **Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### `virial_ratio`

- **In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.
- **Call:** `virial_ratio(mu: Masses, pos: Vectors, vel: Vectors, softening: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Vectors` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. |
| `vel` | `Vectors` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. |
| `softening` | `float` | - | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |

- **Result:** `float`. One number without unit.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: Wrong list length; a value that is not finite or is below its limit; the pull energy is not above 0. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: Two bodies sit at the same place and `softening` is 0. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
- **Float32 form:** `virial_ratio_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(round(nb.virial_ratio(mu, pos, vel, 0.0), 6))
```

The program prints this:

```text
1.5625
```

- **Method:** Divides twice the motion energy by the size of the pull energy.

### `pair_semi_major_axis`

- **In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.
- **Call:** `pair_semi_major_axis(mu_pair: float, dr: Sequence[float], dv: Sequence[float]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu_pair` | `float` | - | the gravity constant times the sum of the two masses. | It is finite and above 0. |
| `dr` | `Sequence[float]` | - | the relative position of the two bodies. | It is finite and not all zero. |
| `dv` | `Sequence[float]` | - | the relative velocity. | It is finite. |

- **Result:** `float`. One length. It is positive for a bound pair and negative for a free pair.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A value is not finite; `mu_pair` is not above 0; `dr` is zero. Correct the argument that the `name` attribute of the error gives, then call again.
  - `NoValueError` (a `NbodyError`). Cause: The result is not finite. Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.
  - `ValueError`. Cause: a vector that must hold three values has a different number of values. Pass exactly three values.
- **Float32 form:** `pair_semi_major_axis_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

print(round(nb.pair_semi_major_axis(1.0, [1.0, 0.0, 0.0], [0.0, 0.8, 0.0]), 6))
```

The program prints this:

```text
0.735294
```

- **Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### `pair_eccentricity`

- **In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.
- **Call:** `pair_eccentricity(mu_pair: float, dr: Sequence[float], dv: Sequence[float]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu_pair` | `float` | - | the gravity constant times the sum of the two masses. | It is finite and above 0. |
| `dr` | `Sequence[float]` | - | the relative position of the two bodies. | It is finite and not all zero. |
| `dv` | `Sequence[float]` | - | the relative velocity. | It is finite. |

- **Result:** `float`. One number without unit.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A value is not finite; `mu_pair` is not above 0; `dr` is zero. Correct the argument that the `name` attribute of the error gives, then call again.
  - `ValueError`. Cause: a vector that must hold three values has a different number of values. Pass exactly three values.
- **Float32 form:** `pair_eccentricity_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

print(round(nb.pair_eccentricity(1.0, [1.0, 0.0, 0.0], [0.0, 0.8, 0.0]), 6))
```

The program prints this:

```text
0.36
```

- **Method:** Takes the length of the eccentricity vector of the pair.

### `min_pair_period`

- **In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.
- **Call:** `min_pair_period(mu: Masses, pos: Vectors, vel: Vectors) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `Masses` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Vectors` | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. | Each part is finite. The list is as long as `mu`. |
| `vel` | `Vectors` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. | Each part is finite. The list is as long as `mu`. |

- **Result:** `float`. One time.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: Wrong list length; a value that is not finite or is below its limit; No bound pair has a positive total mass. Correct the argument that the `name` attribute of the error gives, then call again.
- **Float32 form:** `min_pair_period_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(round(nb.min_pair_period(mu, pos, vel), 6))
```

The program prints this:

```text
21.712648
```

- **Method:** Computes the Kepler period of each bound pair and keeps the smallest.

### `add`

- **In plain words:** Adds two vectors of three numbers.
- **Call:** `add(a: Sequence[float], b: Sequence[float]) -> list[float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Sequence[float]` | - | the first vector. | - |
| `b` | `Sequence[float]` | - | the second vector. | - |

- **Result:** `list[float]`. A list of three numbers: `a + b`.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A vector does not hold three values. Correct the argument that the `name` attribute of the error gives, then call again.
  - `ValueError`. Cause: a vector that must hold three values has a different number of values. Pass exactly three values.
- **Float32 form:** `add_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

print(nb.add([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]))
```

The program prints this:

```text
[5.0, 7.0, 9.0]
```

- **Method:** Adds part by part.

### `sub`

- **In plain words:** Subtracts the second vector from the first.
- **Call:** `sub(a: Sequence[float], b: Sequence[float]) -> list[float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Sequence[float]` | - | the first vector. | - |
| `b` | `Sequence[float]` | - | the vector to subtract. | - |

- **Result:** `list[float]`. A list of three numbers: `a - b`.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A vector does not hold three values. Correct the argument that the `name` attribute of the error gives, then call again.
  - `ValueError`. Cause: a vector that must hold three values has a different number of values. Pass exactly three values.
- **Float32 form:** `sub_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

print(nb.sub([4.0, 5.0, 6.0], [1.0, 2.0, 3.0]))
```

The program prints this:

```text
[3.0, 3.0, 3.0]
```

- **Method:** Subtracts part by part.

### `scale`

- **In plain words:** Multiplies a vector by one number.
- **Call:** `scale(s: float, a: Sequence[float]) -> list[float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | `float` | - | the number to multiply by. | - |
| `a` | `Sequence[float]` | - | the vector. | - |

- **Result:** `list[float]`. A list of three numbers: `s * a`.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A vector does not hold three values. Correct the argument that the `name` attribute of the error gives, then call again.
  - `ValueError`. Cause: a vector that must hold three values has a different number of values. Pass exactly three values.
- **Float32 form:** `scale_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

print(nb.scale(2.0, [1.0, 2.0, 3.0]))
```

The program prints this:

```text
[2.0, 4.0, 6.0]
```

- **Method:** Multiplies each part by `s`.

### `dot`

- **In plain words:** Gives the dot product of two vectors. It is 0 when the vectors are at right angles.
- **Call:** `dot(a: Sequence[float], b: Sequence[float]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Sequence[float]` | - | the first vector. | - |
| `b` | `Sequence[float]` | - | the second vector. | - |

- **Result:** `float`. One number: the dot product.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A vector does not hold three values. Correct the argument that the `name` attribute of the error gives, then call again.
  - `ValueError`. Cause: a vector that must hold three values has a different number of values. Pass exactly three values.
- **Float32 form:** `dot_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

print(nb.dot([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]))
```

The program prints this:

```text
32.0
```

- **Method:** Adds the products of the matching parts.

### `cross`

- **In plain words:** Gives the cross product of two vectors: a vector at right angles to both.
- **Call:** `cross(a: Sequence[float], b: Sequence[float]) -> list[float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Sequence[float]` | - | the first vector. | - |
| `b` | `Sequence[float]` | - | the second vector. | - |

- **Result:** `list[float]`. A list of three numbers: `a x b`.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A vector does not hold three values. Correct the argument that the `name` attribute of the error gives, then call again.
  - `ValueError`. Cause: a vector that must hold three values has a different number of values. Pass exactly three values.
- **Float32 form:** `cross_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

print(nb.cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]))
```

The program prints this:

```text
[0.0, 0.0, 1.0]
```

- **Method:** Uses the standard formula for the cross product of two three-part vectors.

### `norm`

- **In plain words:** Gives the length of a vector.
- **Call:** `norm(a: Sequence[float]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Sequence[float]` | - | the vector. | - |

- **Result:** `float`. One number: the length of `a`.
- **Errors:**
  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: A vector does not hold three values. Correct the argument that the `name` attribute of the error gives, then call again.
  - `ValueError`. Cause: a vector that must hold three values has a different number of values. Pass exactly three values.
- **Float32 form:** `norm_f32` takes the same arguments and works at f32.
- **Example:**

```python
import pyrmathnbody as nb

print(nb.norm([3.0, 4.0, 0.0]))
```

The program prints this:

```text
5.0
```

- **Method:** Takes the square root of the sum of the squares of the parts.

## Errors

A failed call raises a subclass of `NbodyError`. Read these attributes in an `except` block:

- `status`: the status number of the library.
- `position`: the place of the bad argument in the call (counted from 0), or `None`.
- `name`: the name of the bad argument, or an empty text.
- `reason`: a short text that says what is wrong.
- `detail`: the full record of the library.

```python
import pyrmathnbody as nb

try:
    nb.closest_pair([[0.0, 0.0, 0.0]])
except nb.InvalidInputError as error:
    print("name:", error.name)
    print("position:", error.position)
    print("reason:", error.reason)
    print("status:", error.status)
    print("is a ValueError:", isinstance(error, ValueError))
```

The program prints this:

```text
name: pos
position: 0
reason: must hold at least two bodies
status: 257
is a ValueError: True
```

These classes exist:

- `InvalidInputError` (also a `ValueError`): an argument is not valid.
- `NoValueError`: the inputs are valid but the result has no value, for example two bodies at one place with `softening` 0.
- `NullPointerError`, `PanicError` and `UnknownError`: faults inside the library. You should not see them.
- `LibraryNotFoundError` (also an `OSError`): the import cannot load the compiled library.
- `ValueError`: a vector that must hold three values has a different number. The package checks this before the call.

## Number types

Keep the same function name. Python `float` arguments use double precision and keep the same
results as before. If all real inputs are `numpy.float32`, the call uses single precision.
The package does not import NumPy; import it yourself when you need these scalars.
The explicit `_f32` names still accept ordinary numbers. A finite input above the single
precision range raises `ValueError` instead of becoming infinity.

An `int` or `fractions.Fraction` selects the ratio input form where the table below permits it.
A `float` beside it selects double precision, with the same checks on each integer.
Integers must fit exactly in a Python float: `2**53 + 1` raises `ValueError`.
Ratios with a zero denominator raise `ZeroDivisionError` when you construct the `Fraction`.
`bool` is refused, including inside real-valued lists. Step counts remain integer controls.
The current ratio forms return rounded floating-point results; none promises an exact result.
An exact result, when present in the number-form list, uses `fractions.Fraction`.

```python
from fractions import Fraction
import pyrmathnbody as nb

print(nb.scale(2.0, [1.0, 2.0, 3.0]))
print(nb.scale(2, [1, 2, 3]))
print(nb.scale(Fraction(1, 2), [Fraction(1), Fraction(2), Fraction(3)]))
print(nb.scale_f32(2.0, [1.0, 2.0, 3.0]))
```

```text
[2.0, 4.0, 6.0]
[2.0, 4.0, 6.0]
[0.5, 1.0, 1.5]
[2.0, 4.0, 6.0]
```

With NumPy already imported, `nb.scale(numpy.float32(2), numpy.array([1, 2, 3],
dtype=numpy.float32))` also gives `[2.0, 4.0, 6.0]` through single precision.
Lists of numbers are converted by Python before the call; the compiled library receives
its usual buffers. Functions that update lists still write their results into those lists.

<!-- number-forms-exclusions:start -->

No ratio or integer form: `closest_pair`, `kick`, `drift`, `min_crossing_time`, `to_henon_hm86`, `add`, `sub`, `dot`, `cross`, `norm`. These forms are absent from the central number-form list. Use float inputs for them.

The following interfaces keep their present forms because their inputs have a different layout from the numeric sequence binding.

| Function | Form limit and reason |
| --- | --- |
| `changeover_weight_batch` | No forms: the Python binding has no per-lane Result output buffers. |
| `changeover_weight_derivative_batch` | No forms: the Python binding has no per-lane Result output buffers. |
| `pair_semi_major_axis_batch` | No forms: the Python binding has no per-lane Result output buffers. |

<!-- number-forms-exclusions:end -->

## Accuracy

- The team compared each function with reference values that come from sums at 60 digits, and with a coarse check of whole orbits.
- The report has an entry for each function that has reference rows, at f64 and at f32 where the reference data has both.
- The largest error in the report is `1.947e11`, for `hybrid_dll98` at f64.
- The numbers of the report are in units of `eps * scale`: the smallest relative step of the number type times the size of the values.
- The checks measure agreement with the specified operations. They do not measure long-run energy conservation or speed.
- Read the [validation report](https://github.com/ricemath/ricemath-nbody/blob/main/docs/validation-report.json) for every number.

## Release notes

Newest first.

- **Unreleased:** plain-language pages that explain every function, and the improved PyPI page.
- **0.1.1 (2026-12-11):** the first release of `pyrmathnbody` on PyPI. It uses version 0.1.1 of the library. Every function in this page is in it, at f64 and at f32.

Read the full [CHANGELOG.md](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-nbody/issues).

## Numbers with an uncertainty

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

Plain calls do not change. A function of `hill_radius`, `mutual_hill_radius`, `changeover_weight` and
`changeover_weight_derivative` also accepts any object with the attributes `nominal` and `std_dev`
(for example `pyrmathuncertain.Uncertain`), in the same argument position.

```py
import pyrmathnbody as nb

nb.hill_radius(1.0, 0.1, 1e-3, 1.0)  # plain call
nb.hill_radius(U(1.0, 0.01), U(0.1, 0.01), 1e-3, 1.0)  # U(value, std_dev): uncertain call
```

The value of the uncertain result has the bits of the plain result. Within 2 standard deviations of
a limit the call gives the result and a `pyrmathnbody.NearLimitWarning` that names the input.

### Forms with uncertainty that are not in this language yet

| Rust name | Reason |
|---|---|
| `linear_closest_approach_u` | not exported, the C form comes with its own task; this binding uses the C API |
| `linear_collision_time_u` | not exported, the C form comes with its own task; this binding uses the C API |
| `merge_pair_u` | not exported, the C form comes with its own task; this binding uses the C API |
| `kepler_drift_u` | not exported, the C form comes with its own task; this binding uses the C API |
| `pair_semi_major_axis_u` | not exported, the C form comes with its own task; this binding uses the C API |
| `pair_eccentricity_u` | not exported, the C form comes with its own task; this binding uses the C API |
| `scale_u` | not exported, the C form comes with its own task; this binding uses the C API |
| `add_u` | not in this language yet; the measured vector binding comes with its own task |
| `sub_u` | not in this language yet; the measured vector binding comes with its own task |
| `dot_u` | not in this language yet; the measured vector binding comes with its own task |
| `cross_u` | not in this language yet; the measured vector binding comes with its own task |
| `norm_u` | not in this language yet; the measured vector binding comes with its own task |
| `momentum_u` | not exported, the C form comes with its own task; this binding uses the C API |
| `angular_momentum_u` | not exported, the C form comes with its own task; this binding uses the C API |
| `center_of_mass_u` | not exported, the C form comes with its own task; this binding uses the C API |
| `moment_of_inertia_u` | not exported, the C form comes with its own task; this binding uses the C API |
| `moment_of_inertia_rate_u` | not exported, the C form comes with its own task; this binding uses the C API |

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.


<!-- user-page -->
