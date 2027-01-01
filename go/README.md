# nbody, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/nbody.svg)](https://pkg.go.dev/ricemath.com/nbody)

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nbody/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nbody/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nbody/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nbody/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

The Go package `nbody` has 43 functions. They work with `float32` and `float64`. The package uses the standard library only.

## Install

Install it with `go get ricemath.com/nbody@v0.1.2`. You can also build it from a checkout of this repository.

```sh
git clone https://github.com/ricemath/ricemath-nbody.git
cd ricemath-nbody/go
go test ./...
```

To use the package in your own program, put your program in a folder next to the checkout. Make a Go workspace that holds both modules:

```sh
go work init ./myprogram ./ricemath-nbody/go
```

- Go version: 1.24 or newer.
- No cgo and no other module is needed.
- Platforms: the package builds for linux/amd64, linux/arm64, linux/s390x, darwin/arm64, windows/amd64 and js/wasm.

Import line:

```go
import nbody "ricemath.com/nbody"
```

## Quick start

This program gets a result. It computes the pull on a star and a planet, and then it kicks the velocities.

```go
package main

import (
	"fmt"

	nbody "ricemath.com/nbody"
)

// kepler is a star with one light planet on an orbit.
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

This program shows an error. A system with no body is not valid, so the call gives an `*nbody.InvalidInputError`.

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

The index lists the functions by group. Each name links to its section.

| Group | Functions |
| --- | --- |
| Vector helpers and stages | [`Kick`](#kick), [`Drift`](#drift), [`Add`](#add), [`Sub`](#sub), [`Scale`](#scale), [`Dot`](#dot), [`Cross`](#cross), [`Norm`](#norm) |
| Forces and energy | [`Accelerations`](#accelerations), [`Energy`](#energy) |
| Momentum, balance point and inertia | [`Momentum`](#momentum), [`AngularMomentum`](#angularmomentum), [`CenterOfMass`](#centerofmass), [`ToCenterOfMassFrame`](#tocenterofmassframe), [`MomentOfInertia`](#momentofinertia), [`MomentOfInertiaRate`](#momentofinertiarate), [`InertiaTensor`](#inertiatensor) |
| Moving bodies forward in time | [`LeapfrogKdk`](#leapfrogkdk), [`LeapfrogDkd`](#leapfrogdkd), [`LeapfrogKdkCompensated`](#leapfrogkdkcompensated), [`Yoshida4`](#yoshida4), [`TripleJump6`](#triplejump6), [`TripleJump8`](#triplejump8), [`Suzuki4`](#suzuki4), [`Suzuki6`](#suzuki6) |
| Jacobi coordinates and orbit steps | [`ToJacobi`](#tojacobi), [`FromJacobi`](#fromjacobi), [`KeplerDrift`](#keplerdrift), [`WisdomHolman`](#wisdomholman) |
| Close encounters | [`ClosestPair`](#closestpair), [`LinearClosestApproach`](#linearclosestapproach), [`LinearCollisionTime`](#linearcollisiontime), [`MergePair`](#mergepair), [`ChangeoverWeight`](#changeoverweight), [`ChangeoverWeightDerivative`](#changeoverweightderivative), [`MutualHillRadius`](#mutualhillradius) |
| Time scales and orbit measures | [`MinFreeFallTime`](#minfreefalltime), [`MinCrossingTime`](#mincrossingtime), [`HillRadius`](#hillradius), [`VirialRatio`](#virialratio), [`PairSemiMajorAxis`](#pairsemimajoraxis), [`PairEccentricity`](#paireccentricity), [`MinPairPeriod`](#minpairperiod) |

With no section here (see the Go doc comments): `AccelerationsTreeBH86` with `TreeWork` and `TreeNode` (Barnes-Hut tree), `AccelerationsTiledNHP07` (pair sum in blocks), and the Henon units `HenonUnitsHM86`, `ToHenonHM86` and `UnitSystem`.

`Float` is the type set of `float32` and `float64`. The type of the arguments picks the precision. A slice holds one `[3]T` entry for each body. The caller owns every slice and allocates it before the call. Units are not fixed: use one length unit `L` and one time unit `t` for the whole run. Then `mu = G m` is in `L^3 / t^2`, positions are in `L`, velocities in `L / t` and accelerations in `L / t^2`.

### `Kick`

- **In plain words:** Changes each velocity by the pull on the body over a time `h`. You use it as one half of a leapfrog step.
- **Call:** `func Kick[T Float](vel, acc [][3]T, h T)`. Use it as `nbody.Kick(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, in length per time. | Same length as `acc`. |
| `acc` | slice of `[3]T` (`[][3]T`) | length per time² | The pull on each body, in length per time². | Same length as `vel`. |
| `h` | number (`T`) | time | The time to apply the pull. | Any number. |

- **Result:** Nothing is returned. `vel` holds the new velocities. Go type: `nothing`.
- **Errors:** None. The function does not check its inputs and returns no error.
- **Example:**

```go
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
acc := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
h := 0.5
nbody.Kick(vel, acc, h)
for _, row := range vel {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0 0 0
0 1 0
```

- **Method:** Adds `h` times `acc` to each velocity.

### `Drift`

- **In plain words:** Moves each body by its velocity over a time `h`. You use it as the other half of a leapfrog step.
- **Call:** `func Drift[T Float](pos, vel [][3]T, h T)`. Use it as `nbody.Drift(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, in length. | Same length as `vel`. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, in length per time. | Same length as `pos`. |
| `h` | number (`T`) | time | The time to move. | Any number. |

- **Result:** Nothing is returned. `pos` holds the new positions. Go type: `nothing`.
- **Errors:** None. The function does not check its inputs and returns no error.
- **Example:**

```go
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
h := 0.5
nbody.Drift(pos, vel, h)
for _, row := range pos {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0 0 0
1 0.5 0
```

- **Method:** Adds `h` times `vel` to each position.

### `Add`

- **In plain words:** Adds two vectors, part by part.
- **Call:** `func Add[T Float](a, b [3]T) [3]T`. Use it as `nbody.Add(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | array of 3 numbers (`[3]T`) | any unit | The first vector `[x, y, z]`. | Three numbers. |
| `b` | array of 3 numbers (`[3]T`) | same as `a` | The second vector `[x, y, z]`. | Three numbers. |

- **Result:** A vector `[x, y, z]`, in the unit of the inputs. Go type: `[3]T`.
- **Errors:** None. The function does not check its inputs and returns no error.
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

- **Method:** Adds the parts one by one.

### `Sub`

- **In plain words:** Subtracts the second vector from the first, part by part.
- **Call:** `func Sub[T Float](a, b [3]T) [3]T`. Use it as `nbody.Sub(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | array of 3 numbers (`[3]T`) | any unit | The first vector `[x, y, z]`. | Three numbers. |
| `b` | array of 3 numbers (`[3]T`) | same as `a` | The vector to subtract `[x, y, z]`. | Three numbers. |

- **Result:** A vector `[x, y, z]`, in the unit of the inputs. Go type: `[3]T`.
- **Errors:** None. The function does not check its inputs and returns no error.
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

- **Method:** Subtracts the parts one by one.

### `Scale`

- **In plain words:** Multiplies a vector by one number.
- **Call:** `func Scale[T Float](s T, a [3]T) [3]T`. Use it as `nbody.Scale(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | number (`T`) | any unit | The factor. | Any number. |
| `a` | array of 3 numbers (`[3]T`) | any unit | The vector `[x, y, z]`. | Three numbers. |

- **Result:** A vector `[x, y, z]`, in the product of the two units. Go type: `[3]T`.
- **Errors:** None. The function does not check its inputs and returns no error.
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

- **Method:** Multiplies each part by `s`.

### `Dot`

- **In plain words:** Gives the dot product of two vectors. It is large when the vectors point the same way.
- **Call:** `func Dot[T Float](a, b [3]T) T`. Use it as `nbody.Dot(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | array of 3 numbers (`[3]T`) | any unit | The first vector `[x, y, z]`. | Three numbers. |
| `b` | array of 3 numbers (`[3]T`) | any unit | The second vector `[x, y, z]`. | Three numbers. |

- **Result:** One number, in the product of the two units. Go type: `T`.
- **Errors:** None. The function does not check its inputs and returns no error.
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

- **In plain words:** Gives the cross product of two vectors. The result is at right angles to both.
- **Call:** `func Cross[T Float](a, b [3]T) [3]T`. Use it as `nbody.Cross(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | array of 3 numbers (`[3]T`) | any unit | The first vector `[x, y, z]`. | Three numbers. |
| `b` | array of 3 numbers (`[3]T`) | any unit | The second vector `[x, y, z]`. | Three numbers. |

- **Result:** A vector `[x, y, z]`, in the product of the two units. Go type: `[3]T`.
- **Errors:** None. The function does not check its inputs and returns no error.
- **Example:**

```go
a := [3]float64{1.0, 2.0, 3.0}
b := [3]float64{4.0, 5.0, 6.0}
r := nbody.Cross(a, b)
fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
```

```text
-3 6 -3
```

- **Method:** Uses the usual formula with three products and three differences.

### `Norm`

- **In plain words:** Gives the length of a vector.
- **Call:** `func Norm[T Float](a [3]T) T`. Use it as `nbody.Norm(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | array of 3 numbers (`[3]T`) | any unit | The vector `[x, y, z]`. | Three numbers. |

- **Result:** One number, in the unit of the input. Go type: `T`.
- **Errors:** None. The function does not check its inputs and returns no error.
- **Example:**

```go
a := [3]float64{1.0, 2.0, 3.0}
r := nbody.Norm(a)
fmt.Printf("%.6g\n", r)
```

```text
3.74166
```

- **Method:** Takes the square root of the dot product of the vector with itself.

### `Accelerations`

- **In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.
- **Call:** `func Accelerations[T Float](mu []T, pos [][3]T, softening T, acc [][3]T) error`. Use it as `nbody.Accelerations(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `softening` | number (`T`) | length | A small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `acc` | slice of `[3]T` (`[][3]T`) | length per time² | A work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |

- **Result:** The pull on each body, written into `acc`, in length per time². Go type: `error`.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
softening := 0.0
acc := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
err := nbody.Accelerations(mu, pos, softening, acc)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range acc {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.1 0 0
-1 0 0
```

- **Method:** Adds up the pull of every other body on each body, pair by pair.

### `Energy`

- **In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.
- **Call:** `func Energy[T Float](mu []T, pos, vel [][3]T, softening T) (T, error)`. Use it as `nbody.Energy(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `softening` | number (`T`) | length | A small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |

- **Result:** One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units. Go type: `(T, error)`.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
softening := 0.0
r, err := nbody.Energy(mu, pos, vel, softening)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
-0.05
```

- **Method:** Adds the motion energy of each body to the pull energy of each pair.

### `Momentum`

- **In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.
- **Call:** `func Momentum[T Float](mu []T, vel [][3]T) ([3]T, error)`. Use it as `nbody.Momentum(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³. Go type: `([3]T, error)`.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
r, err := nbody.Momentum(mu, vel)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
```

```text
0 0.1 0
```

- **Method:** Adds the mass times the velocity of every body.

### `AngularMomentum`

- **In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.
- **Call:** `func AngularMomentum[T Float](mu []T, pos, vel [][3]T) ([3]T, error)`. Use it as `nbody.AngularMomentum(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³. Go type: `([3]T, error)`.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
r, err := nbody.AngularMomentum(mu, pos, vel)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
```

```text
0 0 0.1
```

- **Method:** Adds the mass times the cross product of position and velocity of every body.

### `CenterOfMass`

- **In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.
- **Call:** `func CenterOfMass[T Float](mu []T, pos, vel [][3]T) ([2][3]T, error)`. Use it as `nbody.CenterOfMass(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** Two triples: the balance point, then its velocity. Go type: `([2][3]T, error)`.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
r, err := nbody.CenterOfMass(mu, pos, vel)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range r {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.0909091 0 0
0 0.0909091 0
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `ToCenterOfMassFrame`

- **In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.
- **Call:** `func ToCenterOfMassFrame[T Float](mu []T, pos, vel [][3]T) error`. Use it as `nbody.ToCenterOfMassFrame(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |

- **Result:** Nothing is returned. `pos` and `vel` hold the shifted values. Go type: `error`.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
err := nbody.ToCenterOfMassFrame(mu, pos, vel)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range pos {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
for _, row := range vel {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
-0.0909091 0 0
0.909091 0 0
0 -0.0909091 0
0 0.909091 0
```

- **Method:** Subtracts the balance point from each position and its velocity from each velocity.

### `MomentOfInertia`

- **In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.
- **Call:** `func MomentOfInertia[T Float](mu []T, pos [][3]T) (T, error)`. Use it as `nbody.MomentOfInertia(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** One number, in length⁵ per time². Go type: `(T, error)`.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
r, err := nbody.MomentOfInertia(mu, pos)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
0.0909091
```

- **Method:** Adds the mass times the squared distance from the balance point.

### `MomentOfInertiaRate`

- **In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.
- **Call:** `func MomentOfInertiaRate[T Float](mu []T, pos, vel [][3]T) (T, error)`. Use it as `nbody.MomentOfInertiaRate(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** One number, in length⁵ per time³. Go type: `(T, error)`.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
r, err := nbody.MomentOfInertiaRate(mu, pos, vel)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
0
```

- **Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### `InertiaTensor`

- **In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.
- **Call:** `func InertiaTensor[T Float](mu []T, pos [][3]T) ([3][3]T, error)`. Use it as `nbody.InertiaTensor(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** A 3 by 3 table, in length⁵ per time². Go type: `([3][3]T, error)`.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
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
0 0 0
0 0.0909091 0
0 0 0.0909091
```

- **Method:** Builds the table from the offsets of the bodies from the balance point.

### `LeapfrogKdk`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.
- **Call:** `func LeapfrogKdk[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`. Use it as `nbody.LeapfrogKdk(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | slice of `[3]T` (`[][3]T`) | length per time² | A work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | number (`T`) | length | A small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | number (`T`) | time units | The length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | How many steps to take, a whole number from 0 up. | none |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. Go type: `error`.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
acc := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
softening := 0.0
dt := 0.01
steps := uint32(10)
err := nbody.LeapfrogKdk(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range pos {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.00049967 1.64987e-05 0
0.995003 0.099835 0
```

- **Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### `LeapfrogDkd`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.
- **Call:** `func LeapfrogDkd[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`. Use it as `nbody.LeapfrogDkd(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | slice of `[3]T` (`[][3]T`) | length per time² | A work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | number (`T`) | length | A small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | number (`T`) | time units | The length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | How many steps to take, a whole number from 0 up. | none |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. Go type: `error`.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
acc := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
softening := 0.0
dt := 0.01
steps := uint32(10)
err := nbody.LeapfrogDkd(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range pos {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.000499651 1.67477e-05 0
0.995003 0.0998325 0
```

- **Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### `LeapfrogKdkCompensated`

- **In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.
- **Call:** `func LeapfrogKdkCompensated[T Float](mu []T, pos, vel, acc, posC, velC [][3]T, softening, dt T, steps uint32) error`. Use it as `nbody.LeapfrogKdkCompensated(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | slice of `[3]T` (`[][3]T`) | length per time² | A work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | number (`T`) | length | A small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `corr` | slice of `[3]T` (`[][3]T`) | length / length per time | Two work lists of one `[x, y, z]` triple for each body. | They hold the rounding loss. Start them at 0 and keep them between calls. |
| `dt` | number (`T`) | time units | The length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | How many steps to take, a whole number from 0 up. | none |

- **Result:** Nothing is returned. `pos`, `vel` and `corr` hold the new state. Go type: `error`.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. A `corr` list has the wrong length or a value that is not finite. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
acc := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
posC := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
velC := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
softening := 0.0
dt := 0.01
steps := uint32(10)
err := nbody.LeapfrogKdkCompensated(mu, pos, vel, acc, posC, velC, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range pos {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.00049967 1.64987e-05 0
0.995003 0.099835 0
```

- **Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### `Yoshida4`

- **In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.
- **Call:** `func Yoshida4[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`. Use it as `nbody.Yoshida4(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | slice of `[3]T` (`[][3]T`) | length per time² | A work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | number (`T`) | length | A small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | number (`T`) | time units | The length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | How many steps to take, a whole number from 0 up. | none |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. Go type: `error`.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
acc := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
softening := 0.0
dt := 0.01
steps := uint32(10)
err := nbody.Yoshida4(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range pos {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.000499667 1.6665e-05 0
0.995003 0.0998333 0
```

- **Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### `Yoshida6`

- **In plain words:** Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`.
- **Call:** `func Yoshida6[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`. Use it as `nbody.Yoshida6(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | slice of `[3]T` (`[][3]T`) | length per time² | A work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | number (`T`) | length | A small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | number (`T`) | time units | The length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | How many steps to take, a whole number from 0 up. | none |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. Go type: `error`.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
acc := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
softening := 0.0
dt := 0.01
steps := uint32(10)
err := nbody.Yoshida6(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range pos {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.000499667 1.6665e-05 0
0.995003 0.0998334 0
```

- **Method:** Sixth-order seven-stage composition of Yoshida (1990, solution A) of the drift-kick-drift leapfrog.

### `TripleJump6`

- **In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.
- **Call:** `func TripleJump6[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`. Use it as `nbody.TripleJump6(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | slice of `[3]T` (`[][3]T`) | length per time² | A work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | number (`T`) | length | A small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | number (`T`) | time units | The length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | How many steps to take, a whole number from 0 up. | none |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. Go type: `error`.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
acc := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
softening := 0.0
dt := 0.01
steps := uint32(10)
err := nbody.TripleJump6(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range pos {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.000499667 1.6665e-05 0
0.995003 0.0998334 0
```

- **Method:** Sixth-order triple-jump composition built on `yoshida4`.

### `TripleJump8`

- **In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.
- **Call:** `func TripleJump8[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`. Use it as `nbody.TripleJump8(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | slice of `[3]T` (`[][3]T`) | length per time² | A work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | number (`T`) | length | A small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | number (`T`) | time units | The length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | How many steps to take, a whole number from 0 up. | none |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. Go type: `error`.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
acc := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
softening := 0.0
dt := 0.01
steps := uint32(10)
err := nbody.TripleJump8(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range pos {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.000499667 1.6665e-05 0
0.995003 0.0998334 0
```

- **Method:** Eighth-order triple-jump composition built on `TripleJump6`.

### `Suzuki4`

- **In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.
- **Call:** `func Suzuki4[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`. Use it as `nbody.Suzuki4(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | slice of `[3]T` (`[][3]T`) | length per time² | A work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | number (`T`) | length | A small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | number (`T`) | time units | The length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | How many steps to take, a whole number from 0 up. | none |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. Go type: `error`.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
acc := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
softening := 0.0
dt := 0.01
steps := uint32(10)
err := nbody.Suzuki4(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range pos {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.000499667 1.6665e-05 0
0.995003 0.0998334 0
```

- **Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `Suzuki6`

- **In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.
- **Call:** `func Suzuki6[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error`. Use it as `nbody.Suzuki6(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | slice of `[3]T` (`[][3]T`) | length per time² | A work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | number (`T`) | length | A small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | number (`T`) | time units | The length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | How many steps to take, a whole number from 0 up. | none |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. Go type: `error`.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
acc := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
softening := 0.0
dt := 0.01
steps := uint32(10)
err := nbody.Suzuki6(mu, pos, vel, acc, softening, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range pos {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.000499667 1.6665e-05 0
0.995003 0.0998334 0
```

- **Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `ToJacobi`

- **In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.
- **Call:** `func ToJacobi[T Float](mu []T, pos, vel, outPos, outVel [][3]T) error`. Use it as `nbody.ToJacobi(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `outPos` | slice of `[3]T` (`[][3]T`) | length | A work list for the result, one triple for each body. | `outVel`: the same for velocity. |

- **Result:** Nothing is returned. `outPos` and `outVel` hold the new coordinates. Entry 0 is the balance point of the whole system. Go type: `error`.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
outPos := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
outVel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
err := nbody.ToJacobi(mu, pos, vel, outPos, outVel)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range outPos {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
for _, row := range outVel {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.0909091 0 0
1 0 0
0 0.0909091 0
0 1 0
```

- **Method:** Builds each coordinate from the balance point of the earlier bodies.

### `FromJacobi`

- **In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.
- **Call:** `func FromJacobi[T Float](mu []T, pos, vel, outPos, outVel [][3]T) error`. Use it as `nbody.FromJacobi(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The Jacobi positions from `ToJacobi`. | `vel`: the Jacobi velocities. |
| `outPos` | slice of `[3]T` (`[][3]T`) | length | A work list for the result, one triple for each body. | `outVel`: the same for velocity. |

- **Result:** Nothing is returned. `outPos` and `outVel` hold the body coordinates. Go type: `error`.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
outPos := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
outVel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
err := nbody.FromJacobi(mu, pos, vel, outPos, outVel)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range outPos {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
for _, row := range outVel {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
-0.0909091 0 0
0.909091 0 0
0 -0.0909091 0
0 0.909091 0
```

- **Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### `KeplerDrift`

- **In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.
- **Call:** `func KeplerDrift[T Float](gm T, pos, vel [3]T, dt T) ([2][3]T, error)`. Use it as `nbody.KeplerDrift(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gm` | number (`T`) | length³ per time² | The gravity constant times the sum of the two masses. | It is finite and above 0. |
| `pos` | array of 3 numbers (`[3]T`) | length | The start position of one body relative to the other. | It is finite and not all zero. |
| `vel` | array of 3 numbers (`[3]T`) | length per time | The start relative velocity. | It is finite. |
| `dt` | number (`T`) | time units | The time to move on. | It is finite. It may be negative. |

- **Result:** Two triples: the new relative position and the new relative velocity. Go type: `([2][3]T, error)`.
- **Errors:** `gm` is not above 0, or a value is not finite, or `pos` is zero. The solver does not converge in 50 steps, or the result is too big for the type. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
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
for _, row := range r {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.877583 0.479426 0
-0.479426 0.877583 0
```

- **Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### `WisdomHolman`

- **In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.
- **Call:** `func WisdomHolman[T Float](mu []T, pos, vel, acc, jpos, jvel [][3]T, dt T, steps uint32) error`. Use it as `nbody.WisdomHolman(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | slice of `[3]T` (`[][3]T`) | length per time² | A work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `jpos` | slice of `[3]T` (`[][3]T`) | length | Work lists for Jacobi positions and velocities, one triple for each body. | none |
| `jvel` | slice of `[3]T` (`[][3]T`) | length per time | Work lists for Jacobi positions and velocities, one triple for each body. | none |
| `dt` | number (`T`) | time units | The length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `uint32` | count | How many steps to take, a whole number from 0 up. | none |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. Go type: `error`.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
acc := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
jpos := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
jvel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 0.0, 0.0}}
dt := 0.01
steps := uint32(10)
err := nbody.WisdomHolman(mu, pos, vel, acc, jpos, jvel, dt, steps)
if err != nil {
	fmt.Println(err)
	return
}
for _, row := range pos {
	fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
}
```

```text
0.000499667 1.6665e-05 0
0.995003 0.0998334 0
```

- **Method:** Kick-drift-kick splitting: orbit steps by `KeplerDrift`, small pulls between the bodies as kicks.

### `ClosestPair`

- **In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.
- **Call:** `func ClosestPair[T Float](pos [][3]T) (first, second int, distance T, err error)`. Use it as `nbody.ClosestPair(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list holds at least two bodies. |

- **Result:** The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie. Go type: `(first, second int, distance T, err error)`.
- **Errors:** A value is not finite, or there are fewer than two bodies, or the distance is not finite. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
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
- **Call:** `func LinearClosestApproach[T Float](r1, v1, r2, v2 [3]T, dt T) ([2]T, error)`. Use it as `nbody.LinearClosestApproach(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | array of 3 numbers (`[3]T`) | length | The positions of the two bodies. | Each is finite. |
| `r2` | array of 3 numbers (`[3]T`) | length | The positions of the two bodies. | Each is finite. |
| `v1` | array of 3 numbers (`[3]T`) | length per time | Their velocities. | Each is finite. |
| `v2` | array of 3 numbers (`[3]T`) | length per time | Their velocities. | Each is finite. |
| `dt` | number (`T`) | time | The length of time to look at. | It is finite and at least 0. |

- **Result:** Two numbers: the time of the closest pass, and the distance then. Go type: `([2]T, error)`.
- **Errors:** A value is not finite, `dt` is below 0, or the result is not finite. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
r1 := [3]float64{0.0, 0.0, 0.0}
v1 := [3]float64{1.0, 0.0, 0.0}
r2 := [3]float64{3.0, 0.0, 0.0}
v2 := [3]float64{0.0, 0.0, 0.0}
dt := 5.0
r, err := nbody.LinearClosestApproach(r1, v1, r2, v2, dt)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g %.6g\n", r[0], r[1])
```

```text
3 0
```

- **Method:** Finds the minimum of the distance on a straight path, within the time window.

### `LinearCollisionTime`

- **In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.
- **Call:** `func LinearCollisionTime[T Float](r1, v1, r2, v2 [3]T, radiusSum, dt T) (time T, hit bool, err error)`. Use it as `nbody.LinearCollisionTime(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | array of 3 numbers (`[3]T`) | length | The positions of the centres. | Each is finite. |
| `r2` | array of 3 numbers (`[3]T`) | length | The positions of the centres. | Each is finite. |
| `v1` | array of 3 numbers (`[3]T`) | length per time | Their velocities. | Each is finite. |
| `v2` | array of 3 numbers (`[3]T`) | length per time | Their velocities. | Each is finite. |
| `radiusSum` | number (`T`) | length | The sum of the two radii. | It is finite and at least 0. |
| `dt` | number (`T`) | time | The length of time to look at. | It is finite and at least 0. |

- **Result:** The time of the first touch, or `hit` set to `false` when they do not touch within `dt`. Go type: `(time T, hit bool, err error)`.
- **Errors:** A value is not finite, `radiusSum` or `dt` is below 0, or the time is not finite. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
r1 := [3]float64{0.0, 0.0, 0.0}
v1 := [3]float64{1.0, 0.0, 0.0}
r2 := [3]float64{3.0, 0.0, 0.0}
v2 := [3]float64{0.0, 0.0, 0.0}
radiusSum := 1.0
dt := 5.0
time, hit, err := nbody.LinearCollisionTime(r1, v1, r2, v2, radiusSum, dt)
if err != nil {
	fmt.Println(err)
	return
}
if hit {
	fmt.Printf("%.6g\n", time)
} else {
	fmt.Println("none")
}
```

```text
2
```

- **Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### `MergePair`

- **In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.
- **Call:** `func MergePair[T Float](mu1 T, r1, v1 [3]T, mu2 T, r2, v2 [3]T) (mass T, pos, vel [3]T, err error)`. Use it as `nbody.MergePair(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu1` | number (`T`) | length³ per time² | The mass of each body times `G`. | Each is finite and at least 0. At least one is above 0. |
| `mu2` | number (`T`) | length³ per time² | The mass of each body times `G`. | Each is finite and at least 0. At least one is above 0. |
| `r1` | array of 3 numbers (`[3]T`) | length | The positions. | Each is finite. |
| `r2` | array of 3 numbers (`[3]T`) | length | The positions. | Each is finite. |
| `v1` | array of 3 numbers (`[3]T`) | length per time | The velocities. | Each is finite. |
| `v2` | array of 3 numbers (`[3]T`) | length per time | The velocities. | Each is finite. |

- **Result:** Three values: the joined mass times `G`, the new position and the new velocity. Go type: `(mass T, pos, vel [3]T, err error)`.
- **Errors:** A value is not finite, a mass is below 0, or both masses are 0. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu1 := 1.0
r1 := [3]float64{0.0, 0.0, 0.0}
v1 := [3]float64{0.0, 0.0, 0.0}
mu2 := 0.1
r2 := [3]float64{1.0, 0.0, 0.0}
v2 := [3]float64{0.0, 1.0, 0.0}
mass, p, v, err := nbody.MergePair(mu1, r1, v1, mu2, r2, v2)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", mass)
fmt.Printf("%.6g %.6g %.6g\n", p[0], p[1], p[2])
fmt.Printf("%.6g %.6g %.6g\n", v[0], v[1], v[2])
```

```text
1.1
0.0909091 0 0
0 0.0909091 0
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `ChangeoverWeight`

- **In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.
- **Call:** `func ChangeoverWeight[T Float](r, rCrit T) (T, error)`. Use it as `nbody.ChangeoverWeight(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | number (`T`) | length | The distance between the bodies. | It is finite and at least 0. |
| `rCrit` | number (`T`) | length | The distance where the weight reaches 1. | It is finite and above 0. |

- **Result:** One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `rCrit`. Go type: `(T, error)`.
- **Errors:** A value is not finite, `r` is below 0, or `rCrit` is not above 0. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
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
- **Call:** `func ChangeoverWeightDerivative[T Float](r, rCrit T) (T, error)`. Use it as `nbody.ChangeoverWeightDerivative(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | number (`T`) | length | The distance between the bodies. | It is finite and at least 0. |
| `rCrit` | number (`T`) | length | The distance where the weight reaches 1. | It is finite and above 0. |

- **Result:** One number: the slope, per length unit. Go type: `(T, error)`.
- **Errors:** A value is not finite, `r` is below 0, `rCrit` is not above 0, or the result is not finite. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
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
- **Call:** `func MutualHillRadius[T Float](a1, a2, mu1, mu2, muCentral T) (T, error)`. Use it as `nbody.MutualHillRadius(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a1` | number (`T`) | length | The orbit sizes (semi-major axes) of the two bodies. | Each is finite and above 0. |
| `a2` | number (`T`) | length | The orbit sizes (semi-major axes) of the two bodies. | Each is finite and above 0. |
| `mu1` | number (`T`) | length³ per time² | The mass of each body times `G`. | Each is finite and at least 0. |
| `mu2` | number (`T`) | length³ per time² | The mass of each body times `G`. | Each is finite and at least 0. |
| `muCentral` | number (`T`) | length³ per time² | The mass of the central body times `G`. | It is finite and above 0. |

- **Result:** One length. Go type: `(T, error)`.
- **Errors:** A value is not finite, an orbit size is not above 0, a mass is below 0, `muCentral` is not above 0, or the result is not finite. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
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

### `MinFreeFallTime`

- **In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.
- **Call:** `func MinFreeFallTime[T Float](mu []T, pos [][3]T) (T, error)`. Use it as `nbody.MinFreeFallTime(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** One time. It is 0 when two bodies sit at the same place. Go type: `(T, error)`.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
r, err := nbody.MinFreeFallTime(mu, pos)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
0.953463
```

- **Method:** Takes the smallest pair time over all pairs with mass.

### `MinCrossingTime`

- **In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.
- **Call:** `func MinCrossingTime[T Float](pos, vel [][3]T) (T, error)`. Use it as `nbody.MinCrossingTime(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list holds at least one body. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `pos`. |

- **Result:** One time. Go type: `(T, error)`.
- **Errors:** A list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
r, err := nbody.MinCrossingTime(pos, vel)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
1
```

- **Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### `HillRadius`

- **In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.
- **Call:** `func HillRadius[T Float](a, e, muBody, muCentral T) (T, error)`. Use it as `nbody.HillRadius(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | number (`T`) | length | The orbit size (semi-major axis). | It is finite and above 0. |
| `e` | number (`T`) | none (a plain number) | The orbit shape (eccentricity). | It is finite, at least 0 and below 1. |
| `muBody` | number (`T`) | length³ per time² | The body mass times `G`. | It is finite and at least 0. |
| `muCentral` | number (`T`) | length³ per time² | The central mass times `G`. | It is finite and above 0. |

- **Result:** One length. It is 0 for a body with no mass. Go type: `(T, error)`.
- **Errors:** A value is not finite, or one is outside its range. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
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
- **Call:** `func VirialRatio[T Float](mu []T, pos, vel [][3]T, softening T) (T, error)`. Use it as `nbody.VirialRatio(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `softening` | number (`T`) | length | A small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |

- **Result:** One number without unit. Go type: `(T, error)`.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and `softening` is 0, or the pull energy is not above 0. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
softening := 0.0
r, err := nbody.VirialRatio(mu, pos, vel, softening)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
1
```

- **Method:** Divides twice the motion energy by the size of the pull energy.

### `PairSemiMajorAxis`

- **In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.
- **Call:** `func PairSemiMajorAxis[T Float](muPair T, dr, dv [3]T) (T, error)`. Use it as `nbody.PairSemiMajorAxis(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `muPair` | number (`T`) | length³ per time² | The gravity constant times the sum of the two masses. | It is finite and above 0. |
| `dr` | array of 3 numbers (`[3]T`) | length | The relative position of the two bodies. | It is finite and not all zero. |
| `dv` | array of 3 numbers (`[3]T`) | length per time | The relative velocity. | It is finite. |

- **Result:** One length. It is positive for a bound pair and negative for a free pair. Go type: `(T, error)`.
- **Errors:** A value is not finite, `muPair` is not above 0, or `dr` is zero. The result is not finite. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
muPair := 1.1
dr := [3]float64{1.0, 0.0, 0.0}
dv := [3]float64{0.0, 1.0, 0.0}
r, err := nbody.PairSemiMajorAxis(muPair, dr, dv)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
0.916667
```

- **Method:** Uses the energy of the pair: one over two over r minus speed squared over `muPair`.

### `PairEccentricity`

- **In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.
- **Call:** `func PairEccentricity[T Float](muPair T, dr, dv [3]T) (T, error)`. Use it as `nbody.PairEccentricity(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `muPair` | number (`T`) | length³ per time² | The gravity constant times the sum of the two masses. | It is finite and above 0. |
| `dr` | array of 3 numbers (`[3]T`) | length | The relative position of the two bodies. | It is finite and not all zero. |
| `dv` | array of 3 numbers (`[3]T`) | length per time | The relative velocity. | It is finite. |

- **Result:** One number without unit. Go type: `(T, error)`.
- **Errors:** A value is not finite, `muPair` is not above 0, or `dr` is zero. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
muPair := 1.1
dr := [3]float64{1.0, 0.0, 0.0}
dv := [3]float64{0.0, 1.0, 0.0}
r, err := nbody.PairEccentricity(muPair, dr, dv)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
0.0909091
```

- **Method:** Takes the length of the eccentricity vector of the pair.

### `MinPairPeriod`

- **In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.
- **Call:** `func MinPairPeriod[T Float](mu []T, pos, vel [][3]T) (T, error)`. Use it as `nbody.MinPairPeriod(...)`. `T` is `float32` or `float64`: the type of the arguments picks the precision, and there is no separate single precision name.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | slice of numbers (`[]T`) | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | slice of `[3]T` (`[][3]T`) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | slice of `[3]T` (`[][3]T`) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** One time. Go type: `(T, error)`.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass. The call gives `*nbody.InvalidInputError` when an input is wrong. Correct the input that its `Name` field gives. It gives `*nbody.NoValueError` when the inputs are valid but no finite result exists. Change the values. Test with `errors.Is(err, nbody.ErrInvalidInput)` or `errors.Is(err, nbody.ErrNoValue)`, and read the fields with `errors.As`.
- **Example:**

```go
mu := []float64{1.0, 0.1}
pos := [][3]float64{{0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}}
vel := [][3]float64{{0.0, 0.0, 0.0}, {0.0, 1.0, 0.0}}
r, err := nbody.MinPairPeriod(mu, pos, vel)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g\n", r)
```

```text
5.25776
```

- **Method:** Computes the Kepler period of each bound pair and keeps the smallest.

## Numbers with an uncertainty

Plain calls do not change. A function with the ending `U` takes one `Measured` (value, `StdDev`) for each input, in the order of the plain function, and returns an `Uncertain`:

```go
plain, err := nbody.HillRadius(1.0, 0.1, 1e-3, 1.0)
u, err := nbody.HillRadiusU(nbody.Measured[float64]{Value: 1.0, StdDev: 0.01},
	nbody.Measured[float64]{Value: 0.1, StdDev: 0.01}, nbody.Exact(1e-3), nbody.Exact(1.0))
```

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

## Errors

The package has two sentinels, `ErrInvalidInput` and `ErrNoValue`, and two types, `*InvalidInputError` (fields `Name`, `Reason`) and `*NoValueError` (field `Reason`).

- Use `errors.Is(err, nbody.ErrInvalidInput)` to test for a wrong input. Use `errors.As` to read the fields `Name` and `Reason`.
- Use `errors.Is(err, nbody.ErrNoValue)` to test for valid inputs that give no finite result.
- The texts are `invalid input <name>: <reason>` and `no value: <reason>`.
- After an error, a slice that the function writes into can hold a part-way result.

The second program of the quick start shows both tests.

## Number types

- Every function takes `float32` or `float64`, and types with those underlying types. All the slices and arguments of one call have the same type.
- `steps` is a `uint32`.
- A vector is `[3]T`. A list of vectors is `[][3]T`.
- Go computes the `float32` results of `math` functions in `float64`. A `float32` result can therefore differ from the Rust result in the last bits.

## Accuracy

The tests compare each result with reference values that high-precision tools made: mpmath at 60 digits, and numpy and scipy in double precision. Each test row accepts an error of `k * eps * scale`: `eps` is the smallest step of the number type, `scale` is the size of the values in that row, and `k` is a factor for that row. The report counts the error in units of `eps * scale`. The largest error in the Rust validation report is 4.607e6 for `triple_jump8` in double precision (`f64`) and 4.707e5 for `triple_jump8` in single precision (`f32`). Both belong to the high-order steps, which can lose digits in sensitive systems. The checks measure agreement with the stated formulas. They do not measure long-run energy conservation or speed. A Go result can differ from the Rust result in the last bits, because the `math` functions of Go are not the libm algorithms. The Go tests hold every result within the tolerance of each row, the same bounds as the Rust tests.

## Forms with uncertainty that are not in this language yet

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

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

- **Go 0.1.2:** The Go module `ricemath.com/nbody` v0.1.2 is on the module proxy. Run `go get ricemath.com/nbody@v0.1.2`. It has all 43 functions, for `float32` and `float64`. New plain-language text for every function.
- **0.1.1 (2026-12-08):** The library version is 0.1.1. The Rust crate `ricemath-nbody` has this version on crates.io. Fixes to the package files and to the documentation. The `Version` constant of the Go package is `0.1.1`.
- **0.1.0 (2026-12-08):** First version of the library, with these functions: `accelerations`, `energy`, `momentum`, `angular_momentum`, `center_of_mass`, `to_center_of_mass_frame`, `leapfrog_kdk`, `leapfrog_dkd`, `yoshida4`, `triple_jump6`, `triple_jump8`, `to_jacobi`, `from_jacobi`, `closest_pair`, `linear_closest_approach`, `min_free_fall_time`, `min_crossing_time`, `hill_radius`, `virial_ratio`, in `f32` and `f64`.

## Help

Report a fault or ask a question on the issues page: https://github.com/ricemath/ricemath-nbody/issues

## Technical notes

Each Go release will be the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [go/CHANGELOG.md](https://github.com/ricemath/ricemath-nbody/blob/main/go/CHANGELOG.md). The package documentation is at https://pkg.go.dev/ricemath.com/nbody and the long guide is [docs/go.md](https://github.com/ricemath/ricemath-nbody/blob/main/docs/go.md).

### Tests

The Go tests replay `tests/fixtures/cases.tsv` and `cases_f32.tsv`. The Go steps of `tools/gate.sh` are:
gofumpt, goimports, go vet, staticcheck, golangci-lint with `go/.golangci.yml`, `go test -race`, and the cross builds
for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x.

### The cgo package

The optional package `ricemath.com/nbody/cgo` (package `nbodycgo`)
returns the Rust results through the C library. Build the static library from the repository root first:

```sh
cargo build --release -p ricemath-nbody-capi
```

Use a C compiler and `CGO_ENABLED=1`. The package links `target/release/libricemath_nbody_capi.a`;
its link flags target hosts with `dl`, `pthread` and `m`. Cross builds with `CGO_ENABLED=0`
build only the package documentation; no cgo functions are available.

The package covers the 19 functions exposed by the C header in both precisions. Its `float64`
functions match the pure Go signatures; append `F32` for `float32`. The package documentation
lists functions that remain available only in pure Go. Arrays belong to the caller, and concurrent
calls need separate mutable arrays. Each call supplies its own error detail record and returns
`*nbody.InvalidInputError` or `*nbody.NoValueError`; other C errors name their status.

The agreement test in `go/cgo/nbodycgo_test.go` checks every row of `cases.tsv` and `cases_f32.tsv`
against the oracle and against pure Go. In one run, all 1477 value rows per precision had equal bits,
and all 161 error rows per precision matched the expected error type and input name.

One benchmark run on an Intel Core i7-11850H, using the first good fixture row of each function:

```sh
cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/
```

| Benchmark | ns/op |
| --- | ---: |
| AccelerationsGo | 1989 |
| AccelerationsCgo | 12730 |
| LeapfrogKdkGo | 20149 |
| LeapfrogKdkCgo | 8675 |

These single-iteration measurements include boundary overhead and array restoration; they are a
smoke comparison, not a stable speed ranking. Choose pure Go by default for portability, the complete
API and a standard-library-only build. Choose cgo when the exact Rust results are required and the
C toolchain and static library are available. Equal bits in these fixtures do not guarantee equal
bits for every pure Go input.

## License

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->


