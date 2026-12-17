package nbody

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.2"

// Float permits the two floating-point types and types with those underlying types.
type Float interface{ ~float32 | ~float64 }
