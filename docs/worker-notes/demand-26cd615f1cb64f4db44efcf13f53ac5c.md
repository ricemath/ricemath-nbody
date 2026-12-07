# Worker notes: NBODY-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB
Plan: make wasm/js an installable npm package (package.json files/version/publishConfig),
load() with no argument reads the packaged nbody.wasm, add wasm/build-npm.sh, wasm/js/README.md,
.github/workflows/npm.yml (OIDC trusted publish, pinned actions), and wasm/tests/package.mjs
(npm pack, install tarball offline, load(), check a value against fixture_results). Hook the test into tools/gate.sh.
- read package.json, nbody.js, gate.sh wasm step, ci.yml pins; starting edits.
- package.json, build-npm.sh, .gitignore, load() default written; next README, workflow, test
- README, npm.yml, package.mjs written; building and running test
- 2026-12-07T23:08:44Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-26cd615f1cb64f4db44efcf13f53ac5c.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/nbody.d.ts, wasm/js/nbody.js, wasm/js/package.json, wasm/tests/package.mjs.
- check-types.mjs no longer demands private; docs/wasm.md updated; running gate
- gate started in background; waiting
- 2026-12-07T23:10:57Z launcher: no commit for 60 s; 316 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-26cd615f1cb64f4db44efcf13f53ac5c.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/nbody.d.ts, wasm/js/nbody.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:12:00Z launcher: no commit for 60 s; 379 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-26cd615f1cb64f4db44efcf13f53ac5c.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/nbody.d.ts, wasm/js/nbody.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:13:01Z launcher: no commit for 60 s; 440 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-26cd615f1cb64f4db44efcf13f53ac5c.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/nbody.d.ts, wasm/js/nbody.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:14:03Z launcher: no commit for 61 s; 501 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-26cd615f1cb64f4db44efcf13f53ac5c.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/nbody.d.ts, wasm/js/nbody.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:15:04Z launcher: no commit for 60 s; 562 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-26cd615f1cb64f4db44efcf13f53ac5c.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/nbody.d.ts, wasm/js/nbody.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:16:06Z launcher: no commit for 60 s; 625 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-26cd615f1cb64f4db44efcf13f53ac5c.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/nbody.d.ts, wasm/js/nbody.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
