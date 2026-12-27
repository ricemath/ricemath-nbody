// Gate prerequisites fail before builds, using an isolated tool PATH.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, readFileSync, mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_style', 'mh_lint', 'mh_metric',
  'mkoctfile', 'node', 'octave', 'perl', 'perlcritic',
  'perltidy', 'podchecker', 'prove', 'pyright', 'python3', 'R', 'Rscript', 'qemu-aarch64', 'aarch64-linux-gnu-gcc', 'ruff', 'rustup', 'staticcheck', 'tsc',
  'gfortran', 'fpm', 'javac', 'java', 'dotnet',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'aarch64-unknown-linux-gnu'];

function runGate(options = {}) {
  const temp = mkdtempSync(join(tmpdir(), 'nbody-gate-'));
  try {
    const bin = join(temp, 'bin');
    const workflows = join(temp, '.github/workflows');
    mkdirSync(bin);
    mkdirSync(join(temp, 'tools'));
    if (options.workflow !== undefined) {
      mkdirSync(workflows, { recursive: true });
      writeFileSync(join(workflows, 'ci.yml'), options.workflow);
    }
    copyFileSync(join(root, 'tools/gate.sh'), join(temp, 'tools/gate.sh'));
    symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
    for (const tool of tools) {
      if (tool === options.missingTool) continue;
      let body = 'exit 0';
      if (tool === 'cargo') {
        body = `
if [[ "\${ALLOW_COMPONENTS:-}" == 1 && "$2" == --version ]]; then
  if [[ "$1" == "\${MISSING_COMPONENT:-}" ]]; then exit 8; fi
  exit 0
fi
printf 'unexpected cargo invocation\\n' >&2
exit 73`;
      } else if (tool === 'rustup') {
        body = `
[[ "$*" == 'target list --installed' ]] || exit 8
[[ "\${BROKEN_RUSTUP:-}" != 1 ]] || exit 9
printf '%s\\n' ${targets.filter((target) => target !== options.missingTarget).join(' ')}`;
      } else if (tool === 'perl') {
        body = `
case "$1" in
  -MFFI::Platypus) [[ "\${MISSING_MODULE:-}" == FFI::Platypus ]] && exit 8 ;;
  -MTest2::V0) [[ "\${MISSING_MODULE:-}" == Test2::V0 ]] && exit 8 ;;
esac
exit 0`;
      } else if (tool === 'python3' && options.missingModule === 'pytest') {
        body = 'exit 8';
      }
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    return spawnSync('/bin/bash', ['tools/gate.sh'], {
      cwd: temp,
      env: {
        HOME: temp,
        PATH: bin,
        BROKEN_RUSTUP: options.brokenRustup ? '1' : '',
        ALLOW_COMPONENTS: options.allowComponents ? '1' : '',
        MISSING_COMPONENT: options.missingComponent ?? '',
        MISSING_MODULE: options.missingModule ?? '',
      },
      encoding: 'utf8',
      timeout: 5000,
    });
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
}

function assertFailure(result, message) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  assert.doesNotMatch(result.stdout + result.stderr, /unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, () => {
    assertFailure(runGate({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`missing target ${target} fails before cargo`, () => {
    assertFailure(runGate({ missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('rustup listing failure is explicit', () => {
  assertFailure(runGate({ brokenRustup: true }), 'cannot list installed Rust targets');
});
for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest']) {
  test(`missing module ${module} fails before cargo`, () => {
    const language = module === 'pytest' ? 'Python' : 'Perl';
    assertFailure(runGate({ missingModule: module }), `required ${language} module ${module} is missing`);
  });
}
for (const component of ['fmt', 'clippy']) {
  test(`missing ${component} component fails explicitly`, () => {
    const name = component === 'fmt' ? 'rustfmt' : 'clippy';
    assertFailure(runGate({ allowComponents: true, missingComponent: component }),
      `required Rust component ${name} is not installed`);
  });
}
test('unpinned workflow action fails', () => {
  assertFailure(runGate({ allowComponents: true, workflow: 'steps:\n  - uses: actions/checkout@v4\n' }),
    'workflow action must use a full commit hash and tag');
});
for (const [name, workflow] of [
  ['no workflow folder', undefined],
  ['pinned workflow action', 'steps:\n  - uses: actions/checkout@0123456789abcdef0123456789abcdef01234567 # v4\n'],
  ['pinned action subpath', 'steps:\n  - uses: owner/repo/path@0123456789ABCDEF0123456789ABCDEF01234567 # v1\n'],
]) {
  test(`${name} passes workflow check`, () => {
    const result = runGate({ allowComponents: true, workflow });
    assert.ifError(result.error);
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.match(result.stdout, /workflow actions are pinned by full commit hash/);
    assert.match(result.stderr, /unexpected cargo invocation/);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|gate: ERROR:/);
  });
}

test('the complete gate parses as Bash', () => {
  const result = spawnSync('/bin/bash', ['-n', join(root, 'tools/gate.sh')], { encoding: 'utf8' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});
test('only repository-file and optional XLL skip paths remain', () => {
  const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
  const [required, xll] = gate.split('XLL_CC=x86_64-w64-mingw32-gcc');
  assert.ok(xll, 'optional XLL gate steps exist');
  assert.doesNotMatch(required, /\bhave_go\b|\bhave(?:[ \t]+(?:["$]|[a-z])|[ \t]*\(\))|command -v cc|rustup target list.*grep/);
  const skips = gate.split('\n').filter((line) => line.includes('SKIPPED:'));
  assert.deepEqual(skips, [
    'if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"',
    'else echo "SKIPPED: gprbuild is missing"; fi',
    'else echo "SKIPPED: gnatformat is missing"; fi',
    'else echo "SKIPPED: gnatcheck is missing"; fi',
    'else echo "SKIPPED: gnatprove is missing"; fi',
    'else echo "SKIPPED: gprbuild with AUnit is missing"; fi',
    'else echo "SKIPPED: cobc is missing"; fi',
    '  if ! command -v "$XLL_CC" >/dev/null 2>&1; then echo "SKIPPED: XLL requires $XLL_CC"; return 1; fi',
    '  if ! rustup target list --installed | grep -qx "$XLL_TARGET"; then echo "SKIPPED: XLL requires Rust target $XLL_TARGET"; return 1; fi',
    '  else echo "SKIPPED: XLL clang-tidy is missing"; fi',
    '  else echo "SKIPPED: XLL cppcheck is missing"; fi',
    '  else echo "SKIPPED: XLL wine is missing"; fi',
  ]);
  for (const missing of ['compiler', 'target', 'wine']) {
    const block = missing === 'wine'
      ? xll.slice(xll.indexOf('step "XLL: UDF harness under wine"'))
      : 'XLL_CC=x86_64-w64-mingw32-gcc' + xll;
    const setup = `
step() { printf '\n== %s\n' "$*"; }
command() {
  if [[ "$*" == '-v x86_64-w64-mingw32-gcc' ]]; then
    [[ "$MISSING_XLL" != compiler ]]; return
  fi
  if [[ "$*" == '-v wine' ]]; then return 1; fi
  builtin command "$@"
}
rustup() { :; }
xll_ready() { return 0; }
J='-j 2'
XLL_T0=$SECONDS
`;
    const result = spawnSync('/bin/bash', ['-euc', setup + block], {
      cwd: root, env: { ...process.env, MISSING_XLL: missing }, encoding: 'utf8', timeout: 5000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.equal(result.stdout.match(/SKIPPED: XLL/g)?.length, missing === 'wine' ? 1 : 4);
    assert.match(result.stdout, /GATE GREEN\n$/);
  }
});

function runReleaseCheck(change = () => {}) {
  const temp = mkdtempSync(join(tmpdir(), 'nbody-release-'));
  try {
    for (const name of ['CITATION.cff', '.zenodo.json']) {
      copyFileSync(join(root, name), join(temp, name));
    }
    change(temp);
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const marker = 'step "release files: CITATION.cff and .zenodo.json"';
    assert.ok(gate.includes(marker), 'release validation step exists');
    const block = gate.split(marker)[1].split('\nstep ')[0];
    return spawnSync('/bin/bash', ['-euc', block], {
      cwd: temp, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
}

test('real release files pass the release gate step', () => {
  const result = runReleaseCheck();
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
for (const name of ['CITATION.cff', '.zenodo.json']) {
  test(`filled doi in ${name} fails the release gate step`, () => {
    const result = runReleaseCheck((temp) => {
      const path = join(temp, name);
      const text = readFileSync(path, 'utf8');
      writeFileSync(path, name.endsWith('.json')
        ? JSON.stringify({ ...JSON.parse(text), doi: 'filled' })
        : `${text}\ndoi: "filled"\n`);
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /doi/);
  });
}

test('CI runs setup, prerequisite tests and the gate with pinned actions', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /toolchain: 1\.100\.1/);
  assert.match(workflow, /components: clippy, rustfmt/);
  assert.match(workflow, /node-version: 22\.22\.1/);
  assert.match(workflow, /go-version: '1\.26\.11'/);
  assert.match(workflow, /cache: false/);
  assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/);
  const actions = workflow.split('\n').filter((line) => line.includes('uses:'));
  assert.equal(actions.length, 4);
  for (const action of actions) {
    assert.match(action, /uses: [\w/-]+@[a-f0-9]{40} # \S+/);
  }
  const result = spawnSync('/bin/bash', ['-n', join(root, '.github/workflows/gate-setup.sh')], {
    encoding: 'utf8', timeout: 5000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});

for (const [field, value] of [
  ['title', 'different-title'], ['license', 'MIT'], ['doi', null],
  ['publication_date', 'filled'], ['creators', [{ name: 'Rice, Kevin J.', orcid: 'filled' }]],
  ['creators', []],
]) {
  test(`invalid Zenodo ${field} ${JSON.stringify(value)} fails`, () => {
    const result = runReleaseCheck((temp) => {
      const path = join(temp, '.zenodo.json');
      const data = JSON.parse(readFileSync(path, 'utf8'));
      writeFileSync(path, JSON.stringify({ ...data, [field]: value }));
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}
for (const field of ['orcid', 'date-released']) {
  test(`filled CFF ${field} fails`, () => {
    const result = runReleaseCheck((temp) => {
      const path = join(temp, 'CITATION.cff');
      writeFileSync(path, `${readFileSync(path, 'utf8')}\n${field}: "filled"\n`);
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes(field));
  });
}
for (const [before, after] of [
  ['cff-version: 1.2.0', 'cff-version: 1.1.0'],
  ['title: "ricemath-nbody"', 'title: ""'],
  ['license: "MIT OR Apache-2.0"', 'license: "MIT"'],
]) {
  test(`invalid CFF ${after} fails`, () => {
    const result = runReleaseCheck((temp) => {
      const path = join(temp, 'CITATION.cff');
      writeFileSync(path, readFileSync(path, 'utf8').replace(before, after));
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}
test('explicit empty CFF owner fields pass', () => {
  const result = runReleaseCheck((temp) => {
    const path = join(temp, 'CITATION.cff');
    writeFileSync(path, `${readFileSync(path, 'utf8')}\norcid: ""\ndoi: ""\ndate-released: ""\n`);
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
test('malformed Zenodo JSON fails', () => {
  const result = runReleaseCheck((temp) => writeFileSync(join(temp, '.zenodo.json'), '{'));
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: release files: .zenodo.json:/);
});

test('MEX lint keeps compiler system headers out of cppcheck inputs', () => {
  const temp = mkdtempSync(join(tmpdir(), 'nbody-mex-lint-'));
  try {
    for (const tool of ['gcc', 'clang-tidy', 'cppcheck']) {
      writeFileSync(join(temp, tool), `#!/bin/bash\nprintf '%s\\n' '#${tool}' "$@"\n`, { mode: 0o755 });
    }
    writeFileSync(join(temp, 'mkoctfile'), '#!/bin/bash\nprintf "%s\\n" /external/octave/include\n', { mode: 0o755 });
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const block = gate.split('step "MATLAB: MEX gateway C lint"')[1].split('\nstep ')[0];
    const result = spawnSync('/bin/bash', ['-euc', block], {
      cwd: root, env: { PATH: temp }, encoding: 'utf8', timeout: 5000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stderr);
    for (const tool of ['gcc', 'clang-tidy', 'cppcheck']) {
      const args = result.stdout.split(`#${tool}\n`)[1].split('\n#')[0].trim().split('\n');
      for (const include of ['-Icapi/include', '-Imatlab/src', '-Imatlab/generated']) {
        assert.ok(args.includes(include), `${tool} needs ${include}`);
      }
      assert.ok(args.includes('matlab/src/mex_core.c'), `${tool} checks the gateway`);
      if (tool === 'cppcheck') {
        assert.ok(!args.includes('-isystem'));
        assert.ok(!args.includes('/external/octave/include'));
      } else {
        assert.ok(args.includes('-isystem'));
        assert.ok(args.includes('/external/octave/include'));
      }
    }
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
});

// Run setup without downloads. Inspect installer arguments, not comments or tool names in prose.
function setupCalls(source) {
  const temp = mkdtempSync(join(tmpdir(), 'nbody-setup-'));
  try {
    const bin = join(temp, 'bin');
    const workflows = join(temp, '.github/workflows');
    mkdirSync(bin);
    mkdirSync(workflows, { recursive: true });
    writeFileSync(join(workflows, 'gate-setup.sh'), source);
    symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
    const recorder = `#!${process.execPath}
const { basename } = require('node:path');
const { spawnSync } = require('node:child_process');
const name = basename(process.argv[1]);
const args = process.argv.slice(2);
if (name === 'sudo') {
  const child = spawnSync(args[0], args.slice(1), { encoding: 'utf8' });
  process.stdout.write(child.stdout ?? '');
  process.stderr.write(child.stderr ?? '');
  process.exit(child.status ?? 1);
}
console.log(JSON.stringify([name, ...args]));
`;
    for (const name of ['sudo', 'apt-get', 'rustup', 'npm', 'python3', 'go', 'cargo']) {
      writeFileSync(join(bin, name), recorder, { mode: 0o755 });
    }
    const result = spawnSync('/bin/bash', [join(workflows, 'gate-setup.sh')], {
      env: { HOME: temp, PATH: bin }, encoding: 'utf8', timeout: 5000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    return result.stdout.trim().split('\n').map((line) => JSON.parse(line));
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
}

const setupSource = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
const gateSource = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
const setupCommands = setupCalls(setupSource);

function installed(commands, manager, packageName) {
  const separator = manager === 'python3' ? '==' : manager === 'apt-get' ? '=' : '@';
  return commands.some(([name, ...args]) => name === manager && args.includes('install') &&
    args.some((arg) => arg === packageName || arg.startsWith(packageName + separator)));
}

const setupPackages = [
  ['python3', 'miss_hit', ['mh_style', 'mh_lint', 'mh_metric']],
  ['python3', 'maturin', ['maturin']],
  ['python3', 'ruff', ['ruff']],
  ['python3', 'pyright', ['pyright']],
  ['python3', 'pytest', ['pytest']],
  ['apt-get', 'octave', ['octave']],
  ['apt-get', 'liboctave-dev', ['mkoctfile']],
  ['apt-get', 'python3-venv', ['venv', 'ensurepip']],
  ['apt-get', 'gcc-mingw-w64-x86-64', ['x86_64-w64-mingw32-gcc']],
  ['apt-get', 'binutils-mingw-w64-x86-64', ['x86_64-w64-mingw32-objdump']],
  ['apt-get', 'wine', ['wine']],
  ['apt-get', 'wine64', ['wine64']],
  ['apt-get', 'qemu-user', ['qemu-aarch64']],
  ['apt-get', 'dotnet-sdk-10.0', ['dotnet']],
  ['apt-get', 'r-base-core', ['R', 'Rscript']],
  ['apt-get', 'r-cran-testthat', ['testthat']],
  ['apt-get', 'gcc-aarch64-linux-gnu', ['aarch64-linux-gnu-gcc']],
  ['apt-get', 'libffi-platypus-perl', ['FFI::Platypus']],
  ['apt-get', 'libtest2-suite-perl', ['Test2::V0']],
  ['apt-get', 'libperl-critic-perl', ['perlcritic']],
  ['apt-get', 'perltidy', ['perltidy']],
  ['apt-get', 'build-essential', ['c++', 'cc', 'g++', 'gcc']],
  ['apt-get', 'clang-tidy', ['clang-tidy']],
  ['apt-get', 'cppcheck', ['cppcheck']],
  ['apt-get', 'gfortran', ['gfortran']],
  ['apt-get', 'default-jdk-headless', ['javac', 'java']],
  ['python3', 'fpm', ['fpm']],
  ['npm', 'typescript', ['tsc']],
  ['npm', 'eslint', ['eslint']],
  ['npm', 'prettier', ['prettier']],
  ['npm', 'typescript-eslint', ['typescript-eslint']],
  ['npm', '@types/node', ['@types/node']],
  ['go', 'mvdan.cc/gofumpt', ['gofumpt']],
  ['go', 'golang.org/x/tools/cmd/goimports', ['goimports']],
  ['go', 'honnef.co/go/tools/cmd/staticcheck', ['staticcheck']],
  ['go', 'github.com/golangci/golangci-lint/v2/cmd/golangci-lint', ['golangci-lint']],
];

function checkSetup(commands) {
  for (const [manager, packageName, provided] of setupPackages) {
    assert.ok(installed(commands, manager, packageName),
      `setup must install ${provided.join(', ')} (${packageName})`);
    if (manager !== 'apt-get') {
      const separator = manager === 'python3' ? '==' : '@';
      assert.ok(commands.some(([name, ...args]) => name === manager && args.includes('install') &&
        args.some((arg) => arg.startsWith(packageName + separator) &&
          /^v?\d+\.\d+\.\d+$/.test(arg.slice(packageName.length + separator.length)))),
      `setup must pin ${packageName} to an exact version`);
    }
  }
}

test('Given the gate dependencies, when setup runs, then installers cover each missing tool', () => {
  checkSetup(setupCommands);
});
for (const [manager, packageName, provided] of setupPackages) {
  test(`Given removed ${packageName}, when setup is checked, then it names ${provided[0]}`, () => {
    const broken = setupCommands.map(([name, ...args]) => [name, ...args.filter((arg) =>
      !(name === manager && (arg === packageName || arg.startsWith(packageName + '@') ||
        arg.startsWith(packageName + '==') || arg.startsWith(packageName + '='))))]);
    assert.throws(() => checkSetup(broken), (error) => error.message.includes(provided[0]));
  });
}

test('setup coverage includes every required gate executable', () => {
  const required = gateSource.match(/for tool in ([\s\S]*?); do/)[1]
    .replaceAll('\\', '').trim().split(/\s+/);
  required.push(...Array.from(gateSource.matchAll(/^require_tool ([\w-]+)/gm), (match) => match[1]));
  required.push(...Array.from(gateSource.matchAll(/command -v (\w+) .*\|\| fail/g), (match) => match[1]));
  // These commands come from the runner image or the pinned language actions.
  const supplied = new Set(['cargo', 'rustup', 'go', 'node', 'perl', 'podchecker', 'prove', 'python3',
    ...setupPackages.flatMap(([, , provided]) => provided)]);
  for (const tool of required) assert.ok(supplied.has(tool), `setup has no provider for ${tool}`);
});

test('setup installs required Rust targets and fetches each Cargo.lock', () => {
  const requiredTargets = Array.from(gateSource.matchAll(/^require_target ([\w-]+)/gm), (match) => match[1]);
  requiredTargets.push(gateSource.match(/^XLL_TARGET=([\w-]+)/m)[1]);
  for (const target of requiredTargets) {
    assert.ok(setupCommands.some(([name, ...args]) => name === 'rustup' &&
      args[0] === 'target' && args[1] === 'add' && args.includes(target)), `setup misses ${target}`);
  }
  const locks = spawnSync('git', ['ls-files', 'Cargo.lock', '**/Cargo.lock'], {
    cwd: root, encoding: 'utf8', timeout: 5000,
  });
  assert.ifError(locks.error);
  assert.equal(locks.status, 0, locks.stderr);
  for (const lock of locks.stdout.trim().split('\n')) {
    const manifest = lock.replace(/Cargo\.lock$/, 'Cargo.toml');
    assert.ok(setupCommands.some(([name, ...args]) => name === 'cargo' && args[0] === 'fetch' &&
      args.includes('--locked') && (manifest === 'Cargo.toml'
        ? !args.includes('--manifest-path') : args[args.indexOf('--manifest-path') + 1] === manifest)),
    `setup must fetch the lockfile for ${manifest}`);
  }
});

test('Excel packages use the same prefix as the gate and its ESLint config', () => {
  for (const packageName of ['typescript', 'eslint', 'prettier', 'typescript-eslint', '@types/node']) {
    assert.ok(setupCommands.some(([name, ...args]) => name === 'npm' && args.includes('--prefix') &&
      args[args.indexOf('--prefix') + 1].endsWith('/.local/share/ricemath-js-tools') &&
      args.some((arg) => arg.startsWith(packageName + '@'))), `wrong install path for ${packageName}`);
  }
});


test('setup coverage includes gate modules and runner utilities', () => {
  const supplied = new Set(setupPackages.flatMap(([, , provided]) => provided));
  for (const match of gateSource.matchAll(/perl -M([\w:]+)/g)) {
    assert.ok(supplied.has(match[1]), `setup has no provider for Perl module ${match[1]}`);
  }
  for (const match of gateSource.matchAll(/python3 -c 'import (\w+)'/g)) {
    assert.ok(supplied.has(match[1]), `setup has no provider for Python module ${match[1]}`);
  }
  // Ubuntu supplies these shell and file tools before setup starts.
  for (const tool of ['bash', 'nice', 'awk', 'basename', 'cmp', 'cp', 'diff', 'dirname', 'env',
    'find', 'git', 'grep', 'mkdir', 'mktemp', 'rm', 'sed', 'sort', 'tail', 'tar', 'test']) {
    assert.ok(gateSource.includes(tool), `utility inventory contains unused ${tool}`);
  }
});


test('Given MISS_HIT removed from setup, when it runs, then coverage names mh_style', () => {
  const broken = setupCalls(setupSource.replace(/miss_hit==[0-9.]+/, ''));
  assert.throws(() => checkSetup(broken), /setup must install mh_style, mh_lint, mh_metric/);
});

// Release workflow: trusted publishing (OIDC), no stored token, and the check job does not run the gate.
const releasePath = join(root, '.github/workflows/release.yml');

function releaseProblems(text) {
  const problems = [];
  if (/secrets\./.test(text)) problems.push('secrets. reference present');
  if (!/^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n/m.test(text)) problems.push('trigger is not the v* tag and workflow_dispatch');
  if (!/^permissions:\n {2}contents: read\n/m.test(text)) problems.push('top permissions are not contents: read');
  const start = text.indexOf('\n  check:\n');
  const end = text.indexOf('\n  publish-crate:\n');
  const checkJob = start < 0 || end < 0 ? '' : text.slice(start + 1, end);
  if (checkJob === '') problems.push('no check job');
  if (/tools\/gate\.sh/.test(checkJob)) problems.push('check job runs tools/gate.sh');
  const job = end < 0 ? '' : text.slice(end + 1);
  if (job === '') problems.push('no publish-crate job');
  if (!/^ {4}needs: check$/m.test(job)) problems.push('needs: check missing');
  if (!/^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m.test(job)) problems.push('publish is not limited to tags v*');
  if (!/^ {4}environment: crates-io$/m.test(job)) problems.push('environment: crates-io missing');
  if (!/^ {6}id-token: write$/m.test(job)) problems.push('job id-token: write missing');
  if (!/^ {6}contents: read$/m.test(job)) problems.push('job contents: read missing');
  for (const m of text.matchAll(/uses:\s+\S+@(\S+)/g)) {
    if (!/^[0-9a-f]{40}$/.test(m[1])) problems.push(`unpinned action ${m[1]}`);
  }
  if (!/uses: rust-lang\/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9/.test(job)) problems.push('crates-io auth action missing');
  if (!/id: exists[\s\S]*found=false/.test(job)) problems.push('version-exists step missing');
  const step = /^ {6}- run: cargo publish --locked\n((?: {8}.*\n?)*)/m.exec(job);
  if (step === null) {
    problems.push('cargo publish step missing');
  } else {
    if (!step[1].includes("if: steps.exists.outputs.found == 'false'")) problems.push('found == false condition missing');
    if (!/^ {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/m.test(step[1])) {
      problems.push('token env from the auth step missing in cargo publish step');
    }
  }
  return problems;
}

const releaseText = readFileSync(releasePath, 'utf8');

test('Given release.yml, when checked, then it publishes by trusted publishing with no stored token', () => {
  assert.deepEqual(releaseProblems(releaseText), []);
});

test('Given a secrets reference, when checked, then the release check fails', () => {
  const bad = releaseText.replace('    environment: crates-io\n',
    '    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n');
  assert.notEqual(bad, releaseText);
  assert.notDeepEqual(releaseProblems(bad), []);
});

test('Given the check job running the gate, when checked, then the release check fails', () => {
  const bad = releaseText.replace('      - run: cargo fetch --locked\n', '      - run: tools/gate.sh\n');
  assert.notEqual(bad, releaseText);
  assert.notDeepEqual(releaseProblems(bad), []);
});

test('Given no id-token permission, when checked, then the release check fails', () => {
  const bad = releaseText.replace('      id-token: write\n', '');
  assert.notEqual(bad, releaseText);
  assert.notDeepEqual(releaseProblems(bad), []);
});
