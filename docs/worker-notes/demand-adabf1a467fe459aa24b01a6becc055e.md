Plan: Ada, Fortran and COBOL wrap the C `_propagate` functions (capi/include/ricemath_nbody_uncertain.h).
In scope per docs/uncertainty-scope.md: hill_radius (Fortran only has it), changeover_weight, its derivative, mutual_hill_radius, henon_units_hm86 (Ada has all but hill_radius).
Ada: Measured overloads in Generic_Real.Encounter and .Units; errors of kind 1/2 come from the plain call, so messages stay the same.
Fortran: type measured + generic interface rm_hill_radius. COBOL: copybook RMUNCERT.cpy + example program.
Tests: each language compares with tests/data/uncertain_reference.tsv.
Done: Ada code+tests build and link; Fortran module+test compile; COBOL test ran with cobc -j (ok); check_pages ok.
Not run here: the Ada run_tests and plain_literals binaries and the Fortran test binary (the sandbox asks for approval to run built binaries); gate.sh not run in full.
Known: ada/tests/check_document.mjs already failed before this change (Hybrid_C99 has no section); the gate does not run it.
