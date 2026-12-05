I will inspect the float conversion and the repository plan before changing code.
The task is to clear the truncation lint while preserving conversion bits and public signatures.
I will add a focused regression test, lower only the matching lint baseline, and run the declared gate.
The sole baseline entry is the intentional narrowing cast; added boundary and lint-removal regression tests before implementing an integer round-to-even conversion.
