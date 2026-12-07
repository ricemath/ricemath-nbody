# Worker notes: NBODY-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB
Plan: make wasm/js an installable npm package (package.json files/version/publishConfig),
load() with no argument reads the packaged nbody.wasm, add wasm/build-npm.sh, wasm/js/README.md,
.github/workflows/npm.yml (OIDC trusted publish, pinned actions), and wasm/tests/package.mjs
(npm pack, install tarball offline, load(), check a value against fixture_results). Hook the test into tools/gate.sh.
- read package.json, nbody.js, gate.sh wasm step, ci.yml pins; starting edits.
- package.json, build-npm.sh, .gitignore, load() default written; next README, workflow, test
- README, npm.yml, package.mjs written; building and running test
