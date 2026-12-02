Port the four Jacobi functions to Go with Rust-compatible validation and arithmetic.
Write failing replay and property tests first, using the existing Go replay helpers.
Keep implementation changes to go/jacobi.go and go/jacobi_test.go.
Run focused race tests and tools/gate.sh; record results here.
Source and Rust property review complete; writing replay tests before implementation.
