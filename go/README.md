# nbody, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/nbody.svg)](https://pkg.go.dev/ricemath.com/nbody)

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

The Go package is `nbody`, with the module path `ricemath.com/nbody`. It works with `float32` and `float64`. It is a port of the Rust crate of this repository.

## Install

The Go package has no release today, so `go get` does not work yet. Build it from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-nbody.git
mkdir myapp && cd myapp
go mod init example.com/myapp
go work init . ../ricemath-nbody/go
```

- Go 1.24 or newer is needed. The package uses only the Go standard library and no C compiler, so it runs on each system that Go 1.24 supports.
- The workspace line `go work init` lets your program import the package from the checkout.
- Import line: `import nbody "ricemath.com/nbody"`

## Quick start

This program gets a result. It computes the pull on each body, then changes the speeds with it:

```go
package main

import (
	"fmt"

	nbody "ricemath.com/nbody"
)

// kepler is the system "kepler" of tests/fixtures/systems.tsv.
func kepler() (mu []float64, pos, vel [][3]float64) {
	return []float64{1, 0.001}, [][3]float64{{0, 0, 0}, {1, 0, 0}}, [][3]float64{{0, 0, 0}, {0, 1.1, 0.05}}
}

func main() {
	mu, pos, vel := kepler()
	acc := make([][3]float64, len(mu))
	if err := nbody.Accelerations(mu, pos, 0, acc); err != nil {
		fmt.Println(err)
		return
	}
	nbody.Kick(vel, acc, 0.5)
	fmt.Printf("v1 = %.10g %.10g %.10g\n", vel[1][0], vel[1][1], vel[1][2])
}
```

```text
v1 = -0.5 1.1 0.05
```

This program shows an error. A call with no body gives `ErrInvalidInput`:

```go
package main

import (
	"errors"
	"fmt"

	nbody "ricemath.com/nbody"
)

func main() {
	err := nbody.Accelerations([]float64{}, [][3]float64{}, 0, [][3]float64{})
	var bad *nbody.InvalidInputError
	fmt.Println(errors.Is(err, nbody.ErrInvalidInput), errors.Is(err, nbody.ErrNoValue))
	if errors.As(err, &bad) {
		fmt.Printf("name %q: %s\n", bad.Name, err)
	}
}
```

```text
true false
name "mu": invalid input mu: must hold at least one body
```

## Functions

All 43 functions are listed here. Click a name to go to its section.

| Name | Purpose |
| --- | --- |
| [`Kick`](#kick), [`Drift`](#drift) | Change velocities or positions |
| [`Add`](#add), [`Sub`](#sub), [`Scale`](#scale), [`Dot`](#dot), [`Cross`](#cross), [`Norm`](#norm) | Vector operations |
| [`Accelerations`](#accelerations) | Mutual gravitational accelerations |
| [`Energy`](#energy), [`Momentum`](#momentum), [`AngularMomentum`](#angularmomentum) | Invariants |
| [`CenterOfMass`](#centerofmass), [`ToCenterOfMassFrame`](#tocenterofmassframe) | Center of mass and its frame |
| [`MomentOfInertia`](#momentofinertia), [`MomentOfInertiaRate`](#momentofinertiarate), [`InertiaTensor`](#inertiatensor) | Inertia |
| [`Yoshida4`](#yoshida4), [`TripleJump6`](#triplejump6), [`TripleJump8`](#triplejump8), [`Suzuki4`](#suzuki4), [`Suzuki6`](#suzuki6) | Composition of steps |
| [`ClosestPair`](#closestpair), [`LinearClosestApproach`](#linearclosestapproach), [`LinearCollisionTime`](#linearcollisiontime), [`MergePair`](#mergepair) | Encounters |
| [`ChangeoverWeight`](#changeoverweight), [`ChangeoverWeightDerivative`](#changeoverweightderivative), [`MutualHillRadius`](#mutualhillradius) | Changeover and Hill radius |
| [`ToJacobi`](#tojacobi), [`FromJacobi`](#fromjacobi), [`KeplerDrift`](#keplerdrift), [`WisdomHolman`](#wisdomholman) | Jacobi coordinates and Kepler steps |
| [`LeapfrogKdk`](#leapfrogkdk), [`LeapfrogDkd`](#leapfrogdkd), [`LeapfrogKdkCompensated`](#leapfrogkdkcompensated) | Leapfrog integrators |
| [`MinFreeFallTime`](#minfreefalltime), [`MinCrossingTime`](#mincrossingtime), [`HillRadius`](#hillradius), [`VirialRatio`](#virialratio) | Time scales and ratios |
| [`PairSemiMajorAxis`](#pairsemimajoraxis), [`PairEccentricity`](#paireccentricity), [`MinPairPeriod`](#minpairperiod) | Pair orbits |
| `Float` | Type set of `float32` and `float64` |

Words to know:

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

### `Kick`

- **In plain words:** Changes each velocity by the pull on the body times a time step. It is the first and last part of one leapfrog step.
- **Call:** `func Kick[T Float](vel, acc [][3]T, h T)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vel` | `[][3]T` | length per time unit | The velocity of each body, one `[x, y, z]` triple for each body. | The function changes it. Each part is finite. |
| `acc` | `[][3]T` | length per time² | The pull on each body, one `[x, y, z]` triple for each body. | The list is as long as `vel`. |
| `h` | `T` | time units | The time step to apply. | It may be negative. |

- **Result:** Go type `none`. No value. The function writes the new velocities into `vel`.
- **Errors:** none. The function returns no error.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.Kick[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
acc := [][3]float64{{0.0, -1.0, 0.0}, {-1.0, 0.0, 0.0}, {0.5, 0.5, 0.0}}
h := 0.5
nbody.Kick(vel, acc, h)
for i, row := range vel {
	fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
vel[0] = 0 -0.5 0
vel[1] = -0.5 1 0.05
vel[2] = -0.45 0.25 0
```

- **Method:** Adds `h` times the pull to each velocity.

### `Drift`

- **In plain words:** Moves each body along its present velocity for a time step. It is the middle part of one leapfrog step.
- **Call:** `func Drift[T Float](pos, vel [][3]T, h T)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pos` | `[][3]T` | length units | The position of each body, one `[x, y, z]` triple for each body. | The function changes it. |
| `vel` | `[][3]T` | length per time unit | The velocity of each body, one `[x, y, z]` triple for each body. | The list is as long as `pos`. |
| `h` | `T` | time units | The time step to apply. | It may be negative. |

- **Result:** Go type `none`. No value. The function writes the new positions into `pos`.
- **Errors:** none. The function returns no error.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.Drift[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
h := 0.5
nbody.Drift(pos, vel, h)
for i, row := range pos {
	fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
pos[0] = 0 0 0
pos[1] = 1 0.5 0.025
pos[2] = -0.35 2 0.1
```

- **Method:** Adds `h` times the velocity to each position.

### `Add`

- **In plain words:** Adds two vectors part by part.
- **Call:** `func Add[T Float](a, b [3]T) [3]T`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `[3]T` | length | The first vector `[x, y, z]`. | none |
| `b` | `[3]T` | none | The second vector `[x, y, z]`. | none |

- **Result:** Go type `[3]T`. The sum, one vector `[x, y, z]`.
- **Errors:** none. The function returns no error.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.Add[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
a := [3]float64{1.0, 2.0, 3.0}
b := [3]float64{4.0, 5.0, 6.0}
r := nbody.Add(a, b)
fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
```

```text
5 7 9
```

- **Method:** Adds each part of `a` to the same part of `b`.

### `Sub`

- **In plain words:** Subtracts one vector from another part by part.
- **Call:** `func Sub[T Float](a, b [3]T) [3]T`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `[3]T` | length | The first vector `[x, y, z]`. | none |
| `b` | `[3]T` | none | The vector `[x, y, z]` to subtract. | none |

- **Result:** Go type `[3]T`. The difference `a - b`, one vector `[x, y, z]`.
- **Errors:** none. The function returns no error.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.Sub[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
a := [3]float64{1.0, 2.0, 3.0}
b := [3]float64{4.0, 5.0, 6.0}
r := nbody.Sub(a, b)
fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
```

```text
-3 -3 -3
```

- **Method:** Subtracts each part of `b` from the same part of `a`.

### `Scale`

- **In plain words:** Multiplies a vector by one number.
- **Call:** `func Scale[T Float](s T, a [3]T) [3]T`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | `T` | none | The number to multiply by. | none |
| `a` | `[3]T` | length | The vector `[x, y, z]`. | none |

- **Result:** Go type `[3]T`. The scaled vector, one vector `[x, y, z]`.
- **Errors:** none. The function returns no error.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.Scale[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
s := 2.0
a := [3]float64{1.0, 2.0, 3.0}
r := nbody.Scale(s, a)
fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
```

```text
2 4 6
```

- **Method:** Multiplies each part of `a` by `s`.

### `Dot`

- **In plain words:** Gives the dot product of two vectors: one number that is large when the vectors point the same way.
- **Call:** `func Dot[T Float](a, b [3]T) T`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `[3]T` | length | The first vector `[x, y, z]`. | none |
| `b` | `[3]T` | none | The second vector `[x, y, z]`. | none |

- **Result:** Go type `T`. One number.
- **Errors:** none. The function returns no error.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.Dot[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
a := [3]float64{1.0, 2.0, 3.0}
b := [3]float64{4.0, 5.0, 6.0}
r := nbody.Dot(a, b)
fmt.Printf("%.6g\n", r)
```

```text
32
```

- **Method:** Adds the products of the matching parts.

### `Cross`

- **In plain words:** Gives the cross product of two vectors: a vector at right angles to both.
- **Call:** `func Cross[T Float](a, b [3]T) [3]T`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `[3]T` | length | The first vector `[x, y, z]`. | none |
| `b` | `[3]T` | none | The second vector `[x, y, z]`. | none |

- **Result:** Go type `[3]T`. The cross product, one vector `[x, y, z]`.
- **Errors:** none. The function returns no error.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.Cross[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
a := [3]float64{1.0, 0.0, 0.0}
b := [3]float64{0.0, 1.0, 0.0}
r := nbody.Cross(a, b)
fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
```

```text
0 0 1
```

- **Method:** Uses the standard right-handed cross product formula.

### `Norm`

- **In plain words:** Gives the length of a vector.
- **Call:** `func Norm[T Float](a [3]T) T`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `[3]T` | length | The vector `[x, y, z]`. | none |

- **Result:** Go type `T`. One number: the length of `a`. It is at least 0.
- **Errors:** none. The function returns no error.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.Norm[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
a := [3]float64{3.0, 4.0, 0.0}
r := nbody.Norm(a)
fmt.Printf("%.6g\n", r)
```

```text
5
```

- **Method:** Takes the square root of the dot product of `a` with itself.

### `Accelerations`

- **In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.
- **Call:** `func Accelerations[T Float](mu []T, pos [][3]T, softening T, acc [][3]T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `softening` | `T` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `acc` | `[][3]T` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |

- **Result:** Go type `error`. The pull on each body, written into `acc`, in length per time².
- **Errors:** `Accelerations` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.Accelerations[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
softening := 0.01
acc := make([][3]float64, 3)
err := nbody.Accelerations(mu, pos, softening, acc)
if err != nil {
	fmt.Println(err)
	return
}
for i, row := range acc {
	fmt.Printf("acc[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
acc[0] = 0.00099985 0.000124528 6.2264e-06
acc[1] = -0.999895 8.91724e-05 4.45862e-06
acc[2] = 8.91724e-05 -0.249234 -0.0124617
```

- **Method:** Adds up the pull of every other body on each body, pair by pair.

### `Energy`

- **In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.
- **Call:** `func Energy[T Float](mu []T, pos, vel [][3]T, softening T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `softening` | `T` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |

- **Result:** Go type `(T, error)`. One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units.
- **Errors:** `Energy` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.Energy[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
softening := 0.01
r, err := nbody.Energy(mu, pos, vel, softening)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
-0.000626108
```

- **Method:** Adds the motion energy of each body to the pull energy of each pair.

### `Momentum`

- **In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.
- **Call:** `func Momentum[T Float](mu []T, vel [][3]T) ([3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** Go type `([3]T, error)`. Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³.
- **Errors:** `Momentum` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: Wrong list length, or a value that is not finite or is below its limit. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.Momentum[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
r, err := nbody.Momentum(mu, vel)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
```

```text
-0.00035 0.001 5e-05
```

- **Method:** Adds the mass times the velocity of every body.

### `AngularMomentum`

- **In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.
- **Call:** `func AngularMomentum[T Float](mu []T, pos, vel [][3]T) ([3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** Go type `([3]T, error)`. Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³.
- **Errors:** `AngularMomentum` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: Wrong list length, or a value that is not finite or is below its limit. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.AngularMomentum[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
r, err := nbody.AngularMomentum(mu, pos, vel)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
```

```text
0 -8.5e-05 0.0017
```

- **Method:** Adds the mass times the cross product of position and velocity of every body.

### `CenterOfMass`

- **In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.
- **Call:** `func CenterOfMass[T Float](mu []T, pos, vel [][3]T) ([2][3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** Go type `([2][3]T, error)`. Two triples: the balance point, then its velocity.
- **Errors:** `CenterOfMass` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: Wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.CenterOfMass[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
r, err := nbody.CenterOfMass(mu, pos, vel)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g %.6g %.6g\n", r[0][0], r[0][1], r[0][2])
fmt.Printf("%.6g %.6g %.6g\n", r[1][0], r[1][1], r[1][2])
```

```text
0.000998502 0.000998502 4.99251e-05
-0.000349476 0.000998502 4.99251e-05
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `ToCenterOfMassFrame`

- **In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.
- **Call:** `func ToCenterOfMassFrame[T Float](mu []T, pos, vel [][3]T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |

- **Result:** Go type `error`. Nothing is returned. `pos` and `vel` hold the shifted values.
- **Errors:** `ToCenterOfMassFrame` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.ToCenterOfMassFrame[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
err := nbody.ToCenterOfMassFrame(mu, pos, vel)
if err != nil {
	fmt.Println(err)
	return
}
for i, row := range pos {
	fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
for i, row := range vel {
	fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
pos[0] = -0.000998502 -0.000998502 -4.99251e-05
pos[1] = 0.999001 -0.000998502 -4.99251e-05
pos[2] = -0.000998502 1.999 0.0999501
vel[0] = 0.000349476 -0.000998502 -4.99251e-05
vel[1] = 0.000349476 0.999001 0.0499501
vel[2] = -0.699651 -0.000998502 -4.99251e-05
```

- **Method:** Subtracts the balance point from each position and its velocity from each velocity.

### `MomentOfInertia`

- **In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.
- **Call:** `func MomentOfInertia[T Float](mu []T, pos [][3]T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** Go type `(T, error)`. One number, in length⁵ per time².
- **Errors:** `MomentOfInertia` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.MomentOfInertia[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
r, err := nbody.MomentOfInertia(mu, pos)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
0.003003
```

- **Method:** Adds the mass times the squared distance from the balance point.

### `MomentOfInertiaRate`

- **In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.
- **Call:** `func MomentOfInertiaRate[T Float](mu []T, pos, vel [][3]T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** Go type `(T, error)`. One number, in length⁵ per time³.
- **Errors:** `MomentOfInertiaRate` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.MomentOfInertiaRate[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
r, err := nbody.MomentOfInertiaRate(mu, pos, vel)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
-1.30305e-06
```

- **Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### `InertiaTensor`

- **In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.
- **Call:** `func InertiaTensor[T Float](mu []T, pos [][3]T) ([3][3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** Go type `([3][3]T, error)`. A 3 by 3 table, in length⁵ per time².
- **Errors:** `InertiaTensor` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.InertiaTensor[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
r, err := nbody.InertiaTensor(mu, pos)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range r {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.002004 9.98502e-07 4.99251e-08
9.98502e-07 0.001004 -9.99501e-05
4.99251e-08 -9.99501e-05 0.002998
```

- **Method:** Builds the table from the offsets of the bodies from the balance point.

### `Yoshida4`

- **In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.
- **Call:** `func Yoshida4[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `[][3]T` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `T` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `T` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** Go type `error`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `Yoshida4` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.Yoshida4[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
acc := make([][3]float64, 3)
softening := 0.01
dt := 0.01
steps := uint32(10)
err := nbody.Yoshida4(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for i, row := range pos {
	fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
for i, row := range vel {
	fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
pos[0] = 4.9878e-06 7.89136e-07 3.94568e-08
pos[1] = 0.995005 0.0998339 0.00499169
pos[2] = -0.069985 1.99875 0.0999377
vel[0] = 9.95996e-05 1.74454e-05 8.72269e-07
vel[1] = -0.0998223 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### `TripleJump6`

- **In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.
- **Call:** `func TripleJump6[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `[][3]T` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `T` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `T` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** Go type `error`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `TripleJump6` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.TripleJump6[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
acc := make([][3]float64, 3)
softening := 0.01
dt := 0.01
steps := uint32(10)
err := nbody.TripleJump6(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for i, row := range pos {
	fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
for i, row := range vel {
	fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
pos[0] = 4.9878e-06 7.89136e-07 3.94568e-08
pos[1] = 0.995005 0.0998339 0.00499169
pos[2] = -0.069985 1.99875 0.0999377
vel[0] = 9.95996e-05 1.74454e-05 8.72269e-07
vel[1] = -0.0998223 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Sixth-order triple-jump composition built on `yoshida4`.

### `TripleJump8`

- **In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.
- **Call:** `func TripleJump8[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `[][3]T` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `T` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `T` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** Go type `error`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `TripleJump8` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.TripleJump8[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
acc := make([][3]float64, 3)
softening := 0.01
dt := 0.01
steps := uint32(10)
err := nbody.TripleJump8(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for i, row := range pos {
	fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
for i, row := range vel {
	fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
pos[0] = 4.9878e-06 7.89136e-07 3.94568e-08
pos[1] = 0.995005 0.0998339 0.00499169
pos[2] = -0.069985 1.99875 0.0999377
vel[0] = 9.95996e-05 1.74454e-05 8.72269e-07
vel[1] = -0.0998223 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### `Suzuki4`

- **In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.
- **Call:** `func Suzuki4[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `[][3]T` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `T` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `T` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** Go type `error`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `Suzuki4` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.Suzuki4[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
acc := make([][3]float64, 3)
softening := 0.01
dt := 0.01
steps := uint32(10)
err := nbody.Suzuki4(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for i, row := range pos {
	fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
for i, row := range vel {
	fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
pos[0] = 4.9878e-06 7.89136e-07 3.94568e-08
pos[1] = 0.995005 0.0998339 0.00499169
pos[2] = -0.069985 1.99875 0.0999377
vel[0] = 9.95996e-05 1.74454e-05 8.72269e-07
vel[1] = -0.0998223 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `Suzuki6`

- **In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.
- **Call:** `func Suzuki6[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `[][3]T` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `T` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `T` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** Go type `error`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `Suzuki6` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.Suzuki6[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
acc := make([][3]float64, 3)
softening := 0.01
dt := 0.01
steps := uint32(10)
err := nbody.Suzuki6(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for i, row := range pos {
	fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
for i, row := range vel {
	fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
pos[0] = 4.9878e-06 7.89136e-07 3.94568e-08
pos[1] = 0.995005 0.0998339 0.00499169
pos[2] = -0.069985 1.99875 0.0999377
vel[0] = 9.95996e-05 1.74454e-05 8.72269e-07
vel[1] = -0.0998223 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `ClosestPair`

- **In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.
- **Call:** `func ClosestPair[T Float](pos [][3]T) (first, second int, distance T, err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list holds at least two bodies. |

- **Result:** Go type `(first, second int, distance T, err error)`. The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie.
- **Errors:** `ClosestPair` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A value is not finite, or there are fewer than two bodies, or the distance is not finite. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.ClosestPair[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
i, j, d, err := nbody.ClosestPair(pos)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%d %d %.6g\n", i, j, d)
```

```text
0 1 1
```

- **Method:** Compares the squared distance of every pair.

### `LinearClosestApproach`

- **In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.
- **Call:** `func LinearClosestApproach[T Float](r1, v1, r2, v2 [3]T, dt T) ([2]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `[3]T` | none | the positions of the two bodies. | Each is finite. |
| `r2` | `[3]T` | none | the positions of the two bodies. | Each is finite. |
| `v1` | `[3]T` | none | their velocities. | Each is finite. |
| `v2` | `[3]T` | none | their velocities. | Each is finite. |
| `dt` | `T` | time | the length of time to look at. | It is finite and at least 0. |

- **Result:** Go type `([2]T, error)`. Two numbers: the time of the closest pass, and the distance then.
- **Errors:** `LinearClosestApproach` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A value is not finite, `dt` is below 0, or the result is not finite. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.LinearClosestApproach[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
r1 := [3]float64{0.0, 0.0, 0.0}
v1 := [3]float64{1.0, 0.0, 0.0}
r2 := [3]float64{10.0, 0.5, 0.0}
v2 := [3]float64{-1.0, 0.0, 0.0}
dt := 10.0
r, err := nbody.LinearClosestApproach(r1, v1, r2, v2, dt)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g %.6g\n", r[0], r[1])
```

```text
5 0.5
```

- **Method:** Finds the minimum of the distance on a straight path, within the time window.

### `LinearCollisionTime`

- **In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.
- **Call:** `func LinearCollisionTime[T Float](r1, v1, r2, v2 [3]T, radiusSum, dt T) (time T, hit bool, err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `[3]T` | none | the positions of the centres. | Each is finite. |
| `r2` | `[3]T` | none | the positions of the centres. | Each is finite. |
| `v1` | `[3]T` | none | their velocities. | Each is finite. |
| `v2` | `[3]T` | none | their velocities. | Each is finite. |
| `radiusSum` | `T` | length | the sum of the two radii. | It is finite and at least 0. |
| `dt` | `T` | time | the length of time to look at. | It is finite and at least 0. |

- **Result:** Go type `(time T, hit bool, err error)`. The time of the first touch, or no value (`None`) when they do not touch within `dt`.
- **Errors:** `LinearCollisionTime` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A value is not finite, `radius_sum` or `dt` is below 0, or the time is not finite. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.LinearCollisionTime[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
r1 := [3]float64{0.0, 0.0, 0.0}
v1 := [3]float64{1.0, 0.0, 0.0}
r2 := [3]float64{10.0, 0.5, 0.0}
v2 := [3]float64{-1.0, 0.0, 0.0}
radiusSum := 1.0
dt := 10.0
t, hit, err := nbody.LinearCollisionTime(r1, v1, r2, v2, radiusSum, dt)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g %t\n", t, hit)
```

```text
4.56699 true
```

- **Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### `MergePair`

- **In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.
- **Call:** `func MergePair[T Float](mu1 T, r1, v1 [3]T, mu2 T, r2, v2 [3]T) (mass T, pos, vel [3]T, err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu1` | `T` | none | the mass of each body times `G`. | Each is finite and at least 0. At least one is above 0. |
| `mu2` | `T` | none | the mass of each body times `G`. | Each is finite and at least 0. At least one is above 0. |
| `r1` | `[3]T` | none | the positions. | Each is finite. |
| `r2` | `[3]T` | none | the positions. | Each is finite. |
| `v1` | `[3]T` | none | the velocities. | Each is finite. |
| `v2` | `[3]T` | none | the velocities. | Each is finite. |

- **Result:** Go type `(mass T, pos, vel [3]T, err error)`. Three values: the joined mass times `G`, the new position and the new velocity.
- **Errors:** `MergePair` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A value is not finite, a mass is below 0, or both masses are 0. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.MergePair[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu1 := 1.0
r1 := [3]float64{0.0, 0.0, 0.0}
v1 := [3]float64{1.0, 0.0, 0.0}
mu2 := 0.5
r2 := [3]float64{1.0, 0.0, 0.0}
v2 := [3]float64{0.0, 1.0, 0.0}
m, p, v, err := nbody.MergePair(mu1, r1, v1, mu2, r2, v2)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", m)
fmt.Printf("%.6g %.6g %.6g\n", p[0], p[1], p[2])
fmt.Printf("%.6g %.6g %.6g\n", v[0], v[1], v[2])
```

```text
1.5
0.333333 0 0
0.666667 0.333333 0
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `ChangeoverWeight`

- **In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.
- **Call:** `func ChangeoverWeight[T Float](r, rCrit T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `T` | length | the distance between the bodies. | It is finite and at least 0. |
| `rCrit` | `T` | length | the distance where the weight reaches 1. | It is finite and above 0. |

- **Result:** Go type `(T, error)`. One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`.
- **Errors:** `ChangeoverWeight` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A value is not finite, `r` is below 0, or `r_crit` is not above 0. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.ChangeoverWeight[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
r := 0.5
rCrit := 1.0
r, err := nbody.ChangeoverWeight(r, rCrit)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
0.396687
```

- **Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### `ChangeoverWeightDerivative`

- **In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.
- **Call:** `func ChangeoverWeightDerivative[T Float](r, rCrit T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `T` | length | the distance between the bodies. | It is finite and at least 0. |
| `rCrit` | `T` | length | the distance where the weight reaches 1. | It is finite and above 0. |

- **Result:** Go type `(T, error)`. One number: the slope, per length unit.
- **Errors:** `ChangeoverWeightDerivative` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A value is not finite, `r` is below 0, `r_crit` is not above 0, or the result is not finite. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.ChangeoverWeightDerivative[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
r := 0.5
rCrit := 1.0
r, err := nbody.ChangeoverWeightDerivative(r, rCrit)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
2.03221
```

- **Method:** Takes the exact slope of the same polynomial.

### `MutualHillRadius`

- **In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.
- **Call:** `func MutualHillRadius[T Float](a1, a2, mu1, mu2, muCentral T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a1` | `T` | none | the orbit sizes (semi-major axes) of the two bodies. | Each is finite and above 0. |
| `a2` | `T` | none | the orbit sizes (semi-major axes) of the two bodies. | Each is finite and above 0. |
| `mu1` | `T` | none | the mass of each body times `G`. | Each is finite and at least 0. |
| `mu2` | `T` | none | the mass of each body times `G`. | Each is finite and at least 0. |
| `muCentral` | `T` | none | the mass of the central body times `G`. | It is finite and above 0. |

- **Result:** Go type `(T, error)`. One length.
- **Errors:** `MutualHillRadius` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A value is not finite, an orbit size is not above 0, a mass is below 0, `mu_central` is not above 0, or the result is not finite. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.MutualHillRadius[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
a1 := 1.0
a2 := 1.5
mu1 := 0.001
mu2 := 0.0005
muCentral := 1.0
r, err := nbody.MutualHillRadius(a1, a2, mu1, mu2, muCentral)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
0.0992126
```

- **Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### `ToJacobi`

- **In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.
- **Call:** `func ToJacobi[T Float](mu []T, pos, vel, outPos, outVel [][3]T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `outPos` | `[][3]T` | none | a work list for the result, one triple for each body. | `out_vel`: the same for velocity. |

- **Result:** Go type `error`. Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system.
- **Errors:** `ToJacobi` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.ToJacobi[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
outPos := make([][3]float64, 3)
outVel := make([][3]float64, 3)
err := nbody.ToJacobi(mu, pos, vel, outPos, outVel)
if err != nil {
	fmt.Println(err)
	return
}
for i, row := range outPos {
	fmt.Printf("out_pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
for i, row := range outVel {
	fmt.Printf("out_vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
out_pos[0] = 0.000998502 0.000998502 4.99251e-05
out_pos[1] = 1 0 0
out_pos[2] = -0.000999001 2 0.1
out_vel[0] = -0.000349476 0.000998502 4.99251e-05
out_vel[1] = 0 1 0.05
out_vel[2] = -0.7 -0.000999001 -4.995e-05
```

- **Method:** Builds each coordinate from the balance point of the earlier bodies.

### `FromJacobi`

- **In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.
- **Call:** `func FromJacobi[T Float](mu []T, pos, vel, outPos, outVel [][3]T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | `[][3]T` | none | the Jacobi positions from `to_jacobi`. | `vel`: the Jacobi velocities. |
| `outPos` | `[][3]T` | none | a work list for the result, one triple for each body. | `out_vel`: the same for velocity. |

- **Result:** Go type `error`. Nothing is returned. `out_pos` and `out_vel` hold the body coordinates.
- **Errors:** `FromJacobi` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.FromJacobi[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
outPos := make([][3]float64, 3)
outVel := make([][3]float64, 3)
err := nbody.FromJacobi(mu, pos, vel, outPos, outVel)
if err != nil {
	fmt.Println(err)
	return
}
for i, row := range outPos {
	fmt.Printf("out_pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
for i, row := range outVel {
	fmt.Printf("out_vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
out_pos[0] = -0.000999001 -0.000998502 -4.99251e-05
out_pos[1] = 0.999001 -0.000998502 -4.99251e-05
out_pos[2] = 0 1.999 0.0999501
out_vel[0] = 0.000349476 -0.000999001 -4.995e-05
out_vel[1] = 0.000349476 0.999001 0.04995
out_vel[2] = -0.699651 0 0
```

- **Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### `KeplerDrift`

- **In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.
- **Call:** `func KeplerDrift[T Float](gm T, pos, vel [3]T, dt T) ([2][3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gm` | `T` | length³ per time² | the gravity constant times the sum of the two masses. | It is finite and above 0. |
| `pos` | `[3]T` | none | the start position of one body relative to the other. | It is finite and not all zero. |
| `vel` | `[3]T` | none | the start relative velocity. | It is finite. |
| `dt` | `T` | time units | the time to move on. | It is finite. It may be negative. |

- **Result:** Go type `([2][3]T, error)`. Two triples: the new relative position and the new relative velocity.
- **Errors:** `KeplerDrift` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: `gm` is not above 0, or a value is not finite, or `pos` is zero. The solver does not converge in 50 steps, or the result is too big for the type. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.KeplerDrift[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
gm := 1.0
pos := [3]float64{1.0, 0.0, 0.0}
vel := [3]float64{0.0, 1.0, 0.0}
dt := 0.5
r, err := nbody.KeplerDrift(gm, pos, vel, dt)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g %.6g %.6g\n", r[0][0], r[0][1], r[0][2])
fmt.Printf("%.6g %.6g %.6g\n", r[1][0], r[1][1], r[1][2])
```

```text
0.877583 0.479426 0
-0.479426 0.877583 0
```

- **Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### `WisdomHolman`

- **In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.
- **Call:** `func WisdomHolman[T Float](mu []T, pos, vel, acc, jpos, jvel [][3]T, dt T, steps uint32) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `[][3]T` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `jpos` | `[][3]T` | none | work lists for Jacobi positions and velocities, one triple for each body. | none |
| `jvel` | `[][3]T` | none | work lists for Jacobi positions and velocities, one triple for each body. | none |
| `dt` | `T` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** Go type `error`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `WisdomHolman` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.WisdomHolman[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
acc := make([][3]float64, 3)
jpos := make([][3]float64, 3)
jvel := make([][3]float64, 3)
dt := 0.01
steps := uint32(10)
err := nbody.WisdomHolman(mu, pos, vel, acc, jpos, jvel, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for i, row := range pos {
	fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
for i, row := range vel {
	fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
pos[0] = 4.98855e-06 7.89185e-07 3.94592e-08
pos[1] = 0.995004 0.0998339 0.00499169
pos[2] = -0.069985 1.99875 0.0999377
vel[0] = 9.96146e-05 1.74466e-05 8.7233e-07
vel[1] = -0.0998373 0.995013 0.0497507
vel[2] = -0.699555 -0.0249198 -0.00124599
```

- **Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### `LeapfrogKdk`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.
- **Call:** `func LeapfrogKdk[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `[][3]T` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `T` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `T` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** Go type `error`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `LeapfrogKdk` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.LeapfrogKdk[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
acc := make([][3]float64, 3)
softening := 0.01
dt := 0.01
steps := uint32(10)
err := nbody.LeapfrogKdk(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for i, row := range pos {
	fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
for i, row := range vel {
	fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
pos[0] = 4.98791e-06 7.87475e-07 3.93737e-08
pos[1] = 0.995005 0.0998356 0.00499178
pos[2] = -0.0699851 1.99875 0.0999377
vel[0] = 9.95987e-05 1.74454e-05 8.72271e-07
vel[1] = -0.0998214 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### `LeapfrogDkd`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.
- **Call:** `func LeapfrogDkd[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `[][3]T` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `T` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `T` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** Go type `error`. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `LeapfrogDkd` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.LeapfrogDkd[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
acc := make([][3]float64, 3)
softening := 0.01
dt := 0.01
steps := uint32(10)
err := nbody.LeapfrogDkd(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for i, row := range pos {
	fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
for i, row := range vel {
	fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
pos[0] = 4.98762e-06 7.89961e-07 3.94981e-08
pos[1] = 0.995005 0.0998331 0.00499165
pos[2] = -0.0699849 1.99875 0.0999377
vel[0] = 9.95975e-05 1.74452e-05 8.7226e-07
vel[1] = -0.0998202 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### `LeapfrogKdkCompensated`

- **In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.
- **Call:** `func LeapfrogKdkCompensated[T Float](mu []T, pos, vel, acc, posC, velC [][3]T, softening, dt T, steps uint32) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `[][3]T` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `T` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `posC` | `[][3]T` | none | two work lists of one `[x, y, z]` triple for each body. | They hold the rounding loss. Start them at 0 and keep them between calls. |
| `velC` | `[][3]T` | none | two work lists of one `[x, y, z]` triple for each body. | They hold the rounding loss. Start them at 0 and keep them between calls. |
| `dt` | `T` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** Go type `error`. Nothing is returned. `pos`, `vel` and `corr` hold the new state.
- **Errors:** `LeapfrogKdkCompensated` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. A `corr` list has the wrong length or a value that is not finite. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.LeapfrogKdkCompensated[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
acc := make([][3]float64, 3)
posC := make([][3]float64, 3)
velC := make([][3]float64, 3)
softening := 0.01
dt := 0.01
steps := uint32(10)
err := nbody.LeapfrogKdkCompensated(mu, pos, vel, acc, posC, velC, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for i, row := range pos {
	fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
for i, row := range vel {
	fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
}
```

```text
pos[0] = 4.98791e-06 7.87475e-07 3.93737e-08
pos[1] = 0.995005 0.0998356 0.00499178
pos[2] = -0.0699851 1.99875 0.0999377
vel[0] = 9.95987e-05 1.74454e-05 8.72271e-07
vel[1] = -0.0998214 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### `MinFreeFallTime`

- **In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.
- **Call:** `func MinFreeFallTime[T Float](mu []T, pos [][3]T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** Go type `(T, error)`. One time. It is 0 when two bodies sit at the same place.
- **Errors:** `MinFreeFallTime` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: Wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite. Correct the input that `Name` gives.
  Some of these causes give `*NoValueError` instead. Test it with `errors.Is(err, nbody.ErrNoValue)`. The inputs are valid but no result exists. Change the physical set-up.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.MinFreeFallTime[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
r, err := nbody.MinFreeFallTime(mu, pos)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
0.9995
```

- **Method:** Takes the smallest pair time over all pairs with mass.

### `MinCrossingTime`

- **In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.
- **Call:** `func MinCrossingTime[T Float](pos, vel [][3]T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list holds at least one body. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `pos`. |

- **Result:** Go type `(T, error)`. One time.
- **Errors:** `MinCrossingTime` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference. Correct the input that `Name` gives.
  Some of these causes give `*NoValueError` instead. Test it with `errors.Is(err, nbody.ErrNoValue)`. The inputs are valid but no result exists. Change the physical set-up.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.MinCrossingTime[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
r, err := nbody.MinCrossingTime(pos, vel)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
0.998752
```

- **Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### `HillRadius`

- **In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.
- **Call:** `func HillRadius[T Float](a, e, muBody, muCentral T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `T` | length | the orbit size (semi-major axis). | It is finite and above 0. |
| `e` | `T` | none | the orbit shape (eccentricity). | It is finite, at least 0 and below 1. |
| `muBody` | `T` | none | the body mass times `G`. | It is finite and at least 0. |
| `muCentral` | `T` | none | the central mass times `G`. | It is finite and above 0. |

- **Result:** Go type `(T, error)`. One length. It is 0 for a body with no mass.
- **Errors:** `HillRadius` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A value is not finite, or one is outside its range. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.HillRadius[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
a := 1.0
e := 0.1
muBody := 0.001
muCentral := 1.0
r, err := nbody.HillRadius(a, e, muBody, muCentral)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
0.0624025
```

- **Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### `VirialRatio`

- **In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.
- **Call:** `func VirialRatio[T Float](mu []T, pos, vel [][3]T, softening T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `softening` | `T` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |

- **Result:** Go type `(T, error)`. One number without unit.
- **Errors:** `VirialRatio` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: Wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and `softening` is 0, or the pull energy is not above 0. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.VirialRatio[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
softening := 0.01
r, err := nbody.VirialRatio(mu, pos, vel, softening)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
0.998113
```

- **Method:** Divides twice the motion energy by the size of the pull energy.

### `PairSemiMajorAxis`

- **In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.
- **Call:** `func PairSemiMajorAxis[T Float](muPair T, dr, dv [3]T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `muPair` | `T` | none | the gravity constant times the sum of the two masses. | It is finite and above 0. |
| `dr` | `[3]T` | none | the relative position of the two bodies. | It is finite and not all zero. |
| `dv` | `[3]T` | none | the relative velocity. | It is finite. |

- **Result:** Go type `(T, error)`. One length. It is positive for a bound pair and negative for a free pair.
- **Errors:** `PairSemiMajorAxis` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A value is not finite, `mu_pair` is not above 0, or `dr` is zero. The result is not finite. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.PairSemiMajorAxis[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
muPair := 1.001
dr := [3]float64{1.0, 0.0, 0.0}
dv := [3]float64{0.0, 1.1, 0.05}
r, err := nbody.PairSemiMajorAxis(muPair, dr, dv)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
1.26789
```

- **Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### `PairEccentricity`

- **In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.
- **Call:** `func PairEccentricity[T Float](muPair T, dr, dv [3]T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `muPair` | `T` | none | the gravity constant times the sum of the two masses. | It is finite and above 0. |
| `dr` | `[3]T` | none | the relative position of the two bodies. | It is finite and not all zero. |
| `dv` | `[3]T` | none | the relative velocity. | It is finite. |

- **Result:** Go type `(T, error)`. One number without unit.
- **Errors:** `PairEccentricity` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: A value is not finite, `mu_pair` is not above 0, or `dr` is zero. Correct the input that `Name` gives.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.PairEccentricity[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
muPair := 1.001
dr := [3]float64{1.0, 0.0, 0.0}
dv := [3]float64{0.0, 1.1, 0.05}
r, err := nbody.PairEccentricity(muPair, dr, dv)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
0.211289
```

- **Method:** Takes the length of the eccentricity vector of the pair.

### `MinPairPeriod`

- **In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.
- **Call:** `func MinPairPeriod[T Float](mu []T, pos, vel [][3]T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `[]T` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `[][3]T` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | `[][3]T` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** Go type `(T, error)`. One time.
- **Errors:** `MinPairPeriod` returns `*InvalidInputError` when an input breaks a limit. Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. Cause: Wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass. Correct the input that `Name` gives.
  Some of these causes give `*NoValueError` instead. Test it with `errors.Is(err, nbody.ErrNoValue)`. The inputs are valid but no result exists. Change the physical set-up.
- **Single precision:** pass `float32` values to use single precision, or call `nbody.MinPairPeriod[float32](...)`. Go computes in `float64` and rounds each result to `float32`.
- **Example:**

```go
mu := []float64{1.0, 0.001, 0.0005}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {0.0, 2.0, 0.1}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.05}, {-0.7, 0.0, 0.0}}
r, err := nbody.MinPairPeriod(mu, pos, vel)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
6.29419
```

- **Method:** Computes the Kepler period of each bound pair and keeps the smallest.

## Errors

Each function that can fail returns an `error` as its last result. The package has two sentinel values and two error types:

- `ErrInvalidInput` and `*InvalidInputError`: an input breaks a limit. The type has the fields `Name` (the input) and `Reason`. The text is `invalid input <name>: <reason>`.
- `ErrNoValue` and `*NoValueError`: the inputs are valid, but the result does not exist. The type has the field `Reason`. The text is `no value: <reason>`.

Test an error with `errors.Is(err, nbody.ErrInvalidInput)`. Read the fields with `errors.As(err, &bad)`, where `var bad *nbody.InvalidInputError`. The second program in Quick start shows both.

## Number types

- Each function takes `float32` or `float64` through the type set `Float`. Go finds the type from the arguments, so all float arguments of one call have the same type.
- A vector is `[3]T`. A list of bodies is `[][3]T`. A list of masses is `[]T`. The number of steps is `uint32`.
- Go computes the `float32` functions in `float64` and rounds the result. A Go result can differ from the Rust result in the last bits.
- The library does not convert units. Use one length unit and one time unit. `mu` is the mass times `G`, in length³ per time².

## Accuracy

The results of the library were compared with reference values that were worked out with 60 digits in a separate program. The comparison covers 19 functions in both number types and 3276 test rows in all. Each row allows an error of `k * eps * scale`: `eps` is the smallest step of the number type, `scale` is the size of the result, and `k` is a small factor kept with the row. The largest error seen is 4.607e+06 times `eps * scale`, and every row is inside its limit. This check measures agreement with the stated formulas. It does not measure how well a long run keeps its energy, and it does not measure speed.

The Go tests check each result against the same rows, with the same limits. A Go result can differ from the Rust result in the last bits, because the `math` functions of Go are not the same as the C maths library.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

- **Unreleased**
  - The Go package is in this repository, with every function of the library.
  - New plain-language pages explain every function.
- **0.1.1** (2026-12-08)
  - The Go package ports every function of the library at version 0.1.1. No Go release is made yet, so `go get` does not work.
  - The Rust crate `ricemath-nbody` is on crates.io. The Python package `pyrmathnbody` and the JavaScript package `@ricemath/nbody` have version 0.1.1 (2026-12-11).
  - Fixes to the package files and the documentation.
- **0.1.0** (2026-12-08)
  - First release of the Rust crate. It holds the functions for accelerations, energy, momentum, centre of mass, leapfrog steps, Yoshida and triple-jump steps, Jacobi coordinates, close encounters and time scales.
  - Every function works with `f32` and `f64` numbers.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-nbody/issues).

## Technical notes

- Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no promise of stability.
- The Go package has its own copy of each formula. It does not call the Rust code.
- `go test ./...` in the `go` folder runs the unit tests. It also runs every example block of this page and compares the printed result with the block after it.
- The documents [docs/go.md](https://github.com/ricemath/ricemath-nbody/blob/main/docs/go.md) and [INSTALL.md](https://github.com/ricemath/ricemath-nbody/blob/main/go/INSTALL.md) hold more detail for maintainers.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
