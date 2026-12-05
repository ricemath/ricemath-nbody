import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import test from 'node:test';

const runner = resolve('excel-xll/tests/wine.mjs');
for (const status of [0, 7]) {
  test(`Given a long checkout, when Wine exits ${status}, then paths are usable and its status survives`, () => {
    const temp = mkdtempSync('/tmp/nbody-xll-test-');
    try {
      const build = join(temp, 'long-checkout-'.repeat(12), 'target', 'xll');
      mkdirSync(build, { recursive: true });
      writeFileSync(join(temp, 'wine'), `#!${process.execPath}\nconsole.log(JSON.stringify({
        cwd: process.cwd(), args: process.argv.slice(2), runtime: process.env.XDG_RUNTIME_DIR,
        prefix: process.env.WINEPREFIX, exists: require('node:fs').existsSync(process.env.XDG_RUNTIME_DIR),
        mode: require('node:fs').statSync(process.env.XDG_RUNTIME_DIR).mode & 0o777,
        debug: process.env.WINEDEBUG, overrides: process.env.WINEDLLOVERRIDES,
      }));\nprocess.exit(${status});\n`, { mode: 0o755 });
      const result = spawnSync(process.execPath, [runner, build], {
        env: { ...process.env, PATH: temp }, encoding: 'utf8', timeout: 5000,
      });
      assert.ifError(result.error);
      assert.equal(result.status, status, result.stderr);
      const observed = JSON.parse(result.stdout);
      assert.equal(observed.cwd, build);
      assert.deepEqual(observed.args, ['harness.exe', 'ricemath_nbody.xll', 'fixture_results.tsv', '../../tests/fixtures']);
      assert.equal(observed.prefix, join(build, 'wine'));
      assert.ok(Buffer.byteLength(join(observed.runtime, 'wayland-0')) + 1 <= 108);
      assert.equal(observed.exists, true);
      assert.equal(observed.mode, 0o700);
      assert.equal(observed.debug, '-all');
      assert.equal(observed.overrides, 'mscoree,mshtml=');
      assert.equal(existsSync(observed.runtime), false);
    } finally {
      rmSync(temp, { recursive: true, force: true });
    }
  });
}
