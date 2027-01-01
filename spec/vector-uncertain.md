# Measured vector operations

Implemented forms: add_u, sub_u, dot_u, cross_u, norm_u.

The measured types and independent first-order analytic rule match scale_u.
Each value is the corresponding native plain result, bit for bit. Standard deviations
are in the result units and finite. Invalid nominal inputs, overflow and a norm at
zero with nonzero uncertainty return unavailable. Exact inputs require no slope.
The derivations and domain are in docs/methods/uncertain-rest-3.md.
Tests: tests/uncertain_vector.rs and tests/uncertain_marks_3.rs.
