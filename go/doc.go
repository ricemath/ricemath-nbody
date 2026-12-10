// Package nbody provides gravitational N-body integration for float32 and float64.
//
// It is a port of the Rust crate ricemath-nbody. It is pure Go and uses the
// standard library only.
//
// Units are neutral: lengths use one unit L, times one unit t, and mu = G m
// uses L^3 / t^2 (zero for a test particle). Energy and momentum quantities
// include a factor G.
//
// # Types
//
// Each function takes float32 or float64 (and types with those underlying
// types) through the type set [Float]. Arrays are caller-owned slices of [3]T.
//
// # Errors
//
// Functions that can fail return an error. The package has two sentinels,
// [ErrInvalidInput] and [ErrNoValue], and two types, [InvalidInputError] and
// [NoValueError]. Use [errors.Is] with a sentinel and [errors.As] to read the
// fields of the type.
//
// # Examples
//
// See the examples in example_test.go, for example [ExampleKick], and the
// document docs/go.md of the repository.
package nbody
