#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "Kotlin gate: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
kotlin_lib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib"
stdlib="$kotlin_lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in $kotlin_lib"

echo "Kotlin: the generated files are current"
python3 -I tools/gen_kotlin.py --check

echo "Kotlin: build the C library"
cargo build --release --offline --locked -p ricemath-nbody-capi
lib="$PWD/target/release/libricemath_nbody_capi.so"
[ -f "$lib" ] || fail "the C library was not built: $lib"

# The replay data is in tests/fixtures and tests/data; the Java tests read the same files.
out=target/kotlin
rm -rf "$out/java" "$out/classes" "$out/example"
mkdir -p "$out/java" "$out/classes" "$out/example"

echo "Kotlin: compile the Java classes and the Kotlin package with its tests"
javac --release 22 -d "$out/java" java/src/main/java/com/ricemath/nbody/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
  kotlin/src/main/kotlin/com/ricemath/nbody/kotlin/*.kt kotlin/src/test/kotlin/*.kt
cp="$out/classes:$out/java:$stdlib"
run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.nbody.lib="$lib" -cp "$cp" "$@"
}

for name in coverage replay errors page; do
  echo "Kotlin: test $name"
  run TestMainKt "$name"
done

echo "Kotlin: the example of the page"
python3 -I - "$out/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path("kotlin/README.md").read_text()
section = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```kotlin\n(.*?)```", section, re.DOTALL)
want = re.search(r"```text\n(.*?)```", section, re.DOTALL)
if not code or not want:
    sys.exit("Kotlin gate: the page has no example or no output block")
Path(sys.argv[1], "Example.kt").write_text(code[1])
Path(sys.argv[1], "expected.txt").write_text(want[1])
PY
kotlinc -Werror -jvm-target 22 -cp "$out/classes:$out/java" -d "$out/example" "$out/example/Example.kt"
run_example() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.nbody.lib="$lib" \
    -cp "$out/example:$cp" ExampleKt
}
run_example > "$out/example/actual.txt"
diff -u "$out/example/expected.txt" "$out/example/actual.txt" || fail "the output of the example differs from the page"
echo "Kotlin: gate passed"
