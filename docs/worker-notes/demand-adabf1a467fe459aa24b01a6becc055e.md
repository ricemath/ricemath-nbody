Plan: Ada, Fortran and COBOL wrap the C `_propagate` functions (capi/include/ricemath_nbody_uncertain.h).
In scope per docs/uncertainty-scope.md: hill_radius (Fortran only has it), changeover_weight, its derivative, mutual_hill_radius, henon_units_hm86 (Ada has all but hill_radius).
Ada: Measured overloads in Generic_Real.Encounter and .Units; errors of kind 1/2 come from the plain call, so messages stay the same.
Fortran: type measured + generic interface rm_hill_radius. COBOL: copybook RMUNCERT.cpy + example program.
Tests: each language compares with tests/data/uncertain_reference.tsv.
