#!/usr/bin/env bash
# The Kotlin package: build, replay, coverage, errors, page and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java python3; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Kotlin: $tool is not installed" >&2; exit 1; }
done
STDLIB="$(dirname "$(dirname "$(readlink -f "$(command -v kotlinc)")")")/lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "Kotlin: kotlin-stdlib.jar is not in $(dirname "$STDLIB")" >&2; exit 1; }

python3 -I tools/gen_kotlin.py --check

OUT=target/kotlin
LIB="$PWD/target/release/libricemath_mie_capi.so"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/test" "$OUT/example"
cargo build --release --offline --locked -p ricemath-mie-capi
javac --release 22 -Xlint:all -Werror -d "$OUT/java" java/src/main/java/com/ricemath/mie/*.java
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" kotlin/src/main/kotlin/com/ricemath/mie/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/test" kotlin/src/test/kotlin/TestMain.kt

# The same replay data as the Java step: the fixture streams are written here, not read from an earlier step.
cargo run --offline --locked -j 2 --quiet -p ricemath-mie-wasm --example fixture_results > "$OUT/fixture_results.tsv"
cargo run --offline --locked -j 2 --quiet -p ricemath-mie-wasm --example fixture_results -- --excel > "$OUT/extended_results.tsv"

CP="$OUT/java:$OUT/classes:$OUT/test:$STDLIB"
run() { java --enable-native-access=ALL-UNNAMED -Dricemath.mie.lib="$LIB" -cp "$CP" TestMainKt "$@"; }
run coverage
run errors
run page
run replay "$OUT/fixture_results.tsv" "$OUT/extended_results.tsv" tests/data/uncertain_reference.tsv

# The example of the page: take the program and its output from the page, run it and compare.
python3 -I - "$OUT/example" <<'PY'
import re
import sys
from pathlib import Path

page = Path("kotlin/README.md").read_text(encoding="utf-8")
code = re.search(r"Save this complete program as `Example.kt`.*?```kotlin\n(.*?)```", page, re.S)
want = re.search(r"\nOutput:\n\n```text\n(.*?)```", page, re.S)
if not code or not want:
    sys.exit("Kotlin: the page has no example or no output")
Path(sys.argv[1], "Example.kt").write_text(code[1], encoding="utf-8")
Path(sys.argv[1], "expected.txt").write_text(want[1], encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/example/out" "$OUT/example/Example.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.mie.lib="$LIB" \
  -cp "$OUT/java:$OUT/classes:$OUT/example/out:$STDLIB" ExampleKt > "$OUT/example/actual.txt"
diff "$OUT/example/expected.txt" "$OUT/example/actual.txt"
echo "Kotlin: package tests and the example of the page passed"
