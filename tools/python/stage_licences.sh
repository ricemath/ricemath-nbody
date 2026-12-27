#!/usr/bin/env bash
# Usage: stage_licences.sh
# Copies LICENSE-MIT, LICENSE-APACHE and NOTICE from the repository root into python/licenses/,
# where maturin reads the wheel's license-files. Stops when one of them is missing in the root.
# Finds the root from its own place (tools/python/ is two folders below the root).
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$root/$name" ]; then
    echo "stage_licences.sh: $name is missing in the repository root" >&2
    exit 1
  fi
done
mkdir -p "$root/python/licenses"
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$name" "$root/python/licenses/$name"
done
echo "staged LICENSE-MIT, LICENSE-APACHE and NOTICE in python/licenses/"
