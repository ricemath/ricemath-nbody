// Package nbodycgo calls the Rust crate ricemath-nbody itself through its C
// library (capi/include/ricemath_nbody.h), so a Go program gets the exact Rust
// results. It needs cgo, a C compiler and the static library
// target/release/libricemath_nbody_capi.a, built with
// "cargo build --release -p ricemath-nbody-capi". With CGO_ENABLED=0 only this
// comment is built.
//
// The float64 functions have the names and argument types of package nbody;
// the float32 functions add the suffix F32. Errors are the types of package
// nbody (*nbody.InvalidInputError, *nbody.NoValueError); other C statuses give
// an error that names the status. Each call is independent and may run
// concurrently with others on separate arrays.
//
// Covered: Accelerations, Energy, Momentum, AngularMomentum, CenterOfMass,
// ToCenterOfMassFrame, MinFreeFallTime, MinCrossingTime, HillRadius,
// VirialRatio, LeapfrogKdk, LeapfrogDkd, Yoshida4, TripleJump6, TripleJump8,
// ToJacobi, FromJacobi, ClosestPair, LinearClosestApproach.
//
// The C library has no function for the other Rust functions (Kick, Drift,
// the vector helpers, MomentOfInertia, MomentOfInertiaRate, InertiaTensor,
// Suzuki4, Suzuki6, LinearCollisionTime, MergePair, ChangeoverWeight,
// ChangeoverWeightDerivative, MutualHillRadius, KeplerDrift, WisdomHolman,
// LeapfrogKdkCompensated, PairSemiMajorAxis, PairEccentricity, MinPairPeriod).
// They stay in the pure Go package nbody only. The pure Go package is the
// default choice.
package nbodycgo
