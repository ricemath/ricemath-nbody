#!/usr/bin/env bash
# Builds and runs the Fortran tests against the C library built in target/release.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root/fortran"
export LIBRARY_PATH="$root/target/release${LIBRARY_PATH:+:$LIBRARY_PATH}"
export LD_LIBRARY_PATH="$root/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export RICEMATH_FIXTURES="$root/tests/fixtures"
fpm test
