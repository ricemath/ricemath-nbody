I will resolve the language coverage conflict while preserving both sides' entries.
I will inspect the retained Excel replay failure and update the implementation or its expected coverage as needed.
I will run focused language, coverage, page and generator checks; the full gate is reserved for the factory.
Resolved the coverage conflict by retaining all Ada, Excel, XLL, Go and Perl rows; the coverage and page checks pass. The replay failure is a missing separate-fixture classification for henon_units_hm86.
Added henon_units_hm86 to the existing separate replay set; its tests/data replay remains in missing.test.ts. Building the WebAssembly prerequisite and checking all language generators.
All generator checks passed unchanged, including Kotlin, PHP and Swift. mw-test treats the TypeScript path as a Rust filter and collected zero tests; using Node directly for the Excel tests.
Focused Excel replay passed: 10 tests, including 4313 f64 replay rows and the independent Henon unit reference. All 17 target gap entries are removed with no additions against the declared base.
All 30 Excel tests pass, including the retained failure (test 25); COBOL utility replay passed all 48 rows. Running Fortran and XLL checks for the inherited implementation.
Fortran passed: 3649 checks, 1642 replay rows and 14 uncertainty rows, zero failures. Excel add-in build, page checks, language checks, parts checks and both Wine runner tests passed; XLL cross-build and analysis are running.
XLL strict cross-build and import checks passed; clang-tidy and cppcheck completed successfully. The Wine harness is starting in its task-local prefix; final repository checks are running.
The basics check initially found the missing generated bibliography page; ran the gate bibliography generator before repeating checks.
Final: conflict resolved; all 30 Excel tests, COBOL utility replay, Fortran tests, XLL build/static checks and Wine harness passed (57 UDFs, 4313 replay rows, zero failures). Full gate deliberately deferred to factory per task instruction.
