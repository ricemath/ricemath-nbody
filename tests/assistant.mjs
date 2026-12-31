// Assistant examples, search questions and the installed wheel resource.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import test from 'node:test';

const root = resolve(import.meta.dirname, '..');
const sourceEnv = { ...process.env, PYTHONPATH: resolve(root, 'python') };
const data = JSON.parse(readFileSync(resolve(root, 'docs/assistant/functions.json'), 'utf8'));
const run = (code) => execFileSync('python3', ['-c', code], {
  cwd: root, env: sourceEnv, encoding: 'utf8', timeout: 10000,
});

test('missing entry and false example fail with the function named', () => {
  const output = execFileSync('python3', ['tools/check_assistant.py', 'pyrmathnbody', '--self-test'], {
    cwd: root, env: sourceEnv, encoding: 'utf8', timeout: 10000,
  });
  assert.match(output, /assistant: good, 44 functions, 44 questions/);
});

test('every plain question finds its function in the first three', () => {
  assert.equal(run(`
import json
from pathlib import Path
from tools.check_assistant import search
entries = json.loads(Path('docs/assistant/functions.json').read_text())['functions']
for line in Path('docs/assistant/questions.tsv').read_text().splitlines():
    question, name = line.split('\\t')
    assert name not in question
    assert name in search(entries, question)[:3], question
print('search questions pass')
`).trim(), 'search questions pass');
});

test('examples retain inputs and reproduce stored results on repeated calls', () => {
  assert.equal(run(`
import copy
import json
from pathlib import Path
import pyrmathnbody as nb
from tools.check_assistant import public, run, same
entries = json.loads(Path('docs/assistant/functions.json').read_text())['functions']
functions = public(nb)
for entry in entries:
    before = copy.deepcopy(entry)
    for _ in range(2):
        assert same(run(functions[entry['function']], entry), entry['example']['result']), entry['function']
        assert entry == before, entry['function']
    assert entry['forms'] == [entry['function'] + '_f32']
    assert callable(getattr(nb, entry['forms'][0]))
print('repeatable examples pass')
`).trim(), 'repeatable examples pass');
});

test('installed wheel contains the exact catalog as an importlib resource', () => {
  const python = process.env.RICEMATH_NBODY_ASSISTANT_PYTHON;
  assert.ok(python, 'RICEMATH_NBODY_ASSISTANT_PYTHON must name the installed wheel interpreter');
  const installedEnv = { ...process.env };
  delete installedEnv.PYTHONPATH;
  const output = execFileSync(python, ['-c', `
import json
from importlib.resources import files
from pathlib import Path
import pyrmathnbody as nb
from tools.check_assistant import public, run, same
resource = files('pyrmathnbody').joinpath('assistant.json').read_bytes()
assert resource == Path('docs/assistant/functions.json').read_bytes()
assert 'site-packages' in str(files('pyrmathnbody'))
assert nb.BACKEND.__name__ == 'pyrmathnbody._native_pyo3'
functions = public(nb)
data = json.loads(resource)
assert set(functions) == {e['function'] for e in data['functions']}
for entry in data['functions']:
    assert same(run(functions[entry['function']], entry), entry['example']['result']), entry['function']
print('installed resource and examples pass')
`], { cwd: root, env: installedEnv, encoding: 'utf8', timeout: 10000 });
  assert.equal(output.trim(), 'installed resource and examples pass');
  assert.equal(data.functions.length, 44);
});

test('invalid metadata, empty searches and exported forms are checked', () => {
  assert.equal(run(`
import copy
import json
from pathlib import Path
import pyrmathnbody as nb
from tools.check_assistant import check, public, search
source = json.loads(Path('docs/assistant/functions.json').read_text())
questions = [x.split('\\t') for x in Path('docs/assistant/questions.tsv').read_text().splitlines()]
functions = public(nb)
assert 'import_module' not in functions
assert not any(n.endswith('_f32') for n in functions)
assert search(source['functions'], '') == []
assert search(source['functions'], 'zzz') == []
cases = [
    ('summary', 'x' * 101, 'summary'),
    ('other_names', [], '2 to 8 other names'),
    ('group', 'missing', 'no group'),
    ('inputs', [], 'the inputs are'),
    ('outputs', [], 'each input and output'),
]
for field, value, message in cases:
    data = copy.deepcopy(source)
    data['functions'][0][field] = value
    assert any(message in e for e in check(data, questions, functions)), field
wrong = copy.deepcopy(source)
wrong['functions'].append(wrong['functions'][0])
assert any('not sorted' in e for e in check(wrong, questions, functions))
print('negative cases pass')
`).trim(), 'negative cases pass');
});
