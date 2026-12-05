// Given the built XLL, when its imports are inspected, then GCC runtime DLLs are absent.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';

const result = spawnSync('x86_64-w64-mingw32-objdump', [
  '-p', 'target/xll/ricemath_nbody.xll',
], { encoding: 'utf8' });
assert.ifError(result.error);
assert.equal(result.status, 0, result.stderr);
assert.match(result.stdout, /DLL Name:/);
assert.doesNotMatch(result.stdout, /DLL Name:\s*(?:libgcc_s[^\s]*|libwinpthread[^\s]*)\.dll/i);
console.log('XLL imports: no external GCC runtime DLLs');
