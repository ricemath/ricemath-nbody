#!/usr/bin/env bash
# Gate of the Visual Basic example and tests over the C# assembly.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."

echo "== Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-nbody-capi
lib="$PWD/target/release/libricemath_nbody_capi.so"
case "$(uname -s)" in
  Darwin) lib="$PWD/target/release/libricemath_nbody_capi.dylib" ;;
  MINGW*|MSYS*) lib="$PWD/target/release/ricemath_nbody_capi.dll" ;;
esac
test -f "$lib" || { echo "the C library was not built: $lib" >&2; exit 1; }

# The replay data are the committed files of tests/fixtures and tests/data, as in the C# step: nothing is written.
rm -rf target/vb/nosrc
mkdir -p target/vb/nosrc
for p in vb/tests/RiceMath.Nbody.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$p" "-p:RestoreSources=$PWD/target/vb/nosrc"
  dotnet build "$p" --no-restore -c Release -warnaserror
done

echo "== Visual Basic: tests"
RICEMATH_NBODY_LIB="$lib" dotnet target/vb/bin/RiceMath.Nbody.Vb.Tests/Release/net10.0/RiceMath.Nbody.Vb.Tests.dll

echo "== Visual Basic: the example of the page"
RICEMATH_NBODY_LIB="$lib" dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/example.out
python3 -I - vb/README.md vb/example/Program.vb target/vb/example.out <<'PY'
import re
import sys

page = open(sys.argv[1], encoding="utf-8").read()
code = re.search(r"## Example\n\n```vb\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```", page, re.S)
if not code:
    sys.exit("vb/README.md has no example with its output")
if code.group(1).strip() != open(sys.argv[2], encoding="utf-8").read().strip():
    sys.exit("the example of the page is not vb/example/Program.vb")
got = open(sys.argv[3], encoding="utf-8").read().strip()
if got != code.group(2).strip():
    sys.exit(f"the output of the example differs from the page: {got!r}")
print("the example and its output agree with the page")
PY
echo "Visual Basic: OK"
