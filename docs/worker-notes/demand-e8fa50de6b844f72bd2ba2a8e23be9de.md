Continue the existing Excel documentation implementation and resolve the retained require-await lint finding.
Inspect the repository rules and the existing example and documentation tests before editing.
Keep changes within the authorized files, preserve acceptance coverage, and run focused tests followed by tools/gate.sh.
Reproduced require-await at docs.test.ts:54 and removed async from the synchronous, explicitly typed callback; the test remains awaited. Found an empty documented output block and will populate it by running the example against the built wasm module.
The focused documentation suite first failed with “docs/excel.md output line 1 differs” for the empty output block. Inserted the actual example stdout; all four focused tests now pass. Full gate is running.
