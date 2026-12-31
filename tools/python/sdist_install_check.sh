#!/usr/bin/env bash
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
# Installs the source package in a new virtual environment with no built C library and runs the replay.
set -euo pipefail
dir=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
root=$(cd "$(dirname "$0")/../.." && pwd)
shopt -s nullglob
archives=("$dir"/pyrmathnbody-*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "sdist check: expected one source package in $dir" >&2; exit 1; }
tmp=$(mktemp -d)
trap 'python3 -c "import shutil,sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$tmp"' EXIT
unset RICEMATH_NBODY_LIB PYTHONPATH
python3 -m venv --system-site-packages "$tmp/venv"
py="$tmp/venv/bin/python"
[ -x "$py" ] || py="$tmp/venv/Scripts/python.exe"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "${archives[0]}"
else
  command -v maturin >/dev/null 2>&1 || { echo "MISSING TOOL: maturin" >&2; exit 1; }
  mkdir "$tmp/src"
  python3 -I -c 'import sys,tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "${archives[0]}" "$tmp/src"
  (cd "$tmp/src"/pyrmathnbody-* && maturin build --quiet --release --offline --out "$tmp/wheels")
  "$py" -m pip install --quiet --no-deps --no-index --find-links "$tmp/wheels" pyrmathnbody
fi
site=$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
[ ! -e "$site/pyrmathnbody/_lib" ] || { echo "sdist check: _lib/ exists in the install" >&2; exit 1; }
mkdir "$tmp/run"
cd "$tmp/run"
# The ctypes layer must load the file of the pyo3 module.
loaded=$("$py" -I -c '
import importlib.util
import pyrmathnbody._native as native
origin = importlib.util.find_spec("pyrmathnbody._native_pyo3").origin
print(origin if native.LIB._name == origin else "MISMATCH " + native.LIB._name + " " + origin)')
case "$loaded" in MISMATCH*) echo "sdist check: ctypes layer did not load the module file: $loaded" >&2; exit 1 ;; esac
env -u RICEMATH_NBODY_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 RICEMATH_NBODY_RESULTS="$results" \
  "$py" -m pytest -q -p no:cacheprovider --rootdir "$tmp/run" "$root/python/tests/test_replay.py" "$root/python/tests/test_threads_four.py"
echo "sdist check: ok ($loaded)"
