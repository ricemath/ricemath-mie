#!/usr/bin/env bash
# The PHP gate: generated files, syntax, tests and the page examples.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"
[ "$here" = "${BASH_SOURCE[0]}" ] && here=.
cd "$here/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
echo "== PHP package"
if ! php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);'; then
  echo "PHP: version $(php -r 'echo PHP_VERSION;') is older than 8.2"
  exit 1
fi
if ! php -d ffi.enable=1 -r 'exit(extension_loaded("ffi") ? 0 : 1);'; then
  echo "PHP: the extension ffi is not loaded"
  exit 1
fi
python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-mie-capi
LIB="$PWD/target/release/libricemath_mie_capi.so"
test -f "$LIB"
mkdir -p target/php
cargo run --offline --locked --quiet -p ricemath-mie-wasm --example fixture_results > target/php/fixture_results.tsv
cargo run --offline --locked --quiet -p ricemath-mie-wasm --example fixture_results -- --excel > target/php/extended_results.tsv
find php -name '*.php' -print0 | while IFS= read -r -d '' file; do php -l "$file" > /dev/null; done
run() { RICEMATH_MIE_LIB="$LIB" php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=stderr "$@"; }
run php/tests/coverage.php
run php/tests/replay.php target/php/fixture_results.tsv target/php/extended_results.tsv tests/data/uncertain_reference.tsv
run php/tests/errors.php
run php/tests/loader.php success
RICEMATH_MIE_LIB=/nonexistent/ignored.so LD_LIBRARY_PATH="$PWD/target/release" \
  php -d ffi.enable=1 -d error_reporting=-1 php/tests/loader.php success
RICEMATH_MIE_LIB=/nonexistent/missing.so php -d ffi.enable=1 -d error_reporting=-1 php/tests/loader.php failure
run php/tests/page.php
echo "PHP: OK"
