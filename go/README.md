# nbody

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/nbody.svg)](https://pkg.go.dev/ricemath.com/nbody)

The package `nbody` calculates gravitational N-body quantities for `float32` and `float64`: accelerations, energy, momentum, leapfrog and Kepler steps, encounter tests and time scales. It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/nbody@latest
```

The module needs Go 1.24 or newer. It uses no cgo and no other module.

## Example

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

## Functions

| Name | Purpose |
| --- | --- |
| `Kick`, `Drift` | Change velocities or positions |
| `Add`, `Sub`, `Scale`, `Dot`, `Cross`, `Norm` | Vector operations |
| `Accelerations` | Mutual gravitational accelerations |
| `Energy`, `Momentum`, `AngularMomentum` | Invariants |
| `CenterOfMass`, `ToCenterOfMassFrame` | Center of mass and its frame |
| `MomentOfInertia`, `MomentOfInertiaRate`, `InertiaTensor` | Inertia |
| `Yoshida4`, `TripleJump6`, `TripleJump8`, `Suzuki4`, `Suzuki6` | Composition of steps |
| `ClosestPair`, `LinearClosestApproach`, `LinearCollisionTime`, `MergePair` | Encounters |
| `ChangeoverWeight`, `ChangeoverWeightDerivative`, `MutualHillRadius` | Changeover and Hill radius |
| `ToJacobi`, `FromJacobi`, `KeplerDrift`, `WisdomHolman` | Jacobi coordinates and Kepler steps |
| `LeapfrogKdk`, `LeapfrogDkd`, `LeapfrogKdkCompensated` | Leapfrog integrators |
| `MinFreeFallTime`, `MinCrossingTime`, `HillRadius`, `VirialRatio` | Time scales and ratios |
| `PairSemiMajorAxis`, `PairEccentricity`, `MinPairPeriod` | Pair orbits |
| `Float` | Type set of `float32` and `float64` |

## Errors

The package has two sentinels, `ErrInvalidInput` and `ErrNoValue`, and two types, `*InvalidInputError` (fields `Name`, `Reason`) and `*NoValueError` (field `Reason`). Use `errors.Is` with a sentinel. Use `errors.As` to read the fields. The texts are `invalid input <name>: <reason>` and `no value: <reason>`.

## Accuracy

The Go functions take the steps of the Rust code. A Go result can differ from the Rust result in the last bits, because the `math` functions of Go are not the libm algorithms and Go computes the `float32` ones in `float64`. The Go tests hold every result within the tolerance of each fixture row, the same bounds as the Rust tests.

## Versions

Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/nbody
- https://github.com/ricemath/ricemath-nbody/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
