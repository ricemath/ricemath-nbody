Merge deconflict of tools/gate.sh. Two conflicts: placement of the Swift and PHP package steps.
Kept the head order (Swift before XLL, as the commit "run Swift step before XLL" intends; PHP after Kotlin). Each step appears once.
No markers remain; `bash -n tools/gate.sh` passes. Whole gate not run (too long).
