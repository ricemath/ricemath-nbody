# Go library

The Go package `nbody` in `go/` is a pure Go port of every function of the Rust crate.
It is not published.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 to 7 | Vectors, stages, gravity, invariants, composition, encounters, Jacobi coordinates, leapfrog, time scales | done |
| 8 | This document, the checked example, the README line | done |
| 9 | cgo package | done |

## Use

Module path `github.com/ricemath/ricemath-nbody-rust/go`, package `nbody`. It needs Go 1.24 or newer
and the standard library only. It is not published: use it from a clone with a `replace` line in your `go.mod`:

```text
require github.com/ricemath/ricemath-nbody-rust/go v0.0.0
replace github.com/ricemath/ricemath-nbody-rust/go => ../ricemath-nbody-rust/go
```

## API

Each function takes `float32` or `float64` (and types with those underlying types) through the type set `Float`.
Units are neutral: lengths `L`, times `t`, `mu = G m` in `L^3 / t^2`.
Arrays are caller-owned slices of `[3]T`.

| Go name | Rust name |
| --- | --- |
| `kick` | `Kick` |
| `drift` | `Drift` |
| `add` | `Add` |
| `sub` | `Sub` |
| `scale` | `Scale` |
| `dot` | `Dot` |
| `cross` | `Cross` |
| `norm` | `Norm` |
| `accelerations` | `Accelerations` |
| `energy` | `Energy` |
| `momentum` | `Momentum` |
| `angular_momentum` | `AngularMomentum` |
| `center_of_mass` | `CenterOfMass` |
| `to_center_of_mass_frame` | `ToCenterOfMassFrame` |
| `moment_of_inertia` | `MomentOfInertia` |
| `moment_of_inertia_rate` | `MomentOfInertiaRate` |
| `inertia_tensor` | `InertiaTensor` |
| `yoshida4` | `Yoshida4` |
| `triple_jump6` | `TripleJump6` |
| `triple_jump8` | `TripleJump8` |
| `suzuki4` | `Suzuki4` |
| `suzuki6` | `Suzuki6` |
| `closest_pair` | `ClosestPair` |
| `linear_closest_approach` | `LinearClosestApproach` |
| `linear_collision_time` | `LinearCollisionTime` |
| `merge_pair` | `MergePair` |
| `changeover_weight` | `ChangeoverWeight` |
| `changeover_weight_derivative` | `ChangeoverWeightDerivative` |
| `mutual_hill_radius` | `MutualHillRadius` |
| `to_jacobi` | `ToJacobi` |
| `from_jacobi` | `FromJacobi` |
| `kepler_drift` | `KeplerDrift` |
| `wisdom_holman` | `WisdomHolman` |
| `leapfrog_kdk` | `LeapfrogKdk` |
| `leapfrog_dkd` | `LeapfrogDkd` |
| `leapfrog_kdk_compensated` | `LeapfrogKdkCompensated` |
| `min_free_fall_time` | `MinFreeFallTime` |
| `min_crossing_time` | `MinCrossingTime` |
| `hill_radius` | `HillRadius` |
| `virial_ratio` | `VirialRatio` |
| `pair_semi_major_axis` | `PairSemiMajorAxis` |
| `pair_eccentricity` | `PairEccentricity` |
| `min_pair_period` | `MinPairPeriod` |
| `Float` | `Float` (trait) |
| `ErrInvalidInput`, `InvalidInputError` | `Error::InvalidInput` |
| `ErrNoValue`, `NoValueError` | `Error::NoValue` |

## Errors

The package has two sentinels, `ErrInvalidInput` and `ErrNoValue`, and two types, `*InvalidInputError`
(fields `Name`, `Reason`) and `*NoValueError` (field `Reason`). Use `errors.Is` with a sentinel and
`errors.As` to read the fields. The texts are those of the Rust `Display`:
`invalid input <name>: <reason>` and `no value: <reason>`.

```go
err := nbody.Accelerations([]float64{}, [][3]float64{}, 0, [][3]float64{})
var bad *nbody.InvalidInputError
fmt.Println(errors.Is(err, nbody.ErrInvalidInput), errors.Is(err, nbody.ErrNoValue))
if errors.As(err, &bad) {
	fmt.Printf("name %q: %s\n", bad.Name, err)
}
```

## Results and bits

The Go functions take the steps of the Rust code. The transcendental functions of Go's `math` are not the libm
algorithms, and Go computes the `float32` ones in `float64`. A Go result can therefore differ from the Rust result
in the last bits: it is not bit-identical. The Go tests hold every result within the tolerance of each fixture row,
the same bounds as the Rust tests. Products that feed a sum are written `T(x*y) + z`, so no architecture fuses them into an FMA.

## Tests

The Go tests replay `tests/fixtures/cases.tsv` and `cases_f32.tsv`. The Go steps of `tools/gate.sh` are:
gofumpt, goimports, go vet, staticcheck, golangci-lint with `go/.golangci.yml`, `go test -race`, and the cross builds
for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x.

## Example

The code below is checked by `go/docs_test.go` against `go/example_test.go`.

```go
mu, pos, vel := kepler()
acc := make([][3]float64, len(mu))
if err := nbody.Accelerations(mu, pos, 0, acc); err != nil {
	fmt.Println(err)
	return
}
nbody.Kick(vel, acc, 0.5)
fmt.Printf("v1 = %.10g %.10g %.10g\n", vel[1][0], vel[1][1], vel[1][2])
```

<!-- expected output of go/example_test.go -->

```text
v1 = -0.5 1.1 0.05
true false
name "mu": invalid input mu: must hold at least one body
```

## cgo package

The optional package `github.com/ricemath/ricemath-nbody-rust/go/cgo` (package `nbodycgo`)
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
| AccelerationsGo | 2417 |
| AccelerationsCgo | 10899 |
| LeapfrogKdkGo | 19310 |
| LeapfrogKdkCgo | 16529 |

These single-iteration measurements include boundary overhead and array restoration; they are a
smoke comparison, not a stable speed ranking. Choose pure Go by default for portability, the complete
API and a standard-library-only build. Choose cgo when the exact Rust results are required and the
C toolchain and static library are available. Equal bits in these fixtures do not guarantee equal
bits for every pure Go input.
