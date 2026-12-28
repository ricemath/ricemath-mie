#!/usr/bin/env bash
# The Visual Basic gate: build the C library, build both projects, run the tests and the page example.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"
[ "$here" = "${BASH_SOURCE[0]}" ] && here=.
cd "$here/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
echo "== Visual Basic package"
cargo build --release --offline --locked -p ricemath-mie-capi
LIB="$PWD/target/release/libricemath_mie_capi.so"
test -f "$LIB"
mkdir -p target/vb
cargo run --offline --locked --quiet -p ricemath-mie-wasm --example fixture_results > target/vb/fixture_results.tsv
cargo run --offline --locked --quiet -p ricemath-mie-wasm --example fixture_results -- --excel > target/vb/extended_results.tsv
NOSRC="$PWD/target/vb/nosrc"
mkdir -p "$NOSRC"
for project in vb/example/Example.vbproj vb/tests/RiceMath.Mie.Vb.Tests.vbproj; do
  dotnet build "$project" -c Release --nologo -v quiet -warnaserror -p:RestoreSources="$NOSRC"
done
EXAMPLE=target/vb/bin/Example/Release/net10.0/RiceMath.Mie.Vb.Example.dll
TESTS=target/vb/bin/RiceMath.Mie.Vb.Tests/Release/net10.0/RiceMath.Mie.Vb.Tests.dll
RICEMATH_MIE_LIB="$LIB" dotnet "$TESTS" target/vb/fixture_results.tsv target/vb/extended_results.tsv \
  tests/data/uncertain_reference.tsv vb/README.md
# Each example of the page: the output of the program must equal the output block of the page.
for name in complete error uncertain warning; do
  RICEMATH_MIE_LIB="$LIB" dotnet "$EXAMPLE" "$name" > "target/vb/example_$name.txt"
  python3 -I - "$name" <<'PY'
import re
import sys
from pathlib import Path

name = sys.argv[1]
page = Path("vb/README.md").read_text(encoding="utf-8")
match = re.search(r"<!-- output of the " + name + r" example -->\n```text\n(.*?)```", page, re.DOTALL)
if not match:
    sys.exit(f"vb page misses the output of the {name} example")
actual = Path(f"target/vb/example_{name}.txt").read_text(encoding="utf-8")
if match.group(1) != actual:
    sys.exit(f"vb page output differs for the {name} example:\n{actual}")
print(f"page example {name}: OK")
PY
done
echo "Visual Basic: OK"
