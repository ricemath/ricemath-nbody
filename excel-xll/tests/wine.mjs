// Keep Unix-domain sockets short even when the checkout path is long.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { join, resolve } from 'node:path';

const build = resolve(process.argv[2] ?? 'target/xll');
const runtime = mkdtempSync('/tmp/nbody-xll-');
try {
  // Bare Windows filenames resolve beside the harness, without Unix separators.
  const result = spawnSync('wine', [
    'harness.exe', 'ricemath_nbody.xll', 'fixture_results.tsv', '../../tests/fixtures',
  ], {
    cwd: build,
    env: {
      ...process.env,
      XDG_RUNTIME_DIR: runtime,
      WINEPREFIX: join(build, 'wine'),
      WINEDEBUG: '-all',
      WINEDLLOVERRIDES: 'mscoree,mshtml=',
    },
    stdio: 'inherit',
  });
  if (result.error) throw result.error;
  process.exitCode = result.status ?? 1;
} finally {
  rmSync(runtime, { recursive: true, force: true });
}
