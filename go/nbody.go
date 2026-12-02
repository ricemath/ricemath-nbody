// Package nbody provides gravitational N-body integration for float32 and float64.
// It ports the Rust crate ricemath-nbody in this repository. Units are neutral:
// lengths use one unit L, times one unit t, and mu = G m uses L^3 / t^2
// (zero for a test particle). Energy and momentum quantities include a factor G.
package nbody

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.0"

// Float permits the two floating-point types and types with those underlying types.
type Float interface{ ~float32 | ~float64 }
