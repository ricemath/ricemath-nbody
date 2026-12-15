import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';

// Given the public specs, when checked, then every function has a user section.
const read = (path) => readFileSync(path, 'utf8');
const doc = read('docs/ada.md');
for (const file of readdirSync('ada/src').filter((name) => name.endsWith('.ads'))) {
  const spec = read(`ada/src/${file}`).split(/^private$/m)[0];
  for (const [, name] of spec.matchAll(/^\s*(?:function|procedure) (\w+)/gm)) {
    const section = doc.split(`### ${name}\n`)[1]?.split('\n### ')[0];
    assert.ok(section, `docs/ada.md: missing ${name}`);
    for (const field of ['Call:', 'Types:', 'Units:', 'Result:', 'Errors:', 'Example:']) {
      assert.ok(section.includes(field), `docs/ada.md: ${name} lacks ${field}`);
    }
  }
}
// Given the listing, when read, then all owner fields and description limits hold.
const manifest = read('ada/alire.toml');
for (const line of [
  'website = "https://ricemath.com/nbody"',
  'authors = ["Kevin J. Rice"]',
  'maintainers = ["Kevin J. Rice <info@ricemath.com>"]',
  'maintainers-logins = ["justanyone"]',
  'licenses = "MIT OR Apache-2.0"',
]) assert.ok(manifest.includes(line), `ada/alire.toml: missing ${line}`);
const description = manifest.match(/^description = "([^"\n]+)"$/m)?.[1];
assert.ok(description && description.length <= 72, 'description: 1..72 characters');
assert.match(manifest, /^tags = \["[a-z-]+"(?:, "[a-z-]+")*\]$/m);
assert.match(manifest, /long-description = '''[\s\S]*gravity[\s\S]*https:\/\/ricemath.com\/nbody[\s\S]*'''/);
console.log('Ada documentation and Alire listing: ok');
