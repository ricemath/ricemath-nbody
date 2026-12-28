#!/usr/bin/env bash
# Gate of the Swift package: generator check, C library, tests, example against the page.
set -euo pipefail

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

here="${BASH_SOURCE[0]}"
case "$here" in */*) here="${here%/*}" ;; *) here="." ;; esac
cd "$here/.."

fail() { echo "Swift gate: $*" >&2; exit 1; }

echo "== Swift: the generated files agree with the C headers"
python3 -I tools/gen_swift.py --check

echo "== Swift: build the C library"
cargo build --release --offline --locked -p ricemath-nbody-capi
[ -f target/release/libricemath_nbody_capi.so ] || fail "target/release/libricemath_nbody_capi.so is missing"

# The replay data (tests/fixtures and tests/data) is read in place by the tests. A missing file fails a test.
mkdir -p target/swift
LIBDIR="$PWD/target/release"
SWIFT_FLAGS=(--package-path swift --scratch-path "$PWD/target/swift"
  -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$LIBDIR" -Xlinker -rpath -Xlinker "$LIBDIR")

echo "== Swift: tests"
swift test "${SWIFT_FLAGS[@]}" 2>&1 | tee target/swift/test-output.txt
summary=$(grep -a -E "Executed [0-9]+ tests?, with [0-9]+ failures?" target/swift/test-output.txt | tail -1 || true)
[ -n "$summary" ] || fail "no XCTest summary line: no test ran"
count=$(echo "$summary" | sed -E 's/.*Executed ([0-9]+) tests?.*/\1/')
[ "$count" -gt 0 ] || fail "no test was executed"
echo "$summary" | grep -q "with 0 failures" || fail "a test failed: $summary"
if grep -a -q -i "skipped" target/swift/test-output.txt; then fail "a test was skipped"; fi
echo "Swift: $count tests executed"

echo "== Swift: the example of the page"
swift build "${SWIFT_FLAGS[@]}" --product RiceMathNbodyExample
python3 -I - <<'PY'
import re
import sys
from pathlib import Path

page = Path("swift/README.md").read_text()
section = page.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```swift\n(.*?)```", section, re.DOTALL)
out = re.search(r"```text\n(.*?)```", section, re.DOTALL)
if code is None or out is None:
    sys.exit("swift/README.md: the Example section needs a swift block and a text block")
source = Path("swift/Sources/RiceMathNbodyExample/main.swift").read_text()
if code.group(1).strip() != source.strip():
    sys.exit("swift/README.md: the example on the page differs from main.swift")
Path("target/swift/expected-output.txt").write_text(out.group(1))
PY
"$PWD/target/swift/debug/RiceMathNbodyExample" > target/swift/example-output.txt
diff -u target/swift/expected-output.txt target/swift/example-output.txt || fail "the output of the example differs from the page"
echo "Swift: the example runs and its output agrees with the page"
echo "Swift gate: PASS"
