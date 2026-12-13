# pyrmathnbody

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

## Install

```sh
pip install pyrmathnbody
```

- Python 3.11 or later is required.
- Wheels support Linux (x86_64 and aarch64, manylinux and musllinux).
- Wheels support macOS (x86_64 and arm64) and Windows (x64).
- A wheel has no runtime dependency.

Use `import pyrmathnbody as nb` in your program.
Read the [install guide](https://github.com/ricemath/ricemath-nbody/blob/main/docs/python-install.md),
the [wheel notes](https://github.com/ricemath/ricemath-nbody/blob/main/docs/python-wheels.md),
and the [Python notes](https://github.com/ricemath/ricemath-nbody/blob/main/docs/python-notes.md).

## Quick start

This program finds the energy and the closest pair of two bodies.
A body is one object, such as a star or planet.
Each body has a `mu` value, a position and a velocity.
`mu` is the mass times the gravity constant `G`.
Use one length unit `L` and one time unit `t` throughout a call.
For example, use astronomical units and years.
Then `mu` has unit `L³/t²`.

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(f"energy {nb.energy(mu, pos, vel, 0.0):.15g}")
i, j, distance = nb.closest_pair(pos)
print(f"closest_pair {i} {j} {distance:.15g}")
```

```text
energy -0.0525
closest_pair 0 1 1
```

An input outside its limits raises an exception:

```python
import pyrmathnbody as nb

try:
    nb.hill_radius(1.0, 1.2, 0.001, 1.0)
except nb.InvalidInputError as error:
    print(type(error).__name__)
    print("name", error.name)
    print("reason", error.reason)
```

```text
InvalidInputError
name e
reason must be finite, at least 0 and below 1
```

## Functions

Each name links to its full description.
Each function has an `_f32` form in the same section.

- [`accelerations`](#accelerations)
- [`energy`](#energy)
- [`momentum`](#momentum)
- [`angular_momentum`](#angular_momentum)
- [`center_of_mass`](#center_of_mass)
- [`to_center_of_mass_frame`](#to_center_of_mass_frame)
- [`moment_of_inertia`](#moment_of_inertia)
- [`moment_of_inertia_rate`](#moment_of_inertia_rate)
- [`inertia_tensor`](#inertia_tensor)
- [`leapfrog_kdk`](#leapfrog_kdk)
- [`leapfrog_dkd`](#leapfrog_dkd)
- [`leapfrog_kdk_compensated`](#leapfrog_kdk_compensated)
- [`yoshida4`](#yoshida4)
- [`triple_jump6`](#triple_jump6)
- [`triple_jump8`](#triple_jump8)
- [`suzuki4`](#suzuki4)
- [`suzuki6`](#suzuki6)
- [`to_jacobi`](#to_jacobi)
- [`from_jacobi`](#from_jacobi)
- [`kepler_drift`](#kepler_drift)
- [`wisdom_holman`](#wisdom_holman)
- [`closest_pair`](#closest_pair)
- [`linear_closest_approach`](#linear_closest_approach)
- [`linear_collision_time`](#linear_collision_time)
- [`merge_pair`](#merge_pair)
- [`changeover_weight`](#changeover_weight)
- [`changeover_weight_derivative`](#changeover_weight_derivative)
- [`mutual_hill_radius`](#mutual_hill_radius)
- [`min_free_fall_time`](#min_free_fall_time)
- [`min_crossing_time`](#min_crossing_time)
- [`hill_radius`](#hill_radius)
- [`virial_ratio`](#virial_ratio)
- [`pair_semi_major_axis`](#pair_semi_major_axis)
- [`pair_eccentricity`](#pair_eccentricity)
- [`min_pair_period`](#min_pair_period)
- [`kick`](#kick)
- [`drift`](#drift)
- [`add`](#add)
- [`sub`](#sub)
- [`scale`](#scale)
- [`dot`](#dot)
- [`cross`](#cross)
- [`norm`](#norm)

The type names in the calls mean:

- `Masses = Sequence[float]`: a sequence of mass values times `G`.
- `Vectors = Sequence[Sequence[float]]`: one `[x, y, z]` vector per body.
- `Work = MutableSequence[list[float]]`: a writable list of vectors.
- `Sequence[float]`: a vector with exactly three numbers.

Use lists for writable arrays. Each row must have three numbers.
A work array must have one row per body. Use separate arrays for work and results.
An in-place function changes the given lists and returns `None`.
A finite number is neither infinity nor NaN (a missing numeric value).
Softening is a small length that limits the pull at very short distances.
Use `softening = 0.0` for the exact point-mass field.
A time step is one interval in a run.
The order of a method tells how fast its error falls as you reduce the step.
Jacobi coordinates give each body relative to the balance point of the earlier bodies.
A semi-major axis gives the size of an orbit.
Eccentricity gives its shape: 0 is a circle and 1 is the limit of a bound orbit.

### accelerations

**In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

**Call:**

```python-signature
def accelerations(mu: Masses, pos: Vectors, softening: float, acc: Work) -> None: ...
def accelerations_f32(mu: Masses, pos: Vectors, softening: float, acc: Work) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Vectors` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `softening` | `float` | L | Length that limits the pull at short distances. | Finite and ≥ 0. |
| `acc` | `Work` | L/t² | Acceleration work array. | One three-number row per body. Initial values do not matter. |

**Result:** `None`. Unit: L/t² in `acc`. The pull on each body, written into `acc`, in length per time².

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): Bodies coincide with zero softening, or a force is not finite. Use positive softening or separate the bodies.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.accelerations(mu, pos, 0.0, acc)
print([[round(x, 8) for x in row] for row in acc])
```

```text
[[0.4, 0.0, 0.0], [-0.6, 0.0, 0.0]]
```

**Method:** Adds up the pull of every other body on each body, pair by pair.

### energy

**In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

**Call:**

```python-signature
def energy(mu: Masses, pos: Vectors, vel: Vectors, softening: float) -> float: ...
def energy_f32(mu: Masses, pos: Vectors, vel: Vectors, softening: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Vectors` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Vectors` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |
| `softening` | `float` | L | Length that limits the pull at short distances. | Finite and ≥ 0. |

**Result:** `float`. Unit: L⁵/t⁴. One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): Bodies coincide with zero softening, or the energy is not finite. Use positive softening or separate the bodies.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(nb.energy(mu, pos, vel, 0.0))
```

```text
-0.05249999999999999
```

**Method:** Adds the motion energy of each body to the pull energy of each pair.

### momentum

**In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

**Call:**

```python-signature
def momentum(mu: Masses, vel: Vectors) -> list[float]: ...
def momentum_f32(mu: Masses, vel: Vectors) -> list[float]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `vel` | `Vectors` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |

**Result:** `list[float]`. Unit: L⁴/t³. Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(nb.momentum(mu, vel))
```

```text
[0.0, 5.551115123125783e-17, 0.0]
```

**Method:** Adds the mass times the velocity of every body.

### angular_momentum

**In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

**Call:**

```python-signature
def angular_momentum(mu: Masses, pos: Vectors, vel: Vectors) -> list[float]: ...
def angular_momentum_f32(mu: Masses, pos: Vectors, vel: Vectors) -> list[float]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Vectors` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Vectors` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |

**Result:** `list[float]`. Unit: L⁵/t³. Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(nb.angular_momentum(mu, pos, vel))
```

```text
[0.0, 0.0, 0.3]
```

**Method:** Adds the mass times the cross product of position and velocity of every body.

### center_of_mass

**In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

**Call:**

```python-signature
def center_of_mass(mu: Masses, pos: Vectors, vel: Vectors) -> list[list[float]]: ...
def center_of_mass_f32(mu: Masses, pos: Vectors, vel: Vectors) -> list[list[float]]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Vectors` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Vectors` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |

**Result:** `list[list[float]]`. Unit: L for position; L/t for velocity. Two triples: the balance point, then its velocity.

Entry 0 is `[x, y, z]` position. Entry 1 is `[vx, vy, vz]` velocity.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The total mass is zero. Give at least one body positive mass.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(nb.center_of_mass(mu, pos, vel))
```

```text
[[0.0, 0.0, 0.0], [0.0, 5.551115123125783e-17, 0.0]]
```

**Method:** Takes the mass-weighted average of the positions and of the velocities.

### to_center_of_mass_frame

**In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

**Call:**

```python-signature
def to_center_of_mass_frame(mu: Masses, pos: Work, vel: Work) -> None: ...
def to_center_of_mass_frame_f32(mu: Masses, pos: Work, vel: Work) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Work` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Work` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |

**Result:** `None`. Unit: L for position; L/t for velocity. Nothing is returned. `pos` and `vel` hold the shifted values.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The total mass is zero or the result is not finite. Give a positive total mass and rescale the units.

Other failures and invalid Python object types are described in [Errors](#errors).

An error can leave a part-way result in the writable arrays. Save a copy before a step if you need to recover.

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
nb.to_center_of_mass_frame(mu, pos, vel)
print([[round(x, 8) for x in row] for row in pos])
```

```text
[[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
```

**Method:** Subtracts the balance point from each position and its velocity from each velocity.

### moment_of_inertia

**In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

**Call:**

```python-signature
def moment_of_inertia(mu: Masses, pos: Vectors) -> float: ...
def moment_of_inertia_f32(mu: Masses, pos: Vectors) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Vectors` | L | Position of each body. | One three-number row per body. All numbers finite. |

**Result:** `float`. Unit: L⁵/t². One number, in length⁵ per time².

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The total mass is zero or the result is not finite. Give a positive total mass and rescale the units.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(nb.moment_of_inertia(mu, pos))
```

```text
0.24
```

**Method:** Adds the mass times the squared distance from the balance point.

### moment_of_inertia_rate

**In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

**Call:**

```python-signature
def moment_of_inertia_rate(mu: Masses, pos: Vectors, vel: Vectors) -> float: ...
def moment_of_inertia_rate_f32(mu: Masses, pos: Vectors, vel: Vectors) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Vectors` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Vectors` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |

**Result:** `float`. Unit: L⁵/t³. One number, in length⁵ per time³.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The total mass is zero or the result is not finite. Give a positive total mass and rescale the units.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(nb.moment_of_inertia_rate(mu, pos, vel))
```

```text
0.0
```

**Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### inertia_tensor

**In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

**Call:**

```python-signature
def inertia_tensor(mu: Masses, pos: Vectors) -> list[list[float]]: ...
def inertia_tensor_f32(mu: Masses, pos: Vectors) -> list[list[float]]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Vectors` | L | Position of each body. | One three-number row per body. All numbers finite. |

**Result:** `list[list[float]]`. Unit: L⁵/t². A 3 by 3 table, in length⁵ per time².

Rows and columns use the x, y and z order. Entries have the same unit.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The total mass is zero or the result is not finite. Give a positive total mass and rescale the units.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(nb.inertia_tensor(mu, pos))
```

```text
[[0.0, 0.0, 0.0], [0.0, 0.24, 0.0], [0.0, 0.0, 0.24]]
```

**Method:** Builds the table from the offsets of the bodies from the balance point.

### leapfrog_kdk

**In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

**Call:**

```python-signature
def leapfrog_kdk(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None: ...
def leapfrog_kdk_f32(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Work` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Work` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |
| `acc` | `Work` | L/t² | Acceleration work array. | One three-number row per body. Initial values do not matter. |
| `softening` | `float` | L | Length that limits the pull at short distances. | Finite and ≥ 0. |
| `dt` | `float` | t | Time step or time window. | Finite; may be zero or negative. |
| `steps` | `int` | none | Number of time steps. | Integer in 0..2**32-1. |

**Result:** `None`. Unit: L for positions; L/t for velocities. Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

An error can leave a part-way result in the writable arrays. Save a copy before a step if you need to recover.

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.leapfrog_kdk(mu, pos, vel, acc, 0.0, 0.01, 10)
print([[round(x, 8) for x in row] for row in pos])
```

```text
[[-0.39800442, -0.04991775, 0.0], [0.59700663, 0.07487662, 0.0]]
```

**Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### leapfrog_dkd

**In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

**Call:**

```python-signature
def leapfrog_dkd(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None: ...
def leapfrog_dkd_f32(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Work` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Work` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |
| `acc` | `Work` | L/t² | Acceleration work array. | One three-number row per body. Initial values do not matter. |
| `softening` | `float` | L | Length that limits the pull at short distances. | Finite and ≥ 0. |
| `dt` | `float` | t | Time step or time window. | Finite; may be zero or negative. |
| `steps` | `int` | none | Number of time steps. | Integer in 0..2**32-1. |

**Result:** `None`. Unit: L for positions; L/t for velocities. Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

An error can leave a part-way result in the writable arrays. Save a copy before a step if you need to recover.

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.leapfrog_dkd(mu, pos, vel, acc, 0.0, 0.01, 10)
print([[round(x, 8) for x in row] for row in pos])
```

```text
[[-0.39800454, -0.04991651, 0.0], [0.5970068, 0.07487476, 0.0]]
```

**Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### leapfrog_kdk_compensated

**In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

**Call:**

```python-signature
def leapfrog_kdk_compensated(mu: Masses, pos: Work, vel: Work, acc: Work, corr: tuple[Work, Work], softening: float, dt: float, steps: int) -> None: ...
def leapfrog_kdk_compensated_f32(mu: Masses, pos: Work, vel: Work, acc: Work, corr: tuple[Work, Work], softening: float, dt: float, steps: int) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Work` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Work` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |
| `acc` | `Work` | L/t² | Acceleration work array. | One three-number row per body. Initial values do not matter. |
| `corr` | `tuple[Work, Work]` | L and L/t | Pair `(pos_c, vel_c)` of correction arrays. Start at zero and keep between calls. | Two arrays, each with one finite three-number row per body. |
| `softening` | `float` | L | Length that limits the pull at short distances. | Finite and ≥ 0. |
| `dt` | `float` | t | Time step or time window. | Finite; may be zero or negative. |
| `steps` | `int` | none | Number of time steps. | Integer in 0..2**32-1. |

**Result:** `None`. Unit: L for positions; L/t for velocities. Nothing is returned. `pos`, `vel` and `corr` hold the new state.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

An error can leave a part-way result in the writable arrays. Save a copy before a step if you need to recover.

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
corr = ([[0.0, 0.0, 0.0] for _ in mu], [[0.0, 0.0, 0.0] for _ in mu])
nb.leapfrog_kdk_compensated(mu, pos, vel, acc, corr, 0.0, 0.01, 10)
print([[round(x, 8) for x in row] for row in pos])
```

```text
[[-0.39800442, -0.04991775, 0.0], [0.59700663, 0.07487662, 0.0]]
```

**Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### yoshida4

**In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

**Call:**

```python-signature
def yoshida4(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None: ...
def yoshida4_f32(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Work` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Work` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |
| `acc` | `Work` | L/t² | Acceleration work array. | One three-number row per body. Initial values do not matter. |
| `softening` | `float` | L | Length that limits the pull at short distances. | Finite and ≥ 0. |
| `dt` | `float` | t | Time step or time window. | Finite; may be zero or negative. |
| `steps` | `int` | none | Number of time steps. | Integer in 0..2**32-1. |

**Result:** `None`. Unit: L for positions; L/t for velocities. Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

An error can leave a part-way result in the writable arrays. Save a copy before a step if you need to recover.

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.yoshida4(mu, pos, vel, acc, 0.0, 0.01, 10)
print([[round(x, 8) for x in row] for row in pos])
```

```text
[[-0.39800446, -0.04991692, 0.0], [0.59700669, 0.07487538, 0.0]]
```

**Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### triple_jump6

**In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

**Call:**

```python-signature
def triple_jump6(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None: ...
def triple_jump6_f32(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Work` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Work` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |
| `acc` | `Work` | L/t² | Acceleration work array. | One three-number row per body. Initial values do not matter. |
| `softening` | `float` | L | Length that limits the pull at short distances. | Finite and ≥ 0. |
| `dt` | `float` | t | Time step or time window. | Finite; may be zero or negative. |
| `steps` | `int` | none | Number of time steps. | Integer in 0..2**32-1. |

**Result:** `None`. Unit: L for positions; L/t for velocities. Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

An error can leave a part-way result in the writable arrays. Save a copy before a step if you need to recover.

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.triple_jump6(mu, pos, vel, acc, 0.0, 0.01, 10)
print([[round(x, 8) for x in row] for row in pos])
```

```text
[[-0.39800446, -0.04991692, 0.0], [0.59700669, 0.07487538, 0.0]]
```

**Method:** Sixth-order triple-jump composition built on `yoshida4`.

### triple_jump8

**In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

**Call:**

```python-signature
def triple_jump8(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None: ...
def triple_jump8_f32(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Work` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Work` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |
| `acc` | `Work` | L/t² | Acceleration work array. | One three-number row per body. Initial values do not matter. |
| `softening` | `float` | L | Length that limits the pull at short distances. | Finite and ≥ 0. |
| `dt` | `float` | t | Time step or time window. | Finite; may be zero or negative. |
| `steps` | `int` | none | Number of time steps. | Integer in 0..2**32-1. |

**Result:** `None`. Unit: L for positions; L/t for velocities. Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

An error can leave a part-way result in the writable arrays. Save a copy before a step if you need to recover.

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.triple_jump8(mu, pos, vel, acc, 0.0, 0.01, 10)
print([[round(x, 8) for x in row] for row in pos])
```

```text
[[-0.39800446, -0.04991692, 0.0], [0.59700669, 0.07487538, 0.0]]
```

**Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### suzuki4

**In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

**Call:**

```python-signature
def suzuki4(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None: ...
def suzuki4_f32(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Work` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Work` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |
| `acc` | `Work` | L/t² | Acceleration work array. | One three-number row per body. Initial values do not matter. |
| `softening` | `float` | L | Length that limits the pull at short distances. | Finite and ≥ 0. |
| `dt` | `float` | t | Time step or time window. | Finite; may be zero or negative. |
| `steps` | `int` | none | Number of time steps. | Integer in 0..2**32-1. |

**Result:** `None`. Unit: L for positions; L/t for velocities. Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

An error can leave a part-way result in the writable arrays. Save a copy before a step if you need to recover.

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.suzuki4(mu, pos, vel, acc, 0.0, 0.01, 10)
print([[round(x, 8) for x in row] for row in pos])
```

```text
[[-0.39800446, -0.04991692, 0.0], [0.59700669, 0.07487538, 0.0]]
```

**Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### suzuki6

**In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

**Call:**

```python-signature
def suzuki6(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None: ...
def suzuki6_f32(mu: Masses, pos: Work, vel: Work, acc: Work, softening: float, dt: float, steps: int) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Work` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Work` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |
| `acc` | `Work` | L/t² | Acceleration work array. | One three-number row per body. Initial values do not matter. |
| `softening` | `float` | L | Length that limits the pull at short distances. | Finite and ≥ 0. |
| `dt` | `float` | t | Time step or time window. | Finite; may be zero or negative. |
| `steps` | `int` | none | Number of time steps. | Integer in 0..2**32-1. |

**Result:** `None`. Unit: L for positions; L/t for velocities. Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

An error can leave a part-way result in the writable arrays. Save a copy before a step if you need to recover.

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.suzuki6(mu, pos, vel, acc, 0.0, 0.01, 10)
print([[round(x, 8) for x in row] for row in pos])
```

```text
[[-0.39800446, -0.04991692, 0.0], [0.59700669, 0.07487538, 0.0]]
```

**Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### to_jacobi

**In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

**Call:**

```python-signature
def to_jacobi(mu: Masses, pos: Vectors, vel: Vectors, out_pos: Work, out_vel: Work) -> None: ...
def to_jacobi_f32(mu: Masses, pos: Vectors, vel: Vectors, out_pos: Work, out_vel: Work) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. First value > 0. |
| `pos` | `Vectors` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Vectors` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |
| `out_pos` | `Work` | L | Output positions. Entry 0 is the system balance point or its velocity. | One three-number row per body. Initial values do not matter. |
| `out_vel` | `Work` | L/t | Output velocities. Entry 0 is the system balance point or its velocity. | One three-number row per body. Initial values do not matter. |

**Result:** `None`. Unit: L for positions; L/t for velocities. Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
out_pos = [[0.0, 0.0, 0.0] for _ in mu]
out_vel = [[0.0, 0.0, 0.0] for _ in mu]
nb.to_jacobi(mu, pos, vel, out_pos, out_vel)
print([[round(x, 8) for x in row] for row in out_pos])
```

```text
[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]
```

**Method:** Builds each coordinate from the balance point of the earlier bodies.

### from_jacobi

**In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

**Call:**

```python-signature
def from_jacobi(mu: Masses, pos: Vectors, vel: Vectors, out_pos: Work, out_vel: Work) -> None: ...
def from_jacobi_f32(mu: Masses, pos: Vectors, vel: Vectors, out_pos: Work, out_vel: Work) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. First value > 0. |
| `pos` | `Vectors` | L | Jacobi positions. | One three-number row per body. All numbers finite. |
| `vel` | `Vectors` | L/t | Jacobi velocities. | One three-number row per body. All numbers finite. |
| `out_pos` | `Work` | L | Output positions. | One three-number row per body. Initial values do not matter. |
| `out_vel` | `Work` | L/t | Output velocities. | One three-number row per body. Initial values do not matter. |

**Result:** `None`. Unit: L for positions; L/t for velocities. Nothing is returned. `out_pos` and `out_vel` hold the body coordinates.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
out_pos = [[0.0, 0.0, 0.0] for _ in mu]
out_vel = [[0.0, 0.0, 0.0] for _ in mu]
nb.to_jacobi(mu, pos, vel, out_pos, out_vel)
pos, vel = out_pos, out_vel
out_pos = [[0.0, 0.0, 0.0] for _ in mu]
out_vel = [[0.0, 0.0, 0.0] for _ in mu]
nb.from_jacobi(mu, pos, vel, out_pos, out_vel)
print([[round(x, 8) for x in row] for row in out_pos])
```

```text
[[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
```

**Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### kepler_drift

**In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

**Call:**

```python-signature
def kepler_drift(gm: float, pos: Sequence[float], vel: Sequence[float], dt: float) -> list[list[float]]: ...
def kepler_drift_f32(gm: float, pos: Sequence[float], vel: Sequence[float], dt: float) -> list[list[float]]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gm` | `float` | L³/t² | Sum of the two masses times `G`. | Finite and > 0. |
| `pos` | `Sequence[float]` | L | Relative position. | Exactly three finite numbers. Not all zero. |
| `vel` | `Sequence[float]` | L/t | Relative velocity. | Exactly three finite numbers. |
| `dt` | `float` | t | Time step or time window. | Finite; may be zero or negative. |

**Result:** `list[list[float]]`. Unit: L for position; L/t for velocity. Two triples: the new relative position and the new relative velocity.

Entry 0 is `[x, y, z]` position. Entry 1 is `[vx, vy, vz]` velocity.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The solver fails to converge in 50 iterations, or a value exceeds the number range. Reduce the time step or rescale the units.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

position, velocity = nb.kepler_drift(1.0, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.1)
print([round(x, 8) for x in position])
print([round(x, 8) for x in velocity])
```

```text
[0.99500417, 0.09983342, 0.0]
[-0.09983342, 0.99500417, 0.0]
```

**Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### wisdom_holman

**In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

**Call:**

```python-signature
def wisdom_holman(mu: Masses, pos: Work, vel: Work, acc: Work, jpos: Work, jvel: Work, dt: float, steps: int) -> None: ...
def wisdom_holman_f32(mu: Masses, pos: Work, vel: Work, acc: Work, jpos: Work, jvel: Work, dt: float, steps: int) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. First value > 0. |
| `pos` | `Work` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Work` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |
| `acc` | `Work` | L/t² | Acceleration work array. | One three-number row per body. Initial values do not matter. |
| `jpos` | `Work` | L | Jacobi position work array. | One three-number row per body. Initial values do not matter. |
| `jvel` | `Work` | L/t | Jacobi velocity work array. | One three-number row per body. Initial values do not matter. |
| `dt` | `float` | t | Time step or time window. | Finite; may be zero or negative. |
| `steps` | `int` | none | Number of time steps. | Integer in 0..2**32-1. |

**Result:** `None`. Unit: L for positions; L/t for velocities. Nothing is returned. `pos` and `vel` hold the state after the steps.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

An error can leave a part-way result in the writable arrays. Save a copy before a step if you need to recover.

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
jpos = [[0.0, 0.0, 0.0] for _ in mu]
jvel = [[0.0, 0.0, 0.0] for _ in mu]
nb.wisdom_holman(mu, pos, vel, acc, jpos, jvel, 0.01, 10)
print([[round(x, 8) for x in row] for row in pos])
```

```text
[[-0.39800446, -0.04991692, 0.0], [0.59700669, 0.07487538, 0.0]]
```

**Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### closest_pair

**In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

**Call:**

```python-signature
def closest_pair(pos: Vectors) -> tuple[int, int, float]: ...
def closest_pair_f32(pos: Vectors) -> tuple[int, int, float]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pos` | `Vectors` | L | Position of each body. | One three-number row per body. All numbers finite. At least two bodies. |

**Result:** `tuple[int, int, float]`. Unit: none for indices; L for distance. The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie.

The tuple fields are `i`, `j` (zero-based body indices), and `distance`.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): No finite distance can be found. Rescale the positions.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(nb.closest_pair(pos))
```

```text
(0, 1, 1.0)
```

**Method:** Compares the squared distance of every pair.

### linear_closest_approach

**In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

**Call:**

```python-signature
def linear_closest_approach(r1: Sequence[float], v1: Sequence[float], r2: Sequence[float], v2: Sequence[float], dt: float) -> list[float]: ...
def linear_closest_approach_f32(r1: Sequence[float], v1: Sequence[float], r2: Sequence[float], v2: Sequence[float], dt: float) -> list[float]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `Sequence[float]` | L | Position of the first body. | Exactly three finite numbers. |
| `v1` | `Sequence[float]` | L/t | Velocity of the first body. | Exactly three finite numbers. |
| `r2` | `Sequence[float]` | L | Position of the second body. | Exactly three finite numbers. |
| `v2` | `Sequence[float]` | L/t | Velocity of the second body. | Exactly three finite numbers. |
| `dt` | `float` | t | Time step or time window. | Finite and ≥ 0. |

**Result:** `list[float]`. Unit: t for time; L for distance. Two numbers: the time of the closest pass, and the distance then.

Entry 0 is time. Entry 1 is distance.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

print(nb.linear_closest_approach([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 0.0, 0.0], 4.0))
```

```text
[3.0, 0.0]
```

**Method:** Finds the minimum of the distance on a straight path, within the time window.

### linear_collision_time

**In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

**Call:**

```python-signature
def linear_collision_time(r1: Sequence[float], v1: Sequence[float], r2: Sequence[float], v2: Sequence[float], radius_sum: float, dt: float) -> float | None: ...
def linear_collision_time_f32(r1: Sequence[float], v1: Sequence[float], r2: Sequence[float], v2: Sequence[float], radius_sum: float, dt: float) -> float | None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `Sequence[float]` | L | Position of the first body. | Exactly three finite numbers. |
| `v1` | `Sequence[float]` | L/t | Velocity of the first body. | Exactly three finite numbers. |
| `r2` | `Sequence[float]` | L | Position of the second body. | Exactly three finite numbers. |
| `v2` | `Sequence[float]` | L/t | Velocity of the second body. | Exactly three finite numbers. |
| `radius_sum` | `float` | L | Sum of the body radii. | Finite and ≥ 0. |
| `dt` | `float` | t | Time step or time window. | Finite and ≥ 0. |

**Result:** `float | None`. Unit: t, or None. The time of the first touch, or no value (`None`) when they do not touch within `dt`.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

print(f"{nb.linear_collision_time([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 0.0, 0.0], 0.5, 4.0):.8g}")
```

```text
2.5
```

**Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### merge_pair

**In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

**Call:**

```python-signature
def merge_pair(mu1: float, r1: Sequence[float], v1: Sequence[float], mu2: float, r2: Sequence[float], v2: Sequence[float]) -> tuple[float, list[float], list[float]]: ...
def merge_pair_f32(mu1: float, r1: Sequence[float], v1: Sequence[float], mu2: float, r2: Sequence[float], v2: Sequence[float]) -> tuple[float, list[float], list[float]]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu1` | `float` | L³/t² | First mass times `G`. | Finite and ≥ 0. |
| `r1` | `Sequence[float]` | L | Position of the first body. | Exactly three finite numbers. |
| `v1` | `Sequence[float]` | L/t | Velocity of the first body. | Exactly three finite numbers. |
| `mu2` | `float` | L³/t² | Second mass times `G`. | Finite and ≥ 0. |
| `r2` | `Sequence[float]` | L | Position of the second body. | Exactly three finite numbers. |
| `v2` | `Sequence[float]` | L/t | Velocity of the second body. | Exactly three finite numbers. |

**Result:** `tuple[float, list[float], list[float]]`. Unit: L³/t² for mass times G; L for position; L/t for velocity. Three values: the joined mass times `G`, the new position and the new velocity.

The tuple fields are `mu`, `pos` and `vel`. The last two fields are three-number lists.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The summed mass is zero or not finite. Give a positive total mass within the number range.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(nb.merge_pair(mu[0], pos[0], vel[0], mu[1], pos[1], vel[1]))
```

```text
(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0])
```

**Method:** Takes the mass-weighted average of the positions and of the velocities.

### changeover_weight

**In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

**Call:**

```python-signature
def changeover_weight(r: float, r_crit: float) -> float: ...
def changeover_weight_f32(r: float, r_crit: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `float` | L | Distance between bodies. | Finite and ≥ 0. |
| `r_crit` | `float` | L | Distance where the weight reaches 1. | Finite and > 0. |

**Result:** `float`. Unit: none. One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

print(f"{nb.changeover_weight(0.5, 1.0):.8g}")
```

```text
0.3966875
```

**Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### changeover_weight_derivative

**In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

**Call:**

```python-signature
def changeover_weight_derivative(r: float, r_crit: float) -> float: ...
def changeover_weight_derivative_f32(r: float, r_crit: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `float` | L | Distance between bodies. | Finite and ≥ 0. |
| `r_crit` | `float` | L | Distance where the weight reaches 1. | Finite and > 0. |

**Result:** `float`. Unit: 1/L. One number: the slope, per length unit.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

print(f"{nb.changeover_weight_derivative(0.5, 1.0):.8g}")
```

```text
2.0322105
```

**Method:** Takes the exact slope of the same polynomial.

### mutual_hill_radius

**In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

**Call:**

```python-signature
def mutual_hill_radius(a1: float, a2: float, mu1: float, mu2: float, mu_central: float) -> float: ...
def mutual_hill_radius_f32(a1: float, a2: float, mu1: float, mu2: float, mu_central: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a1` | `float` | L | First orbit size. | Finite and > 0. |
| `a2` | `float` | L | Second orbit size. | Finite and > 0. |
| `mu1` | `float` | L³/t² | First mass times `G`. | Finite and ≥ 0. |
| `mu2` | `float` | L³/t² | Second mass times `G`. | Finite and ≥ 0. |
| `mu_central` | `float` | L³/t² | Central mass times `G`. | Finite and > 0. |

**Result:** `float`. Unit: L. One length.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

print(f"{nb.mutual_hill_radius(1.0, 1.5, 0.001, 0.002, 1.0):.8g}")
```

```text
0.125
```

**Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### min_free_fall_time

**In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

**Call:**

```python-signature
def min_free_fall_time(mu: Masses, pos: Vectors) -> float: ...
def min_free_fall_time_f32(mu: Masses, pos: Vectors) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Vectors` | L | Position of each body. | One three-number row per body. All numbers finite. |

**Result:** `float`. Unit: t. One time. It is 0 when two bodies sit at the same place.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): No pair has positive total mass, or a pair time is not finite. Supply a massive pair and rescale the units.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(nb.min_free_fall_time(mu, pos))
```

```text
1.0
```

**Method:** Takes the smallest pair time over all pairs with mass.

### min_crossing_time

**In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

**Call:**

```python-signature
def min_crossing_time(pos: Vectors, vel: Vectors) -> float: ...
def min_crossing_time_f32(pos: Vectors, vel: Vectors) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pos` | `Vectors` | L | Position of each body. | One three-number row per body. All numbers finite. At least one body. |
| `vel` | `Vectors` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |

**Result:** `float`. Unit: t. One time.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): No pair has a nonzero relative speed, or a time is not finite. Supply a moving pair and rescale the units.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(nb.min_crossing_time(pos, vel))
```

```text
0.8
```

**Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### hill_radius

**In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

**Call:**

```python-signature
def hill_radius(a: float, e: float, mu_body: float, mu_central: float) -> float: ...
def hill_radius_f32(a: float, e: float, mu_body: float, mu_central: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `float` | L | Orbit size or first vector. | Finite and > 0. |
| `e` | `float` | none | Orbit eccentricity. | Finite; 0 ≤ e < 1. |
| `mu_body` | `float` | L³/t² | Body mass times `G`. | Finite and ≥ 0. |
| `mu_central` | `float` | L³/t² | Central mass times `G`. | Finite and > 0. |

**Result:** `float`. Unit: L. One length. It is 0 for a body with no mass.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

print(f"{nb.hill_radius(1.0, 0.1, 0.001, 1.0):.8g}")
```

```text
0.062402515
```

**Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### virial_ratio

**In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

**Call:**

```python-signature
def virial_ratio(mu: Masses, pos: Vectors, vel: Vectors, softening: float) -> float: ...
def virial_ratio_f32(mu: Masses, pos: Vectors, vel: Vectors, softening: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Vectors` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Vectors` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |
| `softening` | `float` | L | Length that limits the pull at short distances. | Finite and ≥ 0. |

**Result:** `float`. Unit: none. One number without unit.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The pull energy is zero, bodies coincide without softening, or the result is not finite. Supply a massive separated pair or positive softening.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(nb.virial_ratio(mu, pos, vel, 0.0))
```

```text
1.5625
```

**Method:** Divides twice the motion energy by the size of the pull energy.

### pair_semi_major_axis

**In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

**Call:**

```python-signature
def pair_semi_major_axis(mu_pair: float, dr: Sequence[float], dv: Sequence[float]) -> float: ...
def pair_semi_major_axis_f32(mu_pair: float, dr: Sequence[float], dv: Sequence[float]) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu_pair` | `float` | L³/t² | Sum of the two masses times `G`. | Finite and > 0. |
| `dr` | `Sequence[float]` | L | Relative position. | Exactly three finite numbers. Not all zero. |
| `dv` | `Sequence[float]` | L/t | Relative velocity. | Exactly three finite numbers. |

**Result:** `float`. Unit: L. One length. It is positive for a bound pair and negative for a free pair.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

print(f"{nb.pair_semi_major_axis(1.0, [1.0, 0.0, 0.0], [0.0, 0.8, 0.0]):.8g}")
```

```text
0.73529412
```

**Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### pair_eccentricity

**In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

**Call:**

```python-signature
def pair_eccentricity(mu_pair: float, dr: Sequence[float], dv: Sequence[float]) -> float: ...
def pair_eccentricity_f32(mu_pair: float, dr: Sequence[float], dv: Sequence[float]) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu_pair` | `float` | L³/t² | Sum of the two masses times `G`. | Finite and > 0. |
| `dr` | `Sequence[float]` | L | Relative position. | Exactly three finite numbers. Not all zero. |
| `dv` | `Sequence[float]` | L/t | Relative velocity. | Exactly three finite numbers. |

**Result:** `float`. Unit: none. One number without unit.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): The result is not finite or cannot be computed for this system. Rescale the units or change the system.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

print(f"{nb.pair_eccentricity(1.0, [1.0, 0.0, 0.0], [0.0, 0.8, 0.0]):.8g}")
```

```text
0.36
```

**Method:** Takes the length of the eccentricity vector of the pair.

### min_pair_period

**In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

**Call:**

```python-signature
def min_pair_period(mu: Masses, pos: Vectors, vel: Vectors) -> float: ...
def min_pair_period_f32(mu: Masses, pos: Vectors, vel: Vectors) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `Masses` | L³/t² | Mass times `G` for each body. | At least one value; finite and ≥ 0. |
| `pos` | `Vectors` | L | Position of each body. | One three-number row per body. All numbers finite. |
| `vel` | `Vectors` | L/t | Velocity of each body. | One three-number row per body. All numbers finite. |

**Result:** `float`. Unit: t. One time.

**Errors:**

- `InvalidInputError` (`ValueError`, `NbodyError`): an input breaks the limits in the table. Correct the named input.
- `ValueError` (`Exception`): a vector has the wrong size, a step count is outside its range, or a correction pair has the wrong size. Use the shapes and counts in the table.
- `NoValueError` (`NbodyError`, `Exception`): No bound pair has positive total mass, or a pair result is not finite. Supply a bound pair and rescale the units.

Other failures and invalid Python object types are described in [Errors](#errors).

**Example:**

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(nb.min_pair_period(mu, pos, vel))
```

```text
21.712647528662416
```

**Method:** Computes the Kepler period of each bound pair and keeps the smallest.

### kick

**In plain words:** Changes each velocity with a fixed acceleration over a time interval.

**Call:**

```python-signature
def kick(vel: Work, acc: Vectors, h: float) -> None: ...
def kick_f32(vel: Work, acc: Vectors, h: float) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vel` | `Work` | L/t | Velocities to update. | One three-number row per body; matching lengths. |
| `acc` | `Vectors` | L/t² | Fixed accelerations. | One three-number row per body; matching lengths. |
| `h` | `float` | t | Signed time interval. | No numeric range check. |

**Result:** `None`; updates `vel` in L/t.

**Errors:**

- `ValueError` (`Exception`): a vector has the wrong size. Supply exactly three numbers per vector.
- `InvalidInputError` (`ValueError`, `NbodyError`): the array lengths differ. Use one row per body in both arrays.

Numeric ranges are unchecked. NaN, infinity and overflow can give nonfinite results without an exception.
See [Errors](#errors) for invalid Python types and unexpected failures.

**Example:**

```python
import pyrmathnbody as nb

vel = [[0.0, 1.0, 0.0]]
nb.kick(vel, [[0.5, 0.0, 0.0]], 0.1)
print(vel)
```

```text
[[0.05, 1.0, 0.0]]
```

**Method:** Uses `vel + h * acc` for each component.

### drift

**In plain words:** Changes each position with a fixed velocity over a time interval.

**Call:**

```python-signature
def drift(pos: Work, vel: Vectors, h: float) -> None: ...
def drift_f32(pos: Work, vel: Vectors, h: float) -> None: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pos` | `Work` | L | Positions to update. | One three-number row per body; matching lengths. |
| `vel` | `Vectors` | L/t | Fixed velocities. | One three-number row per body; matching lengths. |
| `h` | `float` | t | Signed time interval. | No numeric range check. |

**Result:** `None`; updates `pos` in L.

**Errors:**

- `ValueError` (`Exception`): a vector has the wrong size. Supply exactly three numbers per vector.
- `InvalidInputError` (`ValueError`, `NbodyError`): the array lengths differ. Use one row per body in both arrays.

Numeric ranges are unchecked. NaN, infinity and overflow can give nonfinite results without an exception.
See [Errors](#errors) for invalid Python types and unexpected failures.

**Example:**

```python
import pyrmathnbody as nb

pos = [[1.0, 0.0, 0.0]]
nb.drift(pos, [[0.0, 1.0, 0.0]], 0.1)
print(pos)
```

```text
[[1.0, 0.1, 0.0]]
```

**Method:** Uses `pos + h * vel` for each component.

### add

**In plain words:** Adds two three-number vectors, one component at a time.

**Call:**

```python-signature
def add(a: Sequence[float], b: Sequence[float]) -> list[float]: ...
def add_f32(a: Sequence[float], b: Sequence[float]) -> list[float]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[float]` | chosen unit | First vector. | Exactly three numbers. |
| `b` | `Sequence[float]` | same as a | Second vector. | Exactly three numbers. |

**Result:** `list[float]`; three components with the input unit.

**Errors:**

- `ValueError` (`Exception`): a vector has the wrong size. Supply exactly three numbers per vector.

Numeric ranges are unchecked. NaN, infinity and overflow can give nonfinite results without an exception.
See [Errors](#errors) for invalid Python types and unexpected failures.

**Example:**

```python
import pyrmathnbody as nb

print(nb.add([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]))
```

```text
[5.0, 7.0, 9.0]
```

**Method:** Adds corresponding components.

### sub

**In plain words:** Subtracts the second three-number vector from the first.

**Call:**

```python-signature
def sub(a: Sequence[float], b: Sequence[float]) -> list[float]: ...
def sub_f32(a: Sequence[float], b: Sequence[float]) -> list[float]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[float]` | chosen unit | First vector. | Exactly three numbers. |
| `b` | `Sequence[float]` | same as a | Vector to subtract. | Exactly three numbers. |

**Result:** `list[float]`; three components with the input unit.

**Errors:**

- `ValueError` (`Exception`): a vector has the wrong size. Supply exactly three numbers per vector.

Numeric ranges are unchecked. NaN, infinity and overflow can give nonfinite results without an exception.
See [Errors](#errors) for invalid Python types and unexpected failures.

**Example:**

```python
import pyrmathnbody as nb

print(nb.sub([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]))
```

```text
[-3.0, -3.0, -3.0]
```

**Method:** Subtracts corresponding components.

### scale

**In plain words:** Multiplies each component of a three-number vector by one number.

**Call:**

```python-signature
def scale(s: float, a: Sequence[float]) -> list[float]: ...
def scale_f32(s: float, a: Sequence[float]) -> list[float]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `float` | chosen scale unit | Scale factor. | No numeric range check. |
| `a` | `Sequence[float]` | chosen vector unit | Vector to scale. | Exactly three numbers. |

**Result:** `list[float]`; three components with the product of the scale and vector units.

**Errors:**

- `ValueError` (`Exception`): a vector has the wrong size. Supply exactly three numbers per vector.

Numeric ranges are unchecked. NaN, infinity and overflow can give nonfinite results without an exception.
See [Errors](#errors) for invalid Python types and unexpected failures.

**Example:**

```python
import pyrmathnbody as nb

print(nb.scale(2.0, [1.0, 2.0, 3.0]))
```

```text
[2.0, 4.0, 6.0]
```

**Method:** Multiplies each component by `s`.

### dot

**In plain words:** Multiplies corresponding vector components and adds the three products to give one number.

**Call:**

```python-signature
def dot(a: Sequence[float], b: Sequence[float]) -> float: ...
def dot_f32(a: Sequence[float], b: Sequence[float]) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[float]` | chosen unit | First vector. | Exactly three numbers. |
| `b` | `Sequence[float]` | chosen unit | Second vector. | Exactly three numbers. |

**Result:** `float`; the dot product, with the product of the input units.

**Errors:**

- `ValueError` (`Exception`): a vector has the wrong size. Supply exactly three numbers per vector.

Numeric ranges are unchecked. NaN, infinity and overflow can give nonfinite results without an exception.
See [Errors](#errors) for invalid Python types and unexpected failures.

**Example:**

```python
import pyrmathnbody as nb

print(nb.dot([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]))
```

```text
32.0
```

**Method:** Uses `(a[0]*b[0] + a[1]*b[1]) + a[2]*b[2]`.

### cross

**In plain words:** Gives a vector at right angles to two input vectors. Their order sets its direction.

**Call:**

```python-signature
def cross(a: Sequence[float], b: Sequence[float]) -> list[float]: ...
def cross_f32(a: Sequence[float], b: Sequence[float]) -> list[float]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[float]` | chosen unit | First vector. | Exactly three numbers. |
| `b` | `Sequence[float]` | chosen unit | Second vector. | Exactly three numbers. |

**Result:** `list[float]`; three components with the product of the input units.

**Errors:**

- `ValueError` (`Exception`): a vector has the wrong size. Supply exactly three numbers per vector.

Numeric ranges are unchecked. NaN, infinity and overflow can give nonfinite results without an exception.
See [Errors](#errors) for invalid Python types and unexpected failures.

**Example:**

```python
import pyrmathnbody as nb

print(nb.cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]))
```

```text
[0.0, 0.0, 1.0]
```

**Method:** Uses the right-handed cross product.

### norm

**In plain words:** Tells you the length of a three-number vector.

**Call:**

```python-signature
def norm(a: Sequence[float]) -> float: ...
def norm_f32(a: Sequence[float]) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[float]` | chosen unit | Vector to measure. | Exactly three numbers. |

**Result:** `float`; the vector length, with the input unit.

**Errors:**

- `ValueError` (`Exception`): a vector has the wrong size. Supply exactly three numbers per vector.

Numeric ranges are unchecked. NaN, infinity and overflow can give nonfinite results without an exception.
See [Errors](#errors) for invalid Python types and unexpected failures.

**Example:**

```python
import pyrmathnbody as nb

print(nb.norm([3.0, 4.0, 0.0]))
```

```text
5.0
```

**Method:** Takes the square root of the sum of the squared components.

## Errors

A failed numeric call raises a subclass of `NbodyError` (`Exception`).

| Exception | Built-in base | Cause and action |
|---|---|---|
| `InvalidInputError` | `ValueError` | An argument is outside its limits. Correct `name` using `reason`. |
| `NoValueError` | `Exception` | No result exists or a result exceeds the number range. Check the system, units and time step. |
| `NullPointerError` | `Exception` | An internal argument is missing. Report the call on the issues page. |
| `PanicError` | `Exception` | An internal calculation failed. Report the call on the issues page. |
| `UnknownError` | `Exception` | An unexpected failure occurred. Report the call and package version. |
| `LibraryNotFoundError` | `OSError` | Import failed. Reinstall a wheel for your platform. |

A wrong vector size or step count can raise plain `ValueError`.
An object of the wrong Python type can raise `TypeError`.
A conversion outside the integer range can raise `OverflowError`.
Supply numeric values and writable lists with the documented shapes.
Vector helpers do not reject NaN or infinity. They can return NaN or infinity.

Read these attributes on an `NbodyError`:

- `status`: the integer error code.
- `position`: the zero-based argument position in the low-level call, or `None`.
- `name`: the argument name, or an empty string for a calculation error.
- `reason`: the text that explains the failure.
- `detail`: more information about the failure.
  Its `code` is the error code. Its `field` names the failed field.
  Its `reason` repeats the reason. Its `set` flags show which extra values exist.
  Its `expected` and `found` describe lengths. Its `index` identifies an entry.
  Its `expected_value` and `found_value` describe numeric limits.

```python
import pyrmathnbody as nb

try:
    nb.hill_radius(1.0, 1.2, 0.001, 1.0)
except nb.NbodyError as error:
    print("status", error.status)
    print("position", error.position)
    print("name", error.name)
    print("reason", error.reason)
    print("detail code", error.detail.code)
    print("detail field", error.detail.field.decode())
```

```text
status 513
position 1
name e
reason must be finite, at least 0 and below 1
detail code 513
detail field e
```

For build and platform details, read the [Python guide](https://github.com/ricemath/ricemath-nbody/blob/main/docs/python.md).

## Number types

Arguments are Python floats and integers.
Names without a suffix calculate with 64-bit floating-point numbers (`f64`).
Names with `_f32` calculate with 32-bit floating-point numbers (`f32`).
Both return Python floats. The `_f32` form rounds the inputs and the calculations to 32 bits.
It has about 7 significant decimal digits. The default has about 16.
Use the default form unless you need 32-bit results.
Energy, momentum and angular momentum are multiplied by `G`.
The library does not convert units.

## Accuracy

The validation report compares 64-bit and 32-bit results with mpmath calculations at 60 decimal digits.
A separate high-precision calculation checks the reference mathematics.
NumPy and SciPy provide an additional, coarse comparison of paths through time.
The report measures rounding error against the stated operations.
It does not measure long-run energy conservation or speed.

The largest scaled error in the report is 4.607 million rounding units for 64-bit results.
It is 470,700 rounding units for 32-bit results.
Both occur in `triple_jump8` in difficult systems.
One rounding unit is the machine precision times the scale of the reference system.
Machine precision is `2**-52` for 64-bit numbers and `2**-23` for 32-bit numbers.
The scale is a reference size with the same unit as the result.
These are scaled errors, not distances or percentages.
Large position offsets and close pairs can increase the error.
Each case has its own error limit.
Read the [validation report](https://github.com/ricemath/ricemath-nbody/blob/main/docs/validation-report.json) for the measured values.

## Release notes

**Unreleased**

- Plain-language pages explain every function.

**0.1.1 (2026-12-11)**

- First PyPI release of `pyrmathnbody`.
- Uses library version 0.1.1, with fixes to package files and documentation.
- Provides gravity, energy, orbit steps, balance-point calculations and encounter checks.
- Functions support both 64-bit and 32-bit numbers.

Read the [full changelog](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

## Help

Report a problem or ask for help on the [issues page](https://github.com/ricemath/ricemath-nbody/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
