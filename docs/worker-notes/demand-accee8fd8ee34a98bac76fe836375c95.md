Implement the SIMD part 2 task within the existing batch API.
Read the plan and scalar kernels first; preserve each scalar operation order.
Add feature-gated AVX2 dispatch, parity tests, and the narrow lint policy update.
Run focused tests and the configured project gate; record results here.
The new feature test failed first because simd did not exist. AVX2 parity now passes for the original cases; SIMD clippy passes. Next add edge cases and finish the lint-policy regression checks.
