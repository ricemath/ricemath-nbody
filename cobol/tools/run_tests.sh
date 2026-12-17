#!/usr/bin/env bash
# Builds and runs the COBOL tests against the C library built in target/release.
# Needs cobc (GnuCOBOL 3 or later); it stops with an error when cobc is missing or too old.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
command -v cobc >/dev/null 2>&1 || { echo "cobol: cobc (GnuCOBOL 3 or later) is not installed" >&2; exit 1; }
version="$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\..*/\1/p')"
[ "${version:-0}" -ge 3 ] || { echo "cobol: cobc is older than GnuCOBOL 3" >&2; exit 1; }
out="$root/target/cobol"
mkdir -p "$out"
export LD_LIBRARY_PATH="$root/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
python3 -I cobol/tools/make_replay.py tests/fixtures "$out"
# Every program of cobol/tests/ is a test. The two replay programs read the data files of $out.
for src in cobol/tests/*.cob; do
  name="$(basename "$src" .cob)"
  cobc -x -free -Wall -Werror -I cobol/copy "$src" -L target/release -lricemath_nbody_capi -o "$out/$name"
  echo "== $name"
  (cd "$out" && "./$name")
done
# Build files must not stay in cobol/.
if git ls-files --others --exclude-standard cobol | grep -E '\.(o|so|c|h|i)$'; then
  echo "cobol: build files in cobol/" >&2
  exit 1
fi
echo "cobol: all tests passed"
