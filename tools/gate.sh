#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
# Tool folders this gate uses, once, before any build.
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
cd "$(dirname "$0")/.."
# All prerequisite checks finish before a build or a scoped review starts.
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$JS_TOOLS/node_modules/.bin:$PATH"

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
missing_tool() { printf 'MISSING TOOL: %s\n' "$*" >&2; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || { missing_tool "$1"; exit 1; }
}

check_tools() {
  local tool target installed='' missing=0
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      missing_tool "$tool"
      missing=1
    fi
  done
  if command -v rustup >/dev/null 2>&1; then
    if installed=$(rustup target list --installed); then
      for target in thumbv7em-none-eabihf wasm32-unknown-unknown aarch64-unknown-linux-gnu x86_64-pc-windows-gnu; do
        if [[ $'\n'"$installed"$'\n' != *$'\n'"$target"$'\n'* ]]; then
          missing_tool "Rust target $target"
          missing=1
        fi
      done
    else
      missing_tool 'Rust targets (rustup target list --installed failed)'
      missing=1
    fi
  fi
  if command -v cargo >/dev/null 2>&1; then
    for tool in fmt clippy; do
      if ! cargo "$tool" --version >/dev/null 2>&1; then
        if [ "$tool" = fmt ]; then tool=rustfmt; fi
        missing_tool "Rust component $tool"
        missing=1
      fi
    done
  fi
  if command -v perl >/dev/null 2>&1; then
    for tool in FFI::Platypus Test2::V0; do
      if ! perl "-M$tool" -e1 >/dev/null 2>&1; then
        missing_tool "Perl module $tool"
        missing=1
      fi
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for tool in pytest pip venv; do
      if ! python3 -c "import $tool" >/dev/null 2>&1; then
        missing_tool "Python module $tool"
        missing=1
      fi
    done
  fi
  if command -v Rscript >/dev/null 2>&1; then
    for tool in testthat codetools; do
      if ! Rscript -e "library($tool)" >/dev/null 2>&1; then
        missing_tool "R module $tool"
        missing=1
      fi
    done
  fi
  if command -v gprls >/dev/null 2>&1 && ! gprls -P ada/tests/ricemath_nbody_tests.gpr >/dev/null 2>&1; then
    missing_tool 'Ada module AUnit'
    missing=1
  fi
  if command -v php >/dev/null 2>&1 && ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);'; then
    missing_tool 'PHP module ffi'
    missing=1
  fi
  if [ ! -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
    missing_tool 'Node module typescript-eslint'
    missing=1
  fi
  return "$missing"
}

check_tools c++ cargo cc clang-tidy cppcheck g++ gcc go gofmt gofumpt goimports \
  golangci-lint mh_style mh_lint mh_metric mkoctfile node octave perl perlcritic \
  perltidy podchecker prove pyright python3 R Rscript ruff gfortran fpm javac java dotnet \
  qemu-aarch64 aarch64-linux-gnu-gcc rustup staticcheck tsc \
  gprbuild gprls gnatformat gnatcheck gnatprove cobc maturin kotlinc php swift \
  wine x86_64-w64-mingw32-gcc eslint prettier rustc ld as ar \
  bash sh git dirname basename cat mkdir mktemp find sort grep sed awk diff cp mv rm ln \
  chmod env cut tail tee touch uname readlink tar gzip make pkg-config

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "checked copy of ricemath-core matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "third-party notices: NOTICE holds the licence texts of the compiled crates"
python3 -I tools/third_party_notices.py --check || fail "NOTICE is old (run python3 -I tools/third_party_notices.py --write)"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "release workflow wheels.yml: py-v* tag trigger, publish job with trusted publishing"
python3 -I - <<'PY_PUBLISH'
import re
import sys
from pathlib import Path

PIN = r'uses:[ \t]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[-A-Za-z0-9_./]+)?@[0-9a-f]{40} # v\S'


def check(text):
    """Raise SystemExit when wheels.yml lacks the publish job or has an unpinned action."""

    def require(condition, message):
        if not condition:
            sys.exit("gate: ERROR: wheels.yml: " + message)

    require(re.search(r'^\s+tags: \["py-v\*"\]$', text, re.M) is not None,
            "trigger must be tags py-v*")
    require('"v*"' not in text, "no v* tag trigger is allowed")
    require(re.search(r'^  workflow_dispatch:$', text, re.M) is not None, "workflow_dispatch is required")
    match = re.search(r'^  publish:\n(.*?)(?=^  \S|\Z)', text, re.M | re.S)
    require(match is not None, "job publish is required")
    body = match.group(1)
    require(re.search(r'^    needs: wheels$', body, re.M) is not None, "publish must need the build job wheels")
    require("startsWith(github.ref, 'refs/tags/py-v')" in body, "publish runs only on refs/tags/py-v")
    require(re.search(r'^      name: pypi$', body, re.M) is not None, "publish environment must be pypi")
    require("url: https://pypi.org/p/pyrmathnbody" in body, "publish environment url must name pyrmathnbody")
    require("pattern: wheels-*" in body, "publish must download the wheels-* artifacts")
    require('"py-v"' not in body and "python/pyproject.toml" in body and "GITHUB_REF_NAME#py-v" in body,
            "publish must check the version of python/pyproject.toml against the tag")
    require("pyrmathnbody-*" in body, "publish must check that every dist file starts with pyrmathnbody-")
    require(re.search(r'uses: pypa/gh-action-pypi-publish@[0-9a-f]{40} # v\S', body) is not None,
            "publish must use pypa/gh-action-pypi-publish")
    require("packages-dir: dist" in body, "publish must set packages-dir: dist")
    require(len(re.findall(r'id-token: write', text)) == 1 and "id-token: write" in body,
            "id-token: write is allowed only in publish")
    uses = re.findall(r'^\s*(?:-\s*)?uses:.*$', text, re.M)
    require(uses != [], "no uses line found")
    for line in uses:
        require(re.search(PIN, line) is not None, "unpinned action: " + line.strip())


path = Path(".github/workflows/wheels.yml")
check(path.read_text(encoding="utf-8"))
# Self-test: the check must refuse a file without the publish job and one with an unpinned action.
good = path.read_text(encoding="utf-8")
for broken in (good.split("\n  publish:")[0] + "\n",
               good.replace("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1",
                            "actions/checkout@v7", 1)):
    try:
        check(broken)
    except SystemExit:
        continue
    sys.exit("gate: ERROR: wheels.yml check accepted a broken workflow")
print("wheels.yml: publish job, trigger and pins checked")
PY_PUBLISH

step "action pins: no known-bad publish pin, every uses: line has a full commit hash (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "npm workflow npm.yml: tag npm-v* publishes from environment npm, a manual run is a dry run"
python3 -I tools/check_npm_workflow.py --self-test && python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "workflow actions are pinned by full commit hash"
uses_pattern='(^|[[:space:]-])uses:'
pinned_pattern='^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[-A-Za-z0-9_./]+)?@[[:xdigit:]]{40} # [^[:space:]].*$'
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  while IFS= read -r line || [[ -n "$line" ]]; do
    [[ "$line" =~ ^[[:space:]]*# ]] && continue
    if [[ "$line" =~ $uses_pattern && ! "$line" =~ $pinned_pattern ]]; then
      fail "workflow action must use a full commit hash and tag: $workflow: $line"
    fi
  done < "$workflow"
done

step "workflows name no retired macOS runner (macos-13, macos-14)"
python3 -I - <<'PY_RUNNERS'
import re
import sys
from pathlib import Path

RETIRED = re.compile(r'macos-1[34](?![0-9-])')


def retired_runners(text):
    """Return the retired macOS runner names that a workflow text names."""
    return RETIRED.findall(text)


# Self-test: the check must refuse a workflow that names a retired runner and accept one that does not.
if not retired_runners("runs-on: macos-13\n") or not retired_runners("os: macos-14\n"):
    sys.exit("gate: ERROR: retired runner check misses macos-13 or macos-14")
if retired_runners("os: macos-15-intel\nos: macos-15\n"):
    sys.exit("gate: ERROR: retired runner check refuses macos-15-intel or macos-15")
for workflow in sorted(Path(".github/workflows").glob("*.yml")):
    found = retired_runners(workflow.read_text(encoding="utf-8"))
    if found:
        sys.exit("gate: ERROR: " + str(workflow) + " names retired macOS runner " + found[0])
print("workflows: no retired macOS runner named")
PY_RUNNERS

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
from pathlib import Path
import re
import sys


def require(condition, message):
    if not condition:
        sys.exit("gate: ERROR: release files: " + message)


cff = Path("CITATION.cff").read_text(encoding="utf-8")
require(re.search(r'^cff-version: (?:1\.2\.0|"1\.2\.0")$', cff, re.M),
        "CITATION.cff cff-version must be 1.2.0")
title = re.search(r'^title: (.+)$', cff, re.M)
require(title is not None, "CITATION.cff title is required")
title = title.group(1).strip()
if title.startswith('"'):
    title = json.loads(title)
require(bool(title), "CITATION.cff title must not be empty")
require(re.search(r'^license: "MIT OR Apache-2\.0"$', cff, re.M),
        "CITATION.cff license must be MIT OR Apache-2.0")
for field, value in re.findall(
        r'^\s*(?:-\s*)?(orcid|doi|date-released)\s*:[ \t]*([^\n]*)$', cff, re.M):
    require(value.strip() == '""', "CITATION.cff " + field + " must be absent or empty string")
try:
    zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
except (ValueError, OSError) as error:
    sys.exit("gate: ERROR: release files: .zenodo.json: " + str(error))
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
require(zenodo.get("title") == title, ".zenodo.json title must match CITATION.cff")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for field in ("doi", "publication_date"):
    require(zenodo.get(field) == "", ".zenodo.json " + field + " must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json creators must be a nonempty list")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "",
            ".zenodo.json creator orcid must be empty")
PY_RELEASE

step "Python package version equals the crate version"
python3 -I - <<'PY_VERSION'
import re
import sys
from pathlib import Path


def version_of(text, table):
    """Return the version string of one table of a TOML file, or None."""
    body = re.search(r'^\[' + table + r'\]\n(.*?)(?=^\[|\Z)', text, re.M | re.S)
    found = body and re.search(r'^version = "([^"]+)"', body.group(1), re.M)
    return found.group(1) if found else None


def same_version(cargo, pyproject):
    """Return True when both files state one version."""
    crate = version_of(cargo, "package")
    return crate is not None and version_of(pyproject, "project") == crate


# Self-test: the check must accept equal versions and refuse a different or a missing one.
CRATE = '[package]\nversion = "1.2.3"\n'
if not same_version(CRATE, '[project]\nversion = "1.2.3"\n'):
    sys.exit("gate: ERROR: version check refuses equal versions")
for broken in ('[project]\nversion = "1.2.4"\n', '[project]\nname = "x"\n\n[tool]\nversion = "1.2.3"\n'):
    if same_version(CRATE, broken):
        sys.exit("gate: ERROR: version check accepts a different or missing version")
if not same_version(Path("Cargo.toml").read_text(encoding="utf-8"),
                    Path("python/pyproject.toml").read_text(encoding="utf-8")):
    sys.exit("gate: ERROR: version of python/pyproject.toml differs from version of Cargo.toml")
print("versions: python/pyproject.toml equals Cargo.toml")
PY_VERSION

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import fnmatch
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
           "CITATION.cff")
FOLDERS = ("src/", "tests/", "examples/")
# The extra paths of the include list in Cargo.toml: files that a test under tests/ reads.
# A name that ends in "/" is a folder; a name with "*" matches files in one folder only.
EXTRA = ("PLAN.md", "spec/", "docs/*.md", "docs/guide/", "docs/validation-report.json",
         "tools/lint/", "tools/oracle/gen_fixtures.py", "go/cgo/nbodycgo.go", "go/vector.go",
         "go/stages.go", "capi/include/ricemath_nbody.h")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    sys.exit("gate: ERROR: crates.io package: " + message)


def allowed(path):
    if path in ALLOWED or path.startswith(FOLDERS):
        return True
    for extra in EXTRA:
        if extra.endswith("/"):
            if path.startswith(extra):
                return True
        elif "*" in extra:
            if fnmatch.fnmatchcase(path, extra) and path.count("/") == extra.count("/"):
                return True
        elif path == extra:
            return True
    return False


try:
    run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                         capture_output=True, text=True, check=False)
except OSError as error:
    fail("cargo package --list: " + str(error))
if run.returncode != 0:
    fail("cargo package --list failed (exit " + str(run.returncode) + "): " + run.stderr.strip())
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail("path not allowed in the package: " + path
             + " (change the include list of Cargo.toml and EXTRA of this step)")
for path in REQUIRED:
    if path not in paths:
        fail("required file is not in the package: " + path)
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail("archive is " + str(size) + " bytes, more than " + str(LIMIT) + " bytes")
print("crates.io package: " + str(len(paths)) + " files, archive " + str(size) + " bytes")
PY_PACKAGE

step "crates.io package: the unpacked package is tested as a user gets it (no python3, node or git)"
pkg_root="$PWD"
pkg_tmp="$(python3 -I -c 'import tempfile; print(tempfile.mkdtemp(prefix="nbody-pkg-"))')"
pkg_cleanup() { python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$pkg_tmp"; }
trap pkg_cleanup EXIT
python3 -I -c 'import glob, os; [os.remove(p) for p in glob.glob("target/package/ricemath-nbody-*.crate")]'
# Until ricemath-core 0.1.3 is published, cargo ignores the [patch] of a package manifest. The
# --config option gives the patch on the command line. The copy of vendor/generated/num-core in the
# unpacked folder is only for this test.
cargo package --no-verify --allow-dirty --offline --config "patch.crates-io.ricemath-core.path=\"$pkg_root/vendor/generated/num-core\"" >/dev/null
python3 -I - "$pkg_root" "$pkg_tmp" <<'PY_UNPACK'
import glob
import os
import shutil
import sys
import tarfile

root, tmp = sys.argv[1], sys.argv[2]
crates = glob.glob(os.path.join(root, "target", "package", "ricemath-nbody-*.crate"))
if len(crates) != 1:
    sys.exit("gate: ERROR: expected exactly one .crate file of ricemath-nbody, found " + str(len(crates)))
unpacked = os.path.join(tmp, "unpacked")
os.makedirs(unpacked)
with tarfile.open(crates[0], "r:gz") as tar:
    tar.extractall(unpacked, filter="data")
folder = glob.glob(os.path.join(unpacked, "ricemath-nbody-*"))[0]
shutil.copytree(os.path.join(root, "vendor", "generated", "num-core"),
                os.path.join(folder, "vendor", "generated", "num-core"))
PY_UNPACK
# The test binaries keep the folder of the unpacked package (CARGO_MANIFEST_DIR), and this folder is new on each run: start from an empty target folder.
python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$pkg_root/target/package-test"
mkdir -p "$pkg_tmp/bin"
for tool in cargo rustc cc gcc ld as ar; do
    tool_path="$(command -v "$tool" || true)"
    if [ -n "$tool_path" ]; then ln -s "$tool_path" "$pkg_tmp/bin/$tool"; fi
done
for tool in python3 node git; do
    printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$pkg_tmp/bin/$tool"
    chmod +x "$pkg_tmp/bin/$tool"
done
pkg_dir=("$pkg_tmp"/unpacked/ricemath-nbody-*)
pkg_log="$pkg_tmp/test.log"
if ! (cd "${pkg_dir[0]}" && PATH="$pkg_tmp/bin" CARGO_TARGET_DIR="$pkg_root/target/package-test" cargo test --offline --config 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"' >"$pkg_log" 2>&1); then
    cat "$pkg_log"
    fail "the unpacked package fails its own tests"
fi
pkg_total="$(python3 -I - "$pkg_log" <<'PY_SUM'
import re
import sys

total = 0
for line in open(sys.argv[1], encoding="utf-8", errors="replace"):
    found = re.match(r"test result: ok\. (\d+) passed", line)
    if found:
        total += int(found.group(1))
print(total)
PY_SUM
)"
echo "package tests passed: $pkg_total"
[ "$pkg_total" -gt 0 ] || fail "the unpacked package ran 0 tests"
pkg_cleanup
trap - EXIT

step "user pages: plain words, Languages line, footer, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "register of sources and methods (standard-library check)"
python3 -I tools/bibliography.py --check

step "user text: no plan row, no task name in pages, README, CHANGELOG, spec citations or src doc comments (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "public functions have Usage, Examples, See also and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "C lint: no C files in this repository"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if [ -n "$(git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/' || true)" ]; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "Python public types: pyright --verifytypes reports 100 percent (docstrings are not checked)"
PYTHONPATH=python pyright --verifytypes pyrmathnbody --ignoreexternal
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "batch benchmark document and README contracts"
cargo test --offline --locked $J --bench batch
cargo test --offline --locked $J --bench plain_calls

step "SIMD clippy and batch parity (runtime and forced scalar)"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd
RICEMATH_NBODY_FORCE_SCALAR=1 cargo test --offline --locked $J --features simd --test batch
cargo test --offline --locked $J --no-default-features --features simd --test batch

step "SIMD ARM64 clippy and batch parity under qemu-aarch64"
cargo clippy --offline --locked $J --all-targets --features simd --target aarch64-unknown-linux-gnu -- -D warnings
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
  cargo test --offline --locked $J --features simd --target aarch64-unknown-linux-gnu --test batch

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report equals docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-nbody-capi
step "Java: Maven Central metadata and Cargo version"
python3 -I - <<'PY_POM'
from pathlib import Path
import tomllib
import xml.etree.ElementTree as ET

ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()


def value(path):
    return root.findtext("/".join("m:" + part for part in path.split("/")), namespaces=ns)


assert value("groupId") == "com.ricemath"
assert value("artifactId") == "ricemath-nbody"
assert value("version") == tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
assert value("url") == "https://ricemath.com"
for path in ("name", "description", "developers/developer/name", "scm/connection",
             "scm/developerConnection", "scm/url"):
    assert value(path), "missing Maven Central metadata: " + path
assert {e.text for e in root.findall("m:licenses/m:license/m:name", ns)} == {"MIT", "Apache-2.0"}
assert not root.findall(".//m:dependencies/m:dependency", ns), "Java runtime requires zero dependencies"
plugins = {e.findtext("m:artifactId", namespaces=ns): e for e in root.findall("m:build/m:plugins/m:plugin", ns)}
for name, goal in (("maven-source-plugin", "jar-no-fork"), ("maven-javadoc-plugin", "jar")):
    assert goal in [e.text for e in plugins[name].findall(".//m:goal", ns)]
print("pom.xml: Maven Central metadata, source/javadoc jars and Cargo version PASS")
PY_POM
# JAVA_BINDING_BEGIN
step "Java: compile with warnings as errors and test every C export from the jar"
require_tool javac
require_tool java

mkdir -p target/java target/java-tests
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/nbody/*.java tests/java/*.java
javac --release 22 -Xlint:all -Werror -cp target/java -d target/java-tests java/src/test/java/com/ricemath/nbody/*.java
java_platform=$(java -cp target/java-tests:target/java com.ricemath.nbody.NativeLoaderTest platform)
case "$java_platform" in
  linux-*) java_native=libricemath_nbody_capi.so ;;
  macos-*) java_native=libricemath_nbody_capi.dylib ;;
  windows-*) java_native=ricemath_nbody_capi.dll ;;
  *) fail "unsupported Java gate platform: $java_platform" ;;
esac
mkdir -p "target/java/native/$java_platform"
cp "target/release/$java_native" "target/java/native/$java_platform/"
jar --create --file target/ricemath-nbody.jar -C target/java .
# Explicit overrides and inherited loader paths must not supply the replay library.
env -u RICEMATH_NBODY_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp target/ricemath-nbody.jar com.ricemath.nbody.NBodyTest
env -u RICEMATH_NBODY_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp target/ricemath-nbody.jar com.ricemath.nbody.UncertainTest
for mode in cleanup missing; do
  env -u RICEMATH_NBODY_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
    java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp target/java-tests:target/ricemath-nbody.jar com.ricemath.nbody.NativeLoaderTest "$mode"
done
# JAVA_BINDING_END

# CSHARP_BINDING_BEGIN
step "C#: build with warnings as errors, check the format and run the tests"
require_tool dotnet
mkdir -p target/csharp/no-source
# The restore uses an empty folder as its only package source: no package is downloaded.
dotnet restore csharp/tests/RiceMath.Nbody.Tests.csproj --source target/csharp/no-source
dotnet build csharp/tests/RiceMath.Nbody.Tests.csproj --no-restore -c Release -warnaserror
dotnet format csharp/tests/RiceMath.Nbody.Tests.csproj --verify-no-changes --no-restore
dotnet target/csharp/bin/RiceMath.Nbody.Tests/Release/net10.0/RiceMath.Nbody.Tests.dll
step "C#: pack for this platform and replay against the local package"
bash csharp/pack.sh
# CSHARP_BINDING_END

mkdir -p target/capi
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: uncertain header, C99 test and C++ compile test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/uncertain.c target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -o target/capi/uncertain
target/capi/uncertain tests/data/uncertain_reference.tsv
c++ -std=c++11 -Wall -Wextra -Werror -I capi/include -I capi/tests capi/tests/uncertain_cpp.cpp target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -o target/capi/uncertain-cpp
target/capi/uncertain-cpp
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-nbody-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_nbody_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_nbody_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "C library: parts list and pkg-config file"
basics_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-nbody-capi "$basics_tmp/capi.cdx.json"
test -s "$basics_tmp/capi.cdx.json"
mkdir -p "$basics_tmp/pkg/include" "$basics_tmp/pkg/lib"
cp capi/include/*.h "$basics_tmp/pkg/include/"
cp target/release/libricemath_nbody_capi.so "$basics_tmp/pkg/lib/" 2>/dev/null \
  || cp target/release/libricemath_nbody_capi.dylib "$basics_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_tmp/pkg" ricemath_nbody_capi
PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" \
  cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c \
  $(PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_nbody_capi) \
  -o "$basics_tmp/example"
LD_LIBRARY_PATH="$basics_tmp/pkg/lib" "$basics_tmp/example" > /dev/null
rm -rf "$basics_tmp"

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/${f##*/}" || fail "go fixture copy differs: $f and tests/fixtures/${f##*/}"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  go_os=${pair%/*}; go_arch=${pair#*/}
  (cd go && CGO_ENABLED=0 GOOS="$go_os" GOARCH="$go_arch" go build ./...)
  if [ "$pair" = linux/s390x ]; then
    (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
  fi
done

step "Go: the module alone (a copy of go/ outside the repository)"
go_tmp=$(mktemp -d)
git archive --format=tar HEAD go | tar -xf - -C "$go_tmp"
(cd "$go_tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 \
  && test "$(go list -m)" = ricemath.com/nbody \
  && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$go_tmp"

# The Ada steps use the prerequisites checked before any build.
# The gnatcheck tool lives outside the default PATH; put it first when the folder exists.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH; fi
ada_have() { command -v "$1" >/dev/null 2>&1; }
ada_aunit() { gprls -P ada/tests/ricemath_nbody_tests.gpr >/dev/null 2>&1; }
export RICEMATH_ADA_OBJ="$PWD/target/ada"
export RICEMATH_CAPI_DIR="$PWD/target/release"

step "Ada: the page names the C library when ada/src imports C"
python3 -I tools/check_ada_c.py

step "Ada: build with warnings as errors"
if ada_have gprbuild; then
  gprbuild -q -P ada/ricemath_nbody.gpr
else missing_tool gprbuild; exit 1; fi

step "Ada: gnatformat --check"
if ada_have gnatformat; then
  gnatformat --check -P ada/ricemath_nbody.gpr
else missing_tool gnatformat; exit 1; fi

step "Ada: gnatcheck"
if ada_have gnatcheck; then
# gnatcheck -q prints nothing on a finding; its findings go to gnatcheck.out in the object folder.
# Delete the old file first, so no earlier run can be printed. On failure, print each finding
# (file:line:column: text), or the whole output and the path searched when there is none.
GNATCHECK_OUT="target/ada/lib/gnatcheck.out"
rm -f "$GNATCHECK_OUT"
  gc_rc=0
  gc_out=$(cd ada && gnatcheck -q -P ricemath_nbody.gpr -rules -from=gnatcheck.rules 2>&1) || gc_rc=$?
  if [ "$gc_rc" -ne 0 ]; then
    gc_findings=$(grep -E '^[^[:space:]]+:[0-9]+:[0-9]+:' "$GNATCHECK_OUT" 2>/dev/null || true)
    if [ -n "$gc_findings" ]; then
      echo "gnatcheck findings (from $GNATCHECK_OUT):"
      echo "$gc_findings"
    else
      echo "gnatcheck failed with exit $gc_rc and no finding with file, line and column."
      echo "Looked for: $GNATCHECK_OUT"
      echo "gnatcheck output:"
      echo "$gc_out"
    fi
    exit "$gc_rc"
  fi
else missing_tool gnatcheck; exit 1; fi

step "Ada: gnatprove level 2 on the SPARK units"
if ada_have gnatprove; then
  gnatprove -P ada/ricemath_nbody.gpr --level=2 --mode=all --warnings=error \
    -j2 -u ricemath_nbody.adb
else missing_tool gnatprove; exit 1; fi

step "Ada: AUnit tests (Float and Long_Float)"
if ada_have gprbuild && ada_aunit; then
  gprbuild -q -P ada/tests/ricemath_nbody_tests.gpr
  mkdir -p target/wasm
  cargo run --offline --locked $J --quiet -p ricemath-nbody-wasm --example hybrid_results > target/wasm/hybrid_results.tsv
  "$RICEMATH_ADA_OBJ/bin/run_tests"
  "$RICEMATH_ADA_OBJ/bin/plain_literals"
else missing_tool "Ada module AUnit"; exit 1; fi
unset RICEMATH_ADA_OBJ RICEMATH_CAPI_DIR

step "COBOL: uncertain example and test (cobol/tests/uncertain.cob)"
if command -v cobc >/dev/null 2>&1; then
  mkdir -p target/cobol
  cobc -x -j -free -Wall -Werror -I cobol/copy cobol/tests/uncertain.cob \
    target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -o target/cobol/uncertain
  python3 -I cobol/tools/make_data_replay.py . target/cobol
  cobc -x -j -free -Wall -Werror -I cobol/copy cobol/tests/replaydata64.cob \
    target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -o target/cobol/replaydata64
else missing_tool cobc; exit 1; fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-nbody-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_nbody_wasm.wasm target/wasm/ricemath_nbody_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_nbody_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-nbody-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_nbody_wasm.wasm target/wasm/fixture_results.tsv
NBODY_WASM="$PWD/target/wasm/ricemath_nbody_wasm.wasm" node --test wasm/tests/readme.mjs
cargo run --offline --locked $J --quiet -p ricemath-nbody-wasm --example hybrid_results > target/wasm/hybrid_results.tsv
node wasm/tests/hybrid.mjs target/wasm/ricemath_nbody_wasm.wasm target/wasm/hybrid_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-nbody-wasm --example x13_results > target/wasm/x13_results.tsv
node wasm/tests/x13.mjs target/wasm/ricemath_nbody_wasm.wasm target/wasm/x13_results.tsv
node wasm/tests/uncertain.mjs target/wasm/ricemath_nbody_wasm.wasm tests/data/uncertain_reference.tsv

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_nbody_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: pyo3 package python/pyo3 (clippy -D warnings, cdylib build, workspace metadata)"
mkdir -p target/python
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --all-targets -- -D warnings
cargo build --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3
test -f target/pyo3/debug/lib_native_pyo3.so || fail "pyo3 cdylib target/pyo3/debug/lib_native_pyo3.so is missing"
cargo metadata --offline --no-deps --format-version 1 > target/python/cargo-metadata.json

step "Python: wheel build with maturin (abi3 pyo3 module and the ctypes layer)"
# maturin is required like pytest: the wheel step does not skip.
require_tool maturin
wheel_dir="$PWD/target/wheels"
mkdir -p "$wheel_dir"
find "$wheel_dir" -maxdepth 1 -name 'pyrmathnbody-*.whl' -delete
bash tools/python/stage_licences.sh
(cd python && maturin build --quiet --release --offline --locked --compatibility linux \
  --target-dir "$OLDPWD/target/maturin" --out "$wheel_dir")
mapfile -t wheels < <(find "$wheel_dir" -maxdepth 1 -name 'pyrmathnbody-*.whl' | sort)
[ "${#wheels[@]}" -eq 1 ] || fail "expected exactly one pyrmathnbody wheel, found ${#wheels[@]}"
wheel_file="${wheels[0]}"
case "$(basename "$wheel_file")" in
  pyrmathnbody-0.1.2-cp311-abi3-*.whl) ;;
  *) fail "wheel is not an abi3 (cp311) wheel: $wheel_file" ;;
esac

step "Python: package tests under pytest (ctypes over the C library, pyo3 exception classes)"
cargo run --offline --locked $J --quiet -p ricemath-nbody-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_NBODY_LIB="$PWD/target/release/libricemath_nbody_capi.so" RICEMATH_NBODY_RESULTS="$PWD/target/python/fixture_results.tsv" RICEMATH_NBODY_HYBRID="$PWD/target/wasm/hybrid_results.tsv" RICEMATH_NBODY_PYO3="$PWD/target/pyo3/debug/lib_native_pyo3.so" RICEMATH_NBODY_METADATA="$PWD/target/python/cargo-metadata.json" RICEMATH_NBODY_WHEEL="$wheel_file" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: wheel carries LICENSE-MIT, LICENSE-APACHE and NOTICE equal to the root files"
python3 -I tools/python/check_wheel_licences.py "$wheel_dir" || fail "wheel licence files differ from the root files"
python3 -I - "$wheel_file" <<'PY' || fail "wheel licence files differ from the root files"
import sys, zipfile
from pathlib import Path
root = Path(".")
with zipfile.ZipFile(sys.argv[1]) as wheel:
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        hits = [n for n in wheel.namelist() if n.endswith(".dist-info/licenses/licenses/" + name)]
        if len(hits) != 1:
            sys.exit(f"{name}: {len(hits)} copies in the wheel")
        if wheel.read(hits[0]) != (root / name).read_bytes():
            sys.exit(f"{name} in the wheel differs from the root file")
PY

step "Python: wheel install in a fresh virtual environment, pyo3 module in use, replay"
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index --force-reinstall "$wheel_file"
mkdir -p target/wheel-run
(
  cd target/wheel-run
  used=$(env -u RICEMATH_NBODY_LIB -u PYTHONPATH -u RICEMATH_NBODY_PYO3 "$OLDPWD/target/wheel-venv/bin/python" -c \
    'import pyrmathnbody; print(pyrmathnbody.BACKEND.__file__)')
  case "$used" in
    "$OLDPWD"/target/wheel-venv/*/pyrmathnbody/_native_pyo3.abi3.so) echo "installed package uses the compiled module $used" ;;
    *) fail "installed package does not use pyrmathnbody._native_pyo3 of the wheel: $used" ;;
  esac
  # RICEMATH_NBODY_LIB serves the ctypes fallback test and the shape tables of the replay only.
  env -u PYTHONPATH -u RICEMATH_NBODY_PYO3 PYTHONDONTWRITEBYTECODE=1 RICEMATH_NBODY_INSTALLED=1 \
    RICEMATH_NBODY_LIB="$OLDPWD/target/release/libricemath_nbody_capi.so" \
    RICEMATH_NBODY_WHEEL="$wheel_file" \
    RICEMATH_NBODY_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
    "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider \
    --rootdir "$OLDPWD/target/wheel-run" "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py"
)

step "Python: source package (contents, install with no built C library, replay) and free-threaded feature"
python3 -I tools/gen_keep.py --check || fail "python/pyo3/src/keep.rs is out of date (run tools/gen_keep.py)"
sdist_dir="$PWD/target/sdist"
mkdir -p "$sdist_dir"
find "$sdist_dir" -maxdepth 1 -name 'pyrmathnbody-*.tar.gz' -delete
# The script moves the licence copies out of python/ while maturin sdist runs and puts them back on exit.
bash tools/python/build_sdist.sh "$sdist_dir"
python3 -I - "$sdist_dir" <<'PY_SDIST'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("pyrmathnbody-*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"gate: ERROR: expected one source package, found {len(archives)}")
with tarfile.open(archives[0]) as archive:
    names = [name.split("/", 1)[1] for name in archive.getnames() if "/" in name]
for required in ("Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/Cargo.toml", "capi/src/lib.rs",
                 "python/pyo3/Cargo.toml", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
                 "python/pyo3/Cargo.lock", "LICENSE-APACHE", "LICENSE-MIT"):
    if required not in names:
        sys.exit(f"gate: ERROR: source package lacks {required}")
bad = [name for name in names if name.lower().endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad:
    sys.exit(f"gate: ERROR: source package holds built files: {bad}")
print("source package: Rust sources, lock file and licences present, no built file")
PY_SDIST
bash tools/python/sdist_install_check.sh "$sdist_dir" "$PWD/target/python/fixture_results.tsv"
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --no-default-features --features free-threaded

step "Fortran: fpm build and test (fortran/), replay of the fixture cases"
cargo build --offline --locked $J --release -p ricemath-nbody-capi
bash fortran/tools/run_tests.sh
git ls-files --others --exclude-standard fortran | grep -E '\.(o|so|mod)$' && fail "build files in fortran/" || true

step "R: package install, tests with testthat (r/), replay of the fixture rows"
cargo build --offline --locked $J --release -p ricemath-nbody-capi
mkdir -p target/r/lib
cargo run --offline --locked $J --quiet -p ricemath-nbody-wasm --example fixture_results > target/r/fixture_results.tsv
R CMD INSTALL --no-test-load --library=target/r/lib r
R_LIBS="$PWD/target/r/lib" RICEMATH_NBODY_RESULTS="$PWD/target/r/fixture_results.tsv" Rscript -e 'library(testthat); library(ricemathnbody); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'
git ls-files --others --exclude-standard r | grep -E '\.(o|so)$' && fail "build files in r/" || true

PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort)
PERL_PM=$(find perl -type f -name '*.pm' | sort)
step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
done
for f in $PERL_PM; do
  rc=0; out=$(podchecker -warnings -warnings "$f" 2>&1) || rc=$?
  printf '%s\n' "$out"
  if [ "$rc" -ne 0 ] || printf '%s\n' "$out" | grep -qE '^\*\*\* (ERROR|WARNING)'; then
    echo "podchecker failed on $f"; exit 1
  fi
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
BAD_CRITIC=$(grep -rn '## no critic' perl | grep -vE '## no critic \([A-Za-z:]+\) -- .+' || true)
if [ -n "$BAD_CRITIC" ]; then printf '%s\n' "$BAD_CRITIC"; echo "no critic needs a policy name and ' -- ' reason"; exit 1; fi
perlcritic --profile perl/.perlcriticrc $PERL_FILES
step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-nbody-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-nbody-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_REQUIRE_PERL_DEPS=1 RICEMATH_NBODY_LIB="$PWD/target/release/libricemath_nbody_capi.so" RICEMATH_NBODY_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball smoke test (outside the repository)"
PWD_REPO="$PWD"
PERL_SRC_TMP=$(mktemp -d)
PERL_UNPACK_TMP=$(mktemp -d)
cp -R perl "$PERL_SRC_TMP/perl"
(cd "$PERL_SRC_TMP/perl" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$PERL_SRC_TMP/perl/Math-RiceMath-Nbody-v0.1.2.tar.gz" -C "$PERL_UNPACK_TMP"
(cd "$PERL_UNPACK_TMP/Math-RiceMath-Nbody-v0.1.2" && perl Makefile.PL && make distmeta >/dev/null \
  && RICEMATH_NBODY_LIB="$PWD_REPO/target/release/libricemath_nbody_capi.so" make test)
rm -r "$PERL_SRC_TMP" "$PERL_UNPACK_TMP"

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
BAD_MH=$(grep -rnE 'mh:ignore_style|pragma Justify' matlab tools/matlab 2>/dev/null | grep -vE 'mh:ignore_style -- .+|pragma Justify\([a-z_]+, "[a-z_]+", ".+"\)' || true)
if [ -n "$BAD_MH" ]; then printf '%s\n' "$BAD_MH"; echo "a miss_hit exception needs a reason"; exit 1; fi
for t in mh_style mh_lint mh_metric; do "$t" matlab; done

step "MATLAB: MEX gateway C lint"
M_PROJECT_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
M_INC="$M_PROJECT_INC -isystem $(mkoctfile -p OCTINCLUDEDIR)"
M_FILE=matlab/src/mex_core.c
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c "$M_FILE" -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet "$M_FILE" -- -std=c99 $M_INC
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_PROJECT_INC "$M_FILE"
M_FILE=matlab/src/mex_x13.c
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c "$M_FILE" -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet "$M_FILE" -- -std=c99 $M_INC
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_PROJECT_INC "$M_FILE"
M_FILE=matlab/src/mex_uncertain.c
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c "$M_FILE" -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet "$M_FILE" -- -std=c99 $M_INC
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_PROJECT_INC "$M_FILE"

step "MATLAB: mkoctfile --mex build and Octave tests"
MATLAB_T0=$SECONDS
cargo build --offline --locked $J --release -p ricemath-nbody-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_nbody_mex.mex
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src matlab/src/mex_hybrid.c target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_nbody_hybrid_mex.mex
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src matlab/src/mex_x13.c target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_nbody_x13_mex.mex
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src matlab/src/mex_uncertain.c target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_nbody_uncertain_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-nbody-wasm --example x13_results > target/matlab/x13_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-nbody-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_NBODY_X13="$PWD/target/matlab/x13_results.tsv" RICEMATH_NBODY_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'matlab/hybrid', 'matlab/x13', 'target/matlab', 'matlab/tests'); exit(run_tests())"
echo "MATLAB steps: $((SECONDS - MATLAB_T0)) s"

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
EXCEL_T0=$SECONDS

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then node excel/tools/addin.mjs functions-json --check; fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
# Require a named rule and a reason. A disable without both fails this step.
BAD_ESLINT=$(grep -rn 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE '// eslint-disable-next-line [@a-zA-Z0-9_/-]+(, *[@a-zA-Z0-9_/-]+)* -- [^[:space:]].*' || true)
if [ -n "$BAD_ESLINT" ]; then printf '%s\n' "$BAD_ESLINT"; echo "eslint-disable needs named rules and ' -- ' reason"; exit 1; fi
if [ ! -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then missing_tool "Node module typescript-eslint"; exit 1; fi
require_tool eslint
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
require_tool prettier
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then node excel/tools/addin.mjs check-manifest; fi

step "Excel: custom functions under Node over the wasm module"
if [ ! -f target/wasm/ricemath_nbody_wasm.wasm ]; then fail "WebAssembly target is not present"; fi
RICEMATH_NBODY_WASM="$PWD/target/wasm/ricemath_nbody_wasm.wasm" RICEMATH_NBODY_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then node excel/tools/addin.mjs build target/excel/dist; fi
echo "Excel steps: $((SECONDS - EXCEL_T0)) s"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_T0=$SECONDS
xll_ready() {
  if ! command -v "$XLL_CC" >/dev/null 2>&1; then missing_tool "$XLL_CC"; exit 1; fi
  if ! rustup target list --installed | grep -qx "$XLL_TARGET"; then missing_tool "Rust target $XLL_TARGET"; exit 1; fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-nbody-capi
fi
step "XLL: cross build with -Werror"
if xll_ready; then
  mkdir -p target/xll
  XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-nbody-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1) || { printf '%s\n' "$XLL_NATIVE"; exit 1; }
  NATIVE=$(printf '%s\n' "$XLL_NATIVE" | sed -n 's/.*native-static-libs: //p' | tail -1)
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_nbody_capi.a"
  $XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_nbody.xll
  $XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
  $XLL_CC $XLL_FLAGS -c excel-xll/tests/replay.c -o target/xll/replay.o
  node excel-xll/tests/imports.mjs
fi
step "XLL: clang-tidy and cppcheck"
if xll_ready; then
  XLL_SYS=$($XLL_CC -print-sysroot)
  XLL_SYS=${XLL_SYS:-/usr/x86_64-w64-mingw32}
  if command -v clang-tidy >/dev/null 2>&1; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYS/include"
  else missing_tool clang-tidy; exit 1; fi
  if command -v cppcheck >/dev/null 2>&1; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  else missing_tool cppcheck; exit 1; fi
fi
step "XLL: UDF harness under wine"
node --test excel-xll/tests/wine.test.mjs
if xll_ready; then
  if command -v wine >/dev/null 2>&1; then
    cargo run --offline --locked $J --quiet -p ricemath-nbody-wasm --example fixture_results > target/xll/fixture_results.tsv
    node excel-xll/tests/wine.mjs
  else missing_tool wine; exit 1; fi
fi
echo "XLL steps: $((SECONDS - XLL_T0)) s"

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
