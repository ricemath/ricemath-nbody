#!/usr/bin/env bash
# Gate of the PHP package: generator check, syntax check, tests and the example of the page.
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"
cd "$here/.."

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: version $(php -r 'echo PHP_VERSION;') is older than 8.2" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP: the extension ffi is not loaded" >&2; exit 1; }

echo "== PHP: build the C library"
cargo build --release --offline --locked -p ricemath-nbody-capi
lib="$PWD/target/release/libricemath_nbody_capi.so"
case "$(uname -s)" in
  Darwin) lib="$PWD/target/release/libricemath_nbody_capi.dylib" ;;
esac
[ -f "$lib" ] || { echo "PHP: the C library was not built: $lib" >&2; exit 1; }

# The replay data is the data of the Java step: files of tests/fixtures/ and tests/data/ in the
# repository. No earlier step writes them, so nothing is made here. Output goes under target/php/.
mkdir -p target/php

echo "== PHP: generator check"
python3 -I tools/gen_php.py --check

echo "== PHP: syntax"
for f in php/src/*.php php/tests/*.php; do php -l "$f" >/dev/null; done

echo "== PHP: tests"
for t in coverage errors loader replay page; do
  RICEMATH_NBODY_LIB="$lib" php -d ffi.enable=1 "php/tests/$t.php"
done
echo "PHP: gate passed"
