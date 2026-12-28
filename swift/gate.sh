#!/usr/bin/env bash
# Build the C library, build the Swift package, run its tests and the example of the page.
set -euo pipefail
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."

python3 -I tools/gen_swift.py --check
cargo build --release --offline --locked -p ricemath-mie-capi
mkdir -p target/swift
LIB="$PWD/target/release"
test -f "$LIB/libricemath_mie_capi.so"
FLAGS=(--package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$LIB" -Xlinker -rpath -Xlinker "$LIB")

swift test "${FLAGS[@]}" 2>&1 | tee target/swift/test.log
last=$(grep -E "Executed [0-9]+ tests?," target/swift/test.log | tail -n 1 || true)
count=$(sed -E 's/.*Executed ([0-9]+) tests?,.*/\1/' <<<"$last")
if ! [[ "$count" =~ ^[0-9]+$ ]] || [ "$count" -lt 1 ]; then
  echo "swift gate: no XCTest test ran" >&2
  exit 1
fi
if grep -Eq "with [0-9]+ tests? skipped|, with [1-9][0-9]* failures?" <<<"$last"; then
  echo "swift gate: a test was skipped or failed: $last" >&2
  exit 1
fi
if grep -Eiq "SKIPPED|XCTSkip" target/swift/test.log; then
  echo "swift gate: the test log has a skip" >&2
  exit 1
fi

# The example and its output come from the page. The program of the package must match the page.
python3 -I - <<'PY'
import re
from pathlib import Path

text = Path("swift/README.md").read_text(encoding="utf-8").split("\n## Quick start\n", 1)[-1]
text = text.split("\n## ", 1)[0]
code = re.search(r"```swift\n(.*?)```", text, re.DOTALL)
out = re.search(r"\nOutput:\n\n```text\n(.*?)```", text, re.DOTALL)
if not code or not out:
    raise SystemExit("swift gate: the page has no example or no output block")
Path("target/swift/page_example.swift").write_text(code[1], encoding="utf-8")
Path("target/swift/page_output.txt").write_text(out[1], encoding="utf-8")
PY
diff -u target/swift/page_example.swift swift/Sources/RiceMathMieExample/main.swift
swift build "${FLAGS[@]}" --product RiceMathMieExample
"$PWD/target/swift/debug/RiceMathMieExample" > target/swift/example_output.txt
diff -u target/swift/page_output.txt target/swift/example_output.txt
echo "swift gate: $count tests and the example of the page agree"
