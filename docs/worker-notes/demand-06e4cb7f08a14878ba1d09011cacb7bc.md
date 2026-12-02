Read PLAN.md and the C boundary implementation before changing code.
Verify the existing head against the requested integrator, Jacobi, and encounter exports.
Add failing Rust coverage first, then implement missing behavior within capi/src/lib.rs.
Run focused C API tests and the declared project gate; preserve the authorized branch.
Confirmed all nine wrappers are absent; existing Fault/finish and pointer checks can be reused without new lint exceptions.
Added all requested tests first; base compile failed for missing exports. Implemented wrappers; correcting typed function tables before focused verification.
Focused C API tests pass: 29 tests, both precisions. Clippy found only missing documentation backticks; fixed before the full gate.
Full gate passed fixture/spec checks, formatting, clippy and lint checks; workspace tests in progress. Verified all 38 exports match the 19 root functions exactly.
Workspace tests and doctests passed; validation report matches. Gate is now checking no_std and documentation; no dependency or lint-baseline changes were needed.
