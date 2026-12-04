I will inspect the two reported C API survivors and the copy_text timeout.
I will add tests only in the authorized test files and document equivalent mutations.
I will verify focused tests and the project gate without changing production behavior.
Located both survivors: zero-length overlap guard and VERSION_LEN arithmetic; inspecting exported callers before writing tests.
Added stage boundary tests and an allocation-length test for the C version; initial mutation run is in progress.
Focused tests are compiling; both reported mutations have specific observable assertions, and no equivalent mutant was found.
All six new tests pass in under 0.01 seconds; C API all-target clippy and workspace formatting checks pass. Full gate and mutation scan are running.
The mutation run reproduced the copy_text division-by-one timeout; the loop has no bound under that mutation. The gate passed prerequisites and reached workspace clippy.
First scan completed: 62 mutants, 1 missed (VERSION_LEN), 55 caught, 5 unviable, 1 timeout. Started the required second scan with all new tests present.
Scope review against the starting head confirms only 14 lines inside cfg(test), the new integration test, mutation report, and required worker notes changed.
Workspace default-feature tests and doctests passed in the gate; no_std checks are compiling. Second mutation scan remains in progress.
Second scan reproduced the same copy_text timeout; workspace default tests and doctests passed, and no_std tests are running without failures.
Final mutation scan: 62 tested, 56 caught, zero missed, five unviable, one documented timeout. Gate stopped at staticcheck due to a read-only cache; rerunning with caches under target.
Required post-mutation gate rerun is in progress with writable Go lint caches; production code remains unchanged.
Post-mutation gate again passed Rust, C and embedded checks; Go checks are using the writable target cache.
Writable-cache Go lint passed with zero issues; race tests and benchmark checks passed. Cross-platform builds are running.
Cross-platform Go builds passed; WebAssembly release build and exported-type checks passed. Remaining language binding checks are running.
Final gate exited 0 and ended GATE GREEN; existing undefined have helper skipped MATLAB tool checks. Both survivors are caught, the unbounded copy_text mutant is documented, and all authorized work is complete.
