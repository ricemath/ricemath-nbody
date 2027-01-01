I will inspect the existing uncertainty forms and the 18 number-form entries.
I will resolve each entry with the existing form, a justified reason, or a tested form.
I will add the runtime marks regression test and regenerate the affected lists.
I will run focused checks only; the full gate is reserved for factory validation.
The marks test failed on suzuki4 as expected; the invariant tests failed because five forms were absent. Added analytic sum/mean propagation using caller-owned nominal work slices; next validate values and gradients.
Focused invariant and marks tests pass. Existing forms use included *_u.rs files; followed that convention so fixture-only spec checks remain intact. Added the analytic derivation, function register entries and user tables, keeping footer sections last.
Added coverage for every coordinate derivative, exact f32 values, zero mass, work length errors and nonfinite propagation. The scope audit needed the new form names; regenerated only its document through the existing generator, preserving the plain API snapshot.
The scope-page generator rejected pre-existing *_u functions before reaching the new ones. I am adding its missing form classification and regenerating only the page, without rewriting the compatibility data. Clippy found two test naming/style issues, now corrected.
All focused core tests pass: invariant forms (4), marks (1), existing invariants (6), number forms (5), compatibility (5), README (3), sverif (76), and prior uncertainty forms (9). Generator, bibliography, specs, page, exact-number, lint and ruff checks pass; finishing no_std, doctest and clippy verification.
