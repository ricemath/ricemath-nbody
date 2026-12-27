#!/usr/bin/env bash
# Usage: build_sdist.sh OUT_FOLDER
# Builds the Python source package of python/ with `${MATURIN:-maturin} sdist`.
# maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE from the root crate and stops with
# "was already added" when python/ holds a copy. So the copies in python/ and python/licenses/
# are moved out before maturin runs, and put back by a trap on EXIT, also after a failure.
set -euo pipefail
if [ "$#" -ne 1 ]; then
  echo "usage: build_sdist.sh OUT_FOLDER" >&2
  exit 2
fi
root=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$1"
out=$(cd "$1" && pwd)
stash=$(mktemp -d)
names=(LICENSE-MIT LICENSE-APACHE NOTICE)
dirs=(python python/licenses)
moved=()

restore() {
  local item
  for item in ${moved[@]+"${moved[@]}"}; do
    mv "$stash/${item%%|*}" "$root/${item#*|}"
  done
  rm -rf "$stash"
}
trap restore EXIT

for dir in "${dirs[@]}"; do
  for name in "${names[@]}"; do
    if [ -f "$root/$dir/$name" ]; then
      key="${dir//\//_}_$name"
      mv "$root/$dir/$name" "$stash/$key"
      moved+=("$key|$dir/$name")
    fi
  done
done

(cd "$root/python" && ${MATURIN:-maturin} sdist --out "$out")
