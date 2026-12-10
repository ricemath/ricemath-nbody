// Package nbodycgo returns Rust results through capi/include/ricemath_nbody.h.
// It needs cgo, a C compiler and target/release/libricemath_nbody_capi.a;
// build that library with "cargo build --release -p ricemath-nbody-capi".
//
// The package is for tests in a clone of this repository. Build the C library
// first ("cargo build --release" of the capi crate, as tools/gate.sh does), then
// run "go test -tags ricemath_capi ./cgo/..." in go/. It does not work from the
// module cache. Without the tag ricemath_capi only this documentation is built.
//
// With CGO_ENABLED=0 only this documentation is built. Pure Go is the default.
// Float64 signatures match nbody; float32 functions add F32. Errors use nbody's
// InvalidInputError and NoValueError types. Concurrent calls need separate arrays.
// Covered: Accelerations, Energy, Momentum, AngularMomentum, CenterOfMass,
// ToCenterOfMassFrame, MinFreeFallTime, MinCrossingTime, HillRadius, VirialRatio,
// LeapfrogKdk, LeapfrogDkd, Yoshida4, TripleJump6, TripleJump8, ToJacobi,
// FromJacobi, ClosestPair and LinearClosestApproach. Pure Go only: Kick, Drift,
// vector helpers, MomentOfInertia, MomentOfInertiaRate, InertiaTensor, Suzuki4,
// Suzuki6, LinearCollisionTime, MergePair, ChangeoverWeight,
// ChangeoverWeightDerivative, MutualHillRadius, KeplerDrift, WisdomHolman,
// LeapfrogKdkCompensated, PairSemiMajorAxis, PairEccentricity and MinPairPeriod.
package nbodycgo
