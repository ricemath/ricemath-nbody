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
  'gprbuild', 'gprls', 'gnatformat', 'gnatcheck', 'gnatprove', 'cobc',
  'maturin', 'kotlinc', 'php', 'swift', 'wine', 'x86_64-w64-mingw32-gcc',
  'eslint', 'prettier', 'gofmt', 'rustc', 'ld', 'as', 'ar',
  'bash', 'sh', 'git', 'dirname', 'basename', 'cat', 'mkdir', 'mktemp', 'find',
  'sort', 'grep', 'sed', 'awk', 'diff', 'cp', 'mv', 'rm', 'ln', 'chmod',
  'env', 'cut', 'tail', 'tee', 'touch', 'uname', 'readlink', 'tar', 'gzip', 'make', 'pkg-config',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'aarch64-unknown-linux-gnu', 'x86_64-pc-windows-gnu'];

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
    if (!options.missingNodeModule) {
      mkdirSync(join(temp, '.local/share/ricemath-js-tools/node_modules/typescript-eslint'), { recursive: true });
    }
    for (const tool of tools) {
      if (tool === options.missingTool || options.missingTools?.includes(tool)) continue;
      let body = 'exit 0';
      if (tool === 'dirname') {
        symlinkSync('/usr/bin/dirname', join(bin, tool));
        continue;
      }
      if (tool === 'cargo') {
        body = `
if [[ "$2" == --version ]]; then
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
      } else if (tool === 'python3' && ['pytest', 'pip', 'venv', 'maturin'].includes(options.missingModule)) {
        body = `[[ "$*" != 'import ${options.missingModule}' && "$*" != '-c import ${options.missingModule}' ]]`;
      } else if (tool === 'Rscript' && ['testthat', 'codetools'].includes(options.missingModule)) {
        body = 'exit 8';
      } else if (tool === 'gprls' && options.missingModule === 'AUnit') {
        body = 'exit 8';
      } else if (tool === 'php' && options.missingModule === 'ffi') {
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
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  assert.doesNotMatch(result.stdout + result.stderr, /unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, () => {
    assertFailure(runGate({ missingTool: tool }), `MISSING TOOL: ${tool}`);
  });
}
for (const target of targets) {
  test(`missing target ${target} fails before cargo`, () => {
    assertFailure(runGate({ missingTarget: target }),
      `MISSING TOOL: Rust target ${target}`);
  });
}
test('rustup listing failure is explicit', () => {
  assertFailure(runGate({ brokenRustup: true }), 'MISSING TOOL: Rust targets (rustup target list --installed failed)');
});
for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest', 'pip', 'venv', 'testthat', 'codetools', 'AUnit', 'ffi']) {
  test(`missing module ${module} fails before cargo`, () => {
    const language = { pytest: 'Python', pip: 'Python', venv: 'Python', testthat: 'R', codetools: 'R', AUnit: 'Ada', ffi: 'PHP' }[module] ?? 'Perl';
    assertFailure(runGate({ missingModule: module }), `MISSING TOOL: ${language} module ${module}`);
  });
}
for (const component of ['fmt', 'clippy']) {
  test(`missing ${component} component fails explicitly`, () => {
    const name = component === 'fmt' ? 'rustfmt' : 'clippy';
    assertFailure(runGate({ missingComponent: component }),
      `MISSING TOOL: Rust component ${name}`);
  });
}
test('unpinned workflow action fails', () => {
  assertFailure(runGate({ workflow: 'steps:\n  - uses: actions/checkout@v4\n' }),
    'workflow action must use a full commit hash and tag');
});
for (const [name, workflow] of [
  ['no workflow folder', undefined],
  ['pinned workflow action', 'steps:\n  - uses: actions/checkout@0123456789abcdef0123456789abcdef01234567 # v4\n'],
  ['pinned action subpath', 'steps:\n  - uses: owner/repo/path@0123456789ABCDEF0123456789ABCDEF01234567 # v1\n'],
]) {
  test(`${name} passes workflow check`, () => {
    const result = runGate({ workflow });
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
test('Given several absent tools, when prerequisites run, then every missing tool is named', () => {
  const result = runGate({ missingTools: ['cc', 'rustup', 'perl', 'python3', 'Rscript'] });
  assertFailure(result, 'MISSING TOOL: cc');
  for (const name of ['rustup', 'perl', 'python3', 'Rscript']) {
    assert.ok(result.stderr.includes(`MISSING TOOL: ${name}`), result.stderr);
  }
});

test('Given missing tools, targets and modules, when checked, then all failures are collected', () => {
  const result = runGate({ missingTool: 'cc', missingTarget: targets[0], missingModule: 'FFI::Platypus', missingComponent: 'fmt', missingNodeModule: true });
  for (const name of ['cc', `Rust target ${targets[0]}`, 'Perl module FFI::Platypus', 'Rust component rustfmt', 'Node module typescript-eslint']) {
    assertFailure(result, `MISSING TOOL: ${name}`);
  }
});

test('Given the gate scripts, when searched, then no missing tool is skipped', () => {
  for (const name of ['tools/gate.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh']) {
    assert.ok(!readFileSync(join(root, name), 'utf8').includes('SKIPPED'), name);
  }
});

test('Given a missing Node module, when prerequisites run, then the gate fails', () => {
  assertFailure(runGate({ missingNodeModule: true }), 'MISSING TOOL: Node module typescript-eslint');
});

for (const [folder, tool, script = 'gate.sh'] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet'], ['csharp', 'dotnet', 'pack.sh']]) {
  test(`Given no ${tool}, when the ${folder} package gate runs, then it fails`, () => {
    const temp = mkdtempSync(join(tmpdir(), 'nbody-package-gate-'));
    try {
      symlinkSync('/usr/bin/dirname', join(temp, 'dirname'));
      const result = spawnSync('/bin/bash', [join(root, folder, script)], {
        env: { PATH: temp, HOME: temp }, encoding: 'utf8', timeout: 5000,
      });
      assertFailure(result, `MISSING TOOL: ${tool}`);
    } finally {
      rmSync(temp, { recursive: true, force: true });
    }
  });
}

test('Given the tool list, when compared, then every prerequisite has an absent-PATH test', () => {
  const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
  const list = gate.match(/^check_tools ([\s\S]*?)\n\n/m);
  assert.ok(list);
  assert.deepEqual(list[1].replaceAll('\\', '').split(/\s+/).filter(Boolean).sort(), [...tools].sort());
});

test('Given the maturin executable without its Python module, when preflight runs, then builds can start', () => {
  const result = runGate({ missingModule: 'maturin' });
  assert.ifError(result.error);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stderr, /MISSING TOOL/);
});

function runSourceInstall(options = {}) {
  const temp = mkdtempSync(join(tmpdir(), 'nbody-source-install-'));
  try {
    const source = readFileSync(join(root, 'tools/python/sdist_install_check.sh'), 'utf8');
    const start = source.indexOf('if "$py" -c');
    assert.ok(start >= 0, 'source install supports an executable-only maturin');
    const block = source.slice(start, source.indexOf('\nsite=', start));
    mkdirSync(join(temp, 'bin'));
    symlinkSync('/bin/mkdir', join(temp, 'bin/mkdir'));
    const script = `
py() {
  if [[ "$1" == -c ]]; then return ${options.missingModule ? 1 : 0}; fi
  printf 'pip: %s\\n' "$*"
  return ${options.pipFails ? 7 : 0}
}
python3() {
  printf 'extract: %s\\n' "$*"
  mkdir "$tmp/src/pyrmathnbody-test"
}
${options.missingExecutable ? '' : `maturin() {
  printf 'build cwd: %s\\n' "$PWD"
  printf 'maturin: %s\\n' "$*"
  return ${options.buildFails ? 8 : 0}
}`}
py=py
archives=(source-package.tar.gz)
${block}
`;
    return spawnSync('/bin/bash', ['-euc', script], {
      env: { PATH: join(temp, 'bin'), tmp: temp },
      encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
}

test('Given the maturin Python module, when installing the source package, then pip builds it', () => {
  const result = runSourceInstall();
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /pip: -m pip install --quiet --no-deps --no-build-isolation source-package.tar.gz/);
  assert.doesNotMatch(result.stdout, /extract:|maturin:/);
});

test('Given only the maturin executable, when installing the source package, then its unpacked sources build offline and install', () => {
  const result = runSourceInstall({ missingModule: true });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /extract: .*source-package.tar.gz/);
  assert.match(result.stdout, /build cwd: .*\/src\/pyrmathnbody-test/);
  assert.match(result.stdout, /maturin: build --quiet --release --offline --out .*\/wheels/);
  assert.match(result.stdout, /pip: -m pip install --quiet --no-deps --no-index --find-links .*\/wheels pyrmathnbody/);
});

test('Given neither maturin form, when installing the source package, then it fails before extraction or pip', () => {
  const result = runSourceInstall({ missingModule: true, missingExecutable: true });
  assertFailure(result, 'MISSING TOOL: maturin');
  assert.doesNotMatch(result.stdout, /extract:|pip:/);
});

for (const missingModule of [false, true]) {
  test(`Given pip fails with module absent=${missingModule}, when installing sources, then failure propagates`, () => {
    const result = runSourceInstall({ missingModule, pipFails: true });
    assert.ifError(result.error);
    assert.equal(result.status, 7, result.stdout + result.stderr);
  });
}

test('Given the executable build fails, when installing sources, then it stops before pip', () => {
  const result = runSourceInstall({ missingModule: true, buildFails: true });
  assert.ifError(result.error);
  assert.equal(result.status, 8, result.stdout + result.stderr);
  assert.doesNotMatch(result.stdout, /pip:/);
});

test('Given a missing linter, when need runs, then it fails and names the tool', () => {
  const source = readFileSync(join(root, 'tools/lint.sh'), 'utf8');
  const block = source.slice(source.indexOf('need() {'), source.indexOf('\nlint_capi()'));
  const result = spawnSync('/bin/sh', ['-c', `${block}\nneed absent-linter-for-test`], {
    env: { PATH: '' }, encoding: 'utf8', timeout: 5000,
  });
  assertFailure(result, 'MISSING TOOL: absent-linter-for-test');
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

test('CI job runs the gate in the shared image with a full checkout', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/);
  const setup = spawnSync('/bin/bash', ['-n', join(root, '.github/workflows/gate-setup.sh')], {
    encoding: 'utf8', timeout: 5000,
  });
  assert.ifError(setup.error);
  assert.equal(setup.status, 0, setup.stderr);
});

test('Given the gate job, when checked, then it uses the shared image by sha256 digest', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^ {4}container:\n {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}$/m);
  assert.match(workflow, /image: ghcr\.io\/ricemath\/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9$/m);
});

test('Given the gate checkout, when checked, then it has fetch-depth 0 and the safe.directory line', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /uses: actions\/checkout@[a-f0-9]{40} # v7\.0\.1\n {8}with:\n {10}fetch-depth: 0/);
  assert.match(workflow, /run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"/);
});

test('Given gate-setup.sh, when checked, then it installs no tool', () => {
  const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
  const commands = setup.split('\n').filter((line) => !line.trimStart().startsWith('#'));
  const installer = /\b(apt-get|apt|npm|pip|pip3|go install|rustup|sudo|gem|cpanm|dnf|brew|dotnet tool|curl|wget)\b/;
  for (const line of commands) {
    assert.doesNotMatch(line, installer, `setup installs a tool: ${line}`);
  }
  assert.match(setup, /cargo fetch --locked --manifest-path/);
});

test('Given gate-setup.sh, when it runs, then it fetches the crates of each tracked Cargo.lock', () => {
  const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(setup, /folder=\$\(dirname "\$lock"\)/);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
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
  const bad = releaseText.replace('      - run: cargo test --workspace --locked --release\n', '      - run: tools/gate.sh\n');
  assert.notEqual(bad, releaseText);
  assert.notDeepEqual(releaseProblems(bad), []);
});

test('Given no id-token permission, when checked, then the release check fails', () => {
  const bad = releaseText.replace('      id-token: write\n', '');
  assert.notEqual(bad, releaseText);
  assert.notDeepEqual(releaseProblems(bad), []);
});
