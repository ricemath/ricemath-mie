#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "${BASH_SOURCE[0]%/*}/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
# A test that needs another program fails in the gate when that program is missing.
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed target
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r target; do
    [ "$target" != "$1" ] || return 0
  done <<< "$installed"
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove \
  python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "shared number crate snapshot"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
uses_pattern='^[[:space:]]*(-[[:space:]]+)?uses:'
pin_pattern='^[[:space:]]*(-[[:space:]]+)?uses: [A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[[:xdigit:]]{40} # [^[:space:]].*$'
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ $uses_pattern && ! "$line" =~ $pin_pattern ]]; then
      fail "workflow action is not pinned by full commit hash: $workflow: $line"
    fi
  done < "$workflow"
done

step "action pins: no known-bad publish pin, every uses sha is 40 lowercase hex (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "wheels.yml: py-v tag trigger, publish job with trusted publishing (standard-library check)"
python3 -I tools/check_wheels_workflow.py
python3 -I tools/check_wheels_workflow.py --self-test

step "npm.yml: tag npm-v* publish with environment npm, manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "release-ci.yml: each cross test step of job emulated has the settings file, native runner for s390x and powerpc64le (standard-library check)"
python3 -I tools/check_cross_settings.py --self-test
python3 -I tools/check_cross_settings.py .github/workflows/release-ci.yml .github/cross.toml

step "user pages: shared plain words and page structure"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "Repository basics: files, one version, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "Python package version equals the crate version (standard-library check)"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "third-party notices: NOTICE holds the licence text of each compiled crate (standard-library check)"
python3 -I tools/third_party_notices.py --check
python3 -I tools/check_notice_copies.py

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import sys
from pathlib import Path


def fail(message):
    print(f"gate: ERROR: {message}", file=sys.stderr)
    raise SystemExit(1)


def scalars(text, key):
    prefix = key + ":"
    found = []
    for raw in text.splitlines():
        line = raw.strip()
        if line.startswith("- "):
            line = line[2:].strip()
        if not line.startswith(prefix):
            continue
        value = line[len(prefix):].strip()
        if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
            value = value[1:-1]
        found.append(value)
    return found


def one(text, key):
    found = scalars(text, key)
    if len(found) != 1 or found[0] == "":
        fail(f"CITATION.cff: {key} must be present")
    return found[0]


try:
    zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
except (OSError, json.JSONDecodeError) as exc:
    fail(f".zenodo.json: {exc}")
try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
except OSError as exc:
    fail(f"CITATION.cff: {exc}")

if not isinstance(zenodo, dict):
    fail(".zenodo.json: must be a JSON object")
if one(citation, "cff-version") != "1.2.0":
    fail("CITATION.cff: cff-version must be 1.2.0")
title = one(citation, "title")
if scalars(citation, "license") != ["MIT OR Apache-2.0"]:
    fail('CITATION.cff: license must be "MIT OR Apache-2.0"')
for key in ("orcid", "doi", "date-released"):
    for value in scalars(citation, key):
        if value != "":
            fail(f"CITATION.cff: {key} must be absent or empty")
if zenodo.get("title") != title:
    fail(".zenodo.json: title must equal the title of CITATION.cff")
if zenodo.get("license") != "MIT OR Apache-2.0":
    fail(".zenodo.json: license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    if zenodo.get(key) != "":
        fail(f".zenodo.json: {key} must be empty")
creators = zenodo.get("creators")
if not isinstance(creators, list) or not creators:
    fail(".zenodo.json: creators must be a non-empty list")
for creator in creators:
    if not isinstance(creator, dict) or creator.get("orcid") != "":
        fail(".zenodo.json: creator orcid must be empty")
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

LIMIT = 5_000_000
ROOT_FILES = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
              "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
              "CITATION.cff")
FOLDERS = ("src/", "tests/", "examples/")
# Paths outside the release files that a test reads (Cargo.toml `include`); a folder ends in "/".
EXTRA = ("docs/metadata.toml", "docs/validation-report.json", "docs/guide/",
         "docs/sverif/report.md", "docs/sverif/dod.md", "docs/sverif/followups.md",
         "tools/lint/check_fn_docs.py", "PLAN.md", "spec/", "docs/c-api.md", "docs/excel.md",
         "docs/excel-xll.md", "docs/go.md", "docs/matlab.md", "docs/perl.md", "docs/python.md",
         "docs/wasm.md", "tools/oracle/gen_fixtures.py",
         "docs/uncertainty-scope.md", "capi/include/ricemath_mie.h")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")


def fail(message):
    print(f"gate: ERROR: crates.io package: {message}", file=sys.stderr)
    raise SystemExit(1)


def allowed(path):
    if path in ROOT_FILES or path.startswith(FOLDERS):
        return True
    return any(path == e or (e.endswith("/") and path.startswith(e)) for e in EXTRA)


try:
    done = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                          capture_output=True, text=True, check=False)
except OSError as exc:
    fail(f"cargo package --list did not run: {exc}")
if done.returncode != 0:
    fail(f"cargo package --list failed (exit {done.returncode}): {done.stderr.strip()}")
paths = [line.strip() for line in done.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"path is not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required file is not in the package: {path}")
fd, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(fd)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.unlink(archive)
if size > LIMIT:
    fail(f"gzip archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, gzip archive {size} bytes")
PY

step "crates.io package: unpack it in an empty folder and run its tests with a PATH of build tools only"
# The core crate is not on crates.io yet: cargo takes it from the checked copy through --config, and the copy
# in the unpacked folder exists only for this test.
PKG_CONFIG="patch.crates-io.ricemath-core.path=\"$PWD/vendor/generated/num-core\""
cargo package --no-verify --allow-dirty --offline --config "$PKG_CONFIG"
set -- target/package/ricemath-mie-*.crate
test "$#" -eq 1 && test -f "$1" || fail "expected exactly one ricemath-mie .crate file in target/package"
PKG_TMP=$(mktemp -d)
mkdir "$PKG_TMP/unpacked" "$PKG_TMP/bin"
tar -xzf "$1" -C "$PKG_TMP/unpacked"
set -- "$PKG_TMP"/unpacked/ricemath-mie-*
test "$#" -eq 1 && test -d "$1" || fail "the package did not unpack to one folder"
PKG_DIR=$1
mkdir -p "$PKG_DIR/vendor/generated"
cp -R vendor/generated/num-core "$PKG_DIR/vendor/generated/num-core"
for tool in cargo rustc cc gcc ld as ar; do
  tool_path=$(command -v "$tool") || fail "build tool is missing: $tool"
  ln -s "$tool_path" "$PKG_TMP/bin/$tool"
done
PKG_REPO=$PWD
# A fresh target folder: a test binary of an earlier unpacked folder has its path inside it.
rm -rf "$PKG_REPO/target/package-test"
(cd "$PKG_DIR" && PATH="$PKG_TMP/bin" CARGO_TARGET_DIR="$PKG_REPO/target/package-test" \
  cargo test --offline --config "$PKG_CONFIG") 2>&1 | tee "$PKG_TMP/test.log"
test "${PIPESTATUS[0]}" -eq 0 || fail "the tests of the unpacked package failed"
PKG_RAN=$(grep -E '^test result: ok\. [0-9]+ passed' "$PKG_TMP/test.log" | awk '{n += $4} END {print n + 0}')
test "$PKG_RAN" -gt 0 || fail "no test ran in the unpacked package"
echo "unpacked package: $PKG_RAN tests passed"

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "each public function has its source entry and method section (standard-library check)"
python3 -I tools/bibliography.py --check

step "each public function has its rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
# Two lines: in an `a && b` list `set -e` ignores a failure of `a`.
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test

step "C lint v1"
C_INC="-I capi/include"
C_HEADERS="capi/include/*.h"
C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then
  echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do
    gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes \
      -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference \
      -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null
  done
  for h in $C_HEADERS; do
    echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -
    echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -
  done
  if [ -f capi/tests/smoke.c ]; then
    gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC \
      capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm \
      -o target/release/lint-asan
    target/release/lint-asan > /dev/null
  fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr \
    --std=c99 --quiet $C_INC $C_FILES
fi

step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then
  echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do
    node --check "$f"
  done
fi
WASM_JS=$(find wasm/js -name '*.js' 2>/dev/null | sort || true)
if [ -n "$WASM_JS" ]; then
  tsc -p tools/lint/tsconfig.lint.json
fi

step "Python: package name prefix is pyrmath"
# The old prefix is written in two parts so this file does not name it; case-sensitive.
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
PY_FILES=$(find tools tests -name '*.py' | sort)
# shellcheck disable=SC2086
ruff check --config tools/lint/ruff-baseline.toml $PY_FILES

step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do
  bash -n "$f"
done

step "Fortran: every function of the header is bound (fortran/)"
for name in $(grep -oE '\brm_mie_[a-z0-9_]+\(' capi/include/ricemath_mie.h | tr -d '(' | sort -u); do
  tr -d ' &\n' < fortran/src/ricemath_mie_c.f90 | grep -F "name=\"$name\"" >/dev/null ||
    fail "Fortran binding lacks $name"
done

step "Fortran: fpm tests and example (fortran/)"
require_tool gfortran
require_tool fpm
cargo build --offline --locked $J --release -p ricemath-mie-capi
mkdir -p target/fortran
cargo run --offline --locked $J --quiet -p ricemath-mie-wasm --example fixture_results > target/fortran/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-mie-wasm --example fixture_results -- --excel > target/fortran/extended_results.tsv
for action in test "run --example"; do
  # $action is split into the fpm command and its option.
  LD_LIBRARY_PATH="$PWD/target/release" \
    RICEMATH_MIE_RESULTS="$PWD/target/fortran/fixture_results.tsv:$PWD/target/fortran/extended_results.tsv" \
    fpm $action --directory fortran --flag "-Wall -Werror" --link-flag "-L$PWD/target/release"
done

step "COBOL: every function of the header is called (cobol/)"
for name in $(grep -oE '\brm_mie_[a-z0-9_]+\(' capi/include/ricemath_mie.h | tr -d '(' | sort -u); do
  case "$name" in
    rm_mie_error_kind|rm_mie_error_kind_name|rm_mie_version) continue ;;
  esac
  grep -qF "\"$name\"" cobol/test/replay.cob || fail "COBOL replay lacks $name"
done

step "COBOL: GnuCOBOL 3 or later builds and runs the tests and the example (cobol/)"
require_tool cobc
cobc --version | head -n 1 | grep -qE 'GnuCOBOL\) [3-9]\.' || fail "cobc is not GnuCOBOL 3 or later"
cargo build --offline --locked $J --release -p ricemath-mie-capi
mkdir -p target/cobol
cargo run --offline --locked $J --quiet -p ricemath-mie-wasm --example fixture_results > target/cobol/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-mie-wasm --example fixture_results -- --excel > target/cobol/extended_results.tsv
for program in test/replay test/errors test/uncertainty example/fog example/uncertain example/functions; do
  cobc -x -free -fstatic-call -I cobol/copy -o "target/cobol/$(basename "$program")" "cobol/$program.cob" \
    -L"$PWD/target/release" -lricemath_mie_capi
  LD_LIBRARY_PATH="$PWD/target/release" \
    RICEMATH_MIE_RESULTS="$PWD/target/cobol/fixture_results.tsv:$PWD/target/cobol/extended_results.tsv" \
    "target/cobol/$(basename "$program")"
done

step "cargo test"
cargo test --offline --locked $J --workspace
step "README examples with a target folder that is not named target"
CARGO_TARGET_DIR=target/examples-alt-folder cargo test --offline --locked $J --test doc_examples readme_examples_print_the_shown_result

step "validation report matches docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "batch benchmark document and README checks"
cargo test --offline --locked $J --bench batch
cargo test --offline --locked $J --bench plain_calls

step "cargo test --features simd (AVX2 kernels and the forced scalar kernel)"
cargo test --offline --locked $J --features simd --test batch
cargo clippy --offline --locked $J --features simd --all-targets -- -D warnings

step "ARM64 SIMD prerequisite regression tests"
node --test tests/gate_neon.mjs

step "ARM64 SIMD prerequisites"
ARM64_QEMU=qemu-aarch64
if ! command -v "$ARM64_QEMU" >/dev/null 2>&1; then
  ARM64_QEMU=qemu-aarch64-static
fi
for tool in "$ARM64_QEMU" aarch64-linux-gnu-gcc; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu; do
  require_target "$target"
done
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
ARM64_SYSROOT=$(aarch64-linux-gnu-gcc -print-sysroot)
if [ "$ARM64_SYSROOT" = / ]; then
  ARM64_SYSROOT=/usr/aarch64-linux-gnu
fi
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$ARM64_QEMU -L $ARM64_SYSROOT"
step "ARM64 NEON clippy and batch tests"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "pyo3 module: keep.rs lists every exported C function"
python3 -I tools/gen_keep.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-mie-capi
step "languages: each language has each function of the C header"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_mie_capi.so
mkdir -p target/capi
step "C library: parts list, pkg-config file and an example built with its flags"
SBOM_TMP=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-mie-capi "$SBOM_TMP/capi.cdx.json"
test -s "$SBOM_TMP/capi.cdx.json"
mkdir -p "$SBOM_TMP/pkg/include" "$SBOM_TMP/pkg/lib"
cp capi/include/*.h "$SBOM_TMP/pkg/include/"
cp target/release/libricemath_mie_capi.so "$SBOM_TMP/pkg/lib/"
python3 -I tools/c_pkg_config.py "$SBOM_TMP/pkg" ricemath_mie_capi
PKG_CONFIG_PATH="$SBOM_TMP/pkg/lib/pkgconfig" pkg-config --exists ricemath_mie_capi
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c \
  $(PKG_CONFIG_PATH="$SBOM_TMP/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_mie_capi) \
  -o "$SBOM_TMP/example"
LD_LIBRARY_PATH="$SBOM_TMP/pkg/lib" "$SBOM_TMP/example" >/dev/null
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c \
  target/release/libricemath_mie_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: C99 propagate test and C++ header-order test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/propagate.c \
  target/release/libricemath_mie_capi.a -ldl -lpthread -lm -o target/capi/propagate
target/capi/propagate
step "C library: C99 measured _u test"
cc -std=c99 -D_POSIX_C_SOURCE=200809L -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/measured.c \
  target/release/libricemath_mie_capi.a -ldl -lpthread -lm -o target/capi/measured
target/capi/measured
g++ -std=c++11 -Wall -Werror -I capi/include capi/tests/types.cpp -o target/capi/types
target/capi/types
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-mie-capi --lib --crate-type staticlib \
  --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_mie_capi.a
step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c \
  target/release/libricemath_mie_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c \
  -L target/release -lricemath_mie_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual
step "Java: Java 22 FFM binding, replay, coverage and javadoc"
for tool in java javac javadoc jar; do
  require_tool "$tool"
done
mkdir -p target/java/classes target/java/test-classes
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/mie/*.java
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/test-classes java/src/test/java/com/ricemath/mie/*.java
javadoc -quiet -Xdoclint:all -Werror -d target/java/javadoc java/src/main/java/com/ricemath/mie/*.java
cargo run --offline --locked $J --quiet -p ricemath-mie-wasm --example fixture_results > target/java/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-mie-wasm --example fixture_results -- --excel > target/java/extended_results.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.mie.lib="$PWD/target/release/libricemath_mie_capi.so" \
  -cp target/java/classes:target/java/test-classes com.ricemath.mie.BindingTest \
  target/java/fixture_results.tsv target/java/extended_results.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.mie.lib="$PWD/target/release/libricemath_mie_capi.so" \
  -cp target/java/classes:target/java/test-classes com.ricemath.mie.PageTest
java --enable-native-access=ALL-UNNAMED -Dricemath.mie.lib="$PWD/target/release/libricemath_mie_capi.so" \
  -cp target/java/classes:target/java/test-classes com.ricemath.mie.UncertainTest
java --enable-native-access=ALL-UNNAMED -Dricemath.mie.lib="$PWD/target/release/libricemath_mie_capi.so" \
  -cp target/java/classes:target/java/test-classes com.ricemath.mie.OverloadTest
java --enable-native-access=ALL-UNNAMED -Dricemath.mie.lib="$PWD/target/release/libricemath_mie_capi.so" \
  -cp target/java/classes:target/java/test-classes com.ricemath.mie.ReplayTest tests/data/uncertain_reference.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.mie.lib="$PWD/target/release/libricemath_mie_capi.so" \
  -cp target/java/classes:target/java/test-classes com.ricemath.mie.CompatTest
RICEMATH_MIE_LIB="$PWD/target/release/libricemath_mie_capi.so" \
  java --enable-native-access=ALL-UNNAMED -cp target/java/classes:target/java/test-classes com.ricemath.mie.LoaderTest success
RICEMATH_MIE_LIB=/nonexistent/ignored.so \
  java --enable-native-access=ALL-UNNAMED -Dricemath.mie.lib="$PWD/target/release/libricemath_mie_capi.so" \
  -cp target/java/classes:target/java/test-classes com.ricemath.mie.LoaderTest success
java --enable-native-access=ALL-UNNAMED -Dricemath.mie.lib=/nonexistent/missing.so \
  -cp target/java/classes:target/java/test-classes com.ricemath.mie.LoaderTest failure
env -u RICEMATH_MIE_LIB java --enable-native-access=ALL-UNNAMED -Djava.library.path="$PWD/target/release" \
  -cp target/java/classes:target/java/test-classes com.ricemath.mie.LoaderTest success

env -u RICEMATH_MIE_LIB java --enable-native-access=ALL-UNNAMED -Djava.library.path=/nonexistent \
  -cp target/java/classes:target/java/test-classes com.ricemath.mie.LoaderTest failure
java --enable-native-access=ALL-UNNAMED -Dricemath.mie.lib="$PWD/target/release/libricemath_mie_capi.so" \
  -cp target/java/classes:target/java/test-classes com.ricemath.mie.LoaderTest packaged
step "Java: jar with the library for this platform, replay from the jar, pom.xml"
python3 -I - java/pom.xml Cargo.toml <<'PY'
import re, sys
import xml.etree.ElementTree as ET
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse(sys.argv[1]).getroot()
def text(path):
    node = root.find(path, ns)
    return (node.text or "").strip() if node is not None else ""
for field in ("groupId", "artifactId", "version", "name", "description", "url"):
    assert text("m:" + field), "pom.xml lacks " + field
assert text("m:groupId") == "com.ricemath" and text("m:artifactId") == "ricemath-mie"
assert text("m:url") == "https://ricemath.com"
assert len(root.findall("m:licenses/m:license/m:name", ns)) == 2, "pom.xml needs both licences"
assert root.find("m:developers/m:developer", ns) is not None, "pom.xml lacks a developer"
assert text("m:scm/m:url") and text("m:scm/m:connection"), "pom.xml lacks scm"
assert root.find("m:dependencies", ns) is None, "pom.xml lists a dependency"
cargo = re.search(r'^version = "([^"]+)"', open(sys.argv[2]).read(), re.M).group(1)
assert text("m:version") == cargo, "pom.xml version %s differs from Cargo.toml %s" % (text("m:version"), cargo)
PY
JAR_PLATFORM=$(java -XshowSettings:properties -version 2>&1 | awk -F' = ' '
  /os.name/ {os=tolower($2)} /os.arch/ {arch=$2}
  END {sub(/.*linux.*/,"linux",os); sub(/.*(mac|darwin).*/,"macos",os); sub(/.*windows.*/,"windows",os);
       if (arch=="amd64") arch="x86_64"; if (arch=="arm64") arch="aarch64"; print os "-" arch}')
rm -rf target/java/jarroot
mkdir -p "target/java/jarroot/native/$JAR_PLATFORM"
cp target/release/libricemath_mie_capi.so "target/java/jarroot/native/$JAR_PLATFORM/"
jar --create --file target/java/ricemath-mie.jar -C target/java/classes . -C target/java/jarroot native
env -u RICEMATH_MIE_LIB -u LD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED -Djava.library.path=/nonexistent \
  -cp target/java/ricemath-mie.jar:target/java/test-classes com.ricemath.mie.BindingTest \
  target/java/fixture_results.tsv target/java/extended_results.tsv

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-mie-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_mie_wasm.wasm target/wasm/ricemath_mie_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_mie_wasm.wasm
RICEMATH_MIE_WASM="$PWD/target/wasm/ricemath_mie_wasm.wasm" node --test wasm/tests/uncertain.mjs
cargo run --offline --locked $J --quiet -p ricemath-mie-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_mie_wasm.wasm < target/wasm/fixture_results.tsv
step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_mie_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual
node --test wasm/tests/readme.mjs
step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: pyo3 module pyrmathmie._native_pyo3 builds; its error tests pass"
# python/pyo3 is its own Cargo package (not a workspace member). The tests add target/pyo3/pyrmathmie
# to the pyrmathmie package path, so `import pyrmathmie._native_pyo3` finds the module built here.
PYO3_PYTHON=python3 cargo build --offline $J --release --manifest-path python/pyo3/Cargo.toml \
  --target-dir target/pyo3-build
mkdir -p target/pyo3/pyrmathmie
cp target/pyo3-build/release/lib_native_pyo3.so target/pyo3/pyrmathmie/_native_pyo3.abi3.so
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_MIE_LIB="$PWD/target/release/libricemath_mie_capi.so" python3 -m pytest -q -p no:cacheprovider python/tests/test_pyo3_errors.py
step "Python: maturin wheel build (pyo3 module and ctypes layer), install and replay"
# Not a skip: the gate allows only repository-presence skips, and this step must run.
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing (the wheel step builds with it)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-mie-wasm --example fixture_results > target/python/fixture_results.tsv
rm -rf target/wheels target/wheel-venv target/wheel-run
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
(cd python && maturin build --release --offline --locked --interpreter python3 \
  --target-dir ../target/pyo3-build --out ../target/wheels)
test "$(find target/wheels -name '*.whl' | wc -l)" -eq 1
WHEEL="$(find target/wheels -name 'pyrmathmie-0.1.2-cp311-abi3-*.whl')"
test -n "$WHEEL"
# The wheel carries the licence files and NOTICE, each equal to the root file (standard-library check).
python3 -I - "$WHEEL" <<'PY'
import sys
import zipfile
from pathlib import Path

with zipfile.ZipFile(sys.argv[1]) as wheel:
    names = wheel.namelist()
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        hits = [n for n in names if n.endswith(".dist-info/licenses/" + name)]
        if len(hits) != 1:
            sys.exit(f"gate: ERROR: wheel lacks one licenses/{name}: {hits}")
        if wheel.read(hits[0]) != Path(name).read_bytes():
            sys.exit(f"gate: ERROR: wheel {name} differs from the root {name}")
PY
# Capture the listing first: "zipfile -l | grep -q" lets grep exit early, so zipfile can write into a
# closed pipe (BrokenPipeError in printdir), and pipefail then fails the step.
WHEEL_LISTING="$(python3 -m zipfile -l "$WHEEL")"
grep -q 'pyrmathmie/_native_pyo3\.abi3\.so' <<< "$WHEEL_LISTING"
grep -q 'pyrmathmie/_native\.py' <<< "$WHEEL_LISTING"
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --no-deps --no-index "$WHEEL"
mkdir -p target/wheel-run
(
  cd target/wheel-run
  unset RICEMATH_MIE_LIB PYTHONPATH
  ../wheel-venv/bin/python -c 'import pathlib, sys, pyrmathmie; n = sys.modules.get("pyrmathmie._native_pyo3"); p = pathlib.Path(getattr(n, "__file__", "")).resolve(); sys.exit(0 if pyrmathmie.BACKEND == "pyo3" and "wheel-venv" in p.parts and p.name.startswith("_native_pyo3.") and p.suffix == ".so" else f"pyrmathmie uses {pyrmathmie.BACKEND} from {p}")'
  # The wheel holds no C library, so the ctypes backend case of the replay does not run here.
  PYTHONDONTWRITEBYTECODE=1 RICEMATH_MIE_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
    ../wheel-venv/bin/python -m pytest -q -p no:cacheprovider -k 'not ctypes' "$OLDPWD/python/tests/test_replay.py"
)
step "Python: source package holds the Rust sources and no built library; installs without _lib/ and replays"
rm -rf target/sdist-gate
bash tools/python/build_sdist.sh target/sdist-gate
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  [ -f "python/$name" ] || fail "build_sdist.sh did not put back python/$name"
done
if grep -n 'maturin sdist' .github/workflows/*.yml; then
  fail "a workflow runs maturin sdist directly; use tools/python/build_sdist.sh"
fi
python3 -I - target/sdist-gate <<'PY'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
assert len(archives) == 1, archives
with tarfile.open(archives[0]) as tar:
    names = [m.name.split("/", 1)[1] for m in tar.getmembers() if "/" in m.name]
needed = ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
          "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "Cargo.toml", "Cargo.lock",
          "LICENSE-MIT", "LICENSE-APACHE")
missing = [n for n in needed if n not in names]
assert not missing, f"source package lacks {missing}"
twice = [n for n in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE") if names.count(n) != 1]
assert not twice, f"source package does not hold each licence file once at its root: {twice}"
built = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
assert not built, f"source package holds built files: {built}"
PY
SDIST_START=$SECONDS
bash tools/python/sdist_install_check.sh target/sdist-gate target/python/fixture_results.tsv
test $((SECONDS - SDIST_START)) -lt 120 || fail "the source package check took 2 minutes or more"
step "Python: free-threaded feature of python/pyo3 type-checks with the normal Python"
PYO3_PYTHON=python3 cargo check --offline --no-default-features --features free-threaded \
  --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3-ft
step "Python: package tests under pytest (pyo3 module and ctypes layer over the C library)"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_MIE_LIB="$PWD/target/release/libricemath_mie_capi.so" RICEMATH_MIE_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: worked examples print the shown results"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_MIE_LIB="$PWD/target/release/libricemath_mie_capi.so" \
  python3 -I tools/document_examples.py docs/pages/examples.md
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || fail "$f differs from tests/fixtures/$(basename "$f")"
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then
    printf '%s\n' "$out"
    exit 1
  fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && GOLANGCI_LINT_CACHE="${GOLANGCI_LINT_CACHE:-$OLDPWD/target/golangci-cache}" golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... &&
  CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 &&
  test "$(go list -m)" = ricemath.com/mie &&
  go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"

step "Ada: each uncertainty form of the C header has an Ada form"
bash tools/ada_coverage_step.sh

ADA_OBJ="$PWD/target/ada"
export RICEMATH_ADA_OBJ="$ADA_OBJ"
# The local gnatcheck install is not on the default PATH: put its folder first when it exists.
GNATCHECK_BIN="$HOME/.local/opt/gnatcheck/gate-bin"
if [ -d "$GNATCHECK_BIN" ]; then
  export PATH="$GNATCHECK_BIN:$PATH"
fi
# AUnit is installed system-wide; gprbuild finds it through /usr/share/gpr.
export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
step "Ada: build with warnings as errors (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -P ada/ricemath_mie.gpr -p -q
else
  fail "required tool gprbuild is not installed; install gprbuild for the Ada package"
fi
step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check -P ada/ricemath_mie.gpr
else
  echo "SKIPPED: gnatformat"
fi
step "Ada: gnatcheck"
if command -v gnatcheck >/dev/null 2>&1; then
  # Findings go to gnatcheck.out in the object folder: print them when the tool fails.
  # -from is relative to the project folder (ada/), so the rules file is named without "ada/".
  if ! gnatcheck -P ada/ricemath_mie.gpr -rules -from=gnatcheck.rules; then
    if [ -f "$ADA_OBJ/lib/gnatcheck.out" ]; then cat "$ADA_OBJ/lib/gnatcheck.out"; fi
    fail "gnatcheck reports findings or an unknown rule"
  fi
else
  echo "SKIPPED: gnatcheck"
fi
step "Ada: gnatprove level 2, silver, on the SPARK units"
if command -v gnatprove >/dev/null 2>&1; then
  # No SPARK body exists yet, so gnatprove warns "no checks generated" and exits 1.
  # Accept only that case; any other failure stops the gate.
  if ! prove_out=$(gnatprove -P ada/ricemath_mie.gpr --level=2 --mode=silver -j2 2>&1); then
    printf '%s\n' "$prove_out"
    if [[ "$prove_out" != *"no checks generated by GNATprove"* ]]; then
      exit 1
    fi
  fi
else
  echo "SKIPPED: gnatprove"
fi
step "Ada: AUnit tests for Float and Long_Float"
if command -v gprbuild >/dev/null 2>&1; then
  # With gprbuild installed, a missing AUnit is an error, not a skip.
  gprls -P ada/tests/ricemath_mie_tests.gpr >/dev/null 2>&1 || fail "AUnit is missing (gprls cannot find aunit.gpr; install AUnit)"
  gprbuild -P ada/tests/ricemath_mie_tests.gpr -p -q
  "$ADA_OBJ/tests/run_tests"
else
  fail "required tool gprbuild is not installed; install gprbuild for the Ada package tests"
fi
mapfile -t PERL_FILES < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in "${PERL_FILES[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if ! out=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$out"
      exit 1
    fi
    if [[ "$out" == *WARNING* || "$out" == *ERROR* ]]; then
      printf '%s\n' "$out"
      exit 1
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
while IFS= read -r -d '' f; do
  perl -ne '
    if (/\#\#\s*no\s+critic\b/xms
        && !/\#\#\s+no\s+critic\s+\([A-Za-z]\w*(?:::\w+)+\)\s+--\s+\S/xms) {
      print STDERR "$ARGV:$.: lint exception needs a named policy and -- reason\n";
      exit 1;
    }
  ' "$f"
done < <(find perl -type f -print0)
perlcritic --profile perl/.perlcriticrc "${PERL_FILES[@]}"

step "Perl: perltidy -st shows no change"
for f in "${PERL_FILES[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-mie-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-mie-wasm --example fixture_results > target/perl/fixture_results.tsv
perl_out=$(RICEMATH_MIE_LIB="$PWD/target/release/libricemath_mie_capi.so" RICEMATH_MIE_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t 2>&1) || {
  printf '%s\n' "$perl_out"
  exit 1
}
printf '%s\n' "$perl_out"
# The library and results are set here, so no Perl test may skip.
if [[ "$perl_out" == *skip* ]]; then
  fail "a Perl test skipped under the gate: the library and results must run"
fi

step "Perl: standalone CPAN tarball test outside the repository"
PWD_REPO="$PWD"
ptmp=$(mktemp -d)
mkdir -p "$ptmp/src" "$ptmp/unpack"
cp -R perl/. "$ptmp/src/"
(cd "$ptmp/src" && perl Makefile.PL >/dev/null && make distcheck && make dist >/dev/null)
tar -xzf "$ptmp/src/Math-RiceMath-Mie-v0.1.2.tar.gz" -C "$ptmp/unpack"
(cd "$ptmp/unpack/Math-RiceMath-Mie-v0.1.2" &&
  perl Makefile.PL >/dev/null && RICEMATH_MIE_LIB="$PWD_REPO/target/release/libricemath_mie_capi.so" make test)
rm -rf "$ptmp"

step "R: install the package from a copy and run its tests (r/)"
cargo build --offline --locked $J --release -p ricemath-mie-capi
mkdir -p target/r
cargo run --offline --locked $J --quiet -p ricemath-mie-wasm --example fixture_results > target/r/fixture_results.tsv
PWD_REPO_R="$PWD"
rtmp=$(mktemp -d)
cp -R r "$rtmp/ricemath"
mkdir -p "$rtmp/lib"
RICEMATH_MIE_LIBDIR="$PWD/target/release" RICEMATH_MIE_INCLUDE="$PWD/capi/include" R CMD INSTALL --library="$rtmp/lib" "$rtmp/ricemath" >/dev/null
(cd "$rtmp/ricemath/tests" && R_LIBS="$rtmp/lib" LD_LIBRARY_PATH="$PWD_REPO_R/target/release" RICEMATH_MIE_RESULTS="$PWD_REPO_R/target/r/fixture_results.tsv" Rscript testthat.R)
rm -rf "$rtmp"

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnP --include='*.m' 'mh:ignore_style(?!.* -- \S)' matlab; then
  echo "mh:ignore_style needs ' -- <reason>'"
  exit 1
fi
if grep -rnP --include='*.m' 'pragma Justify(?!\(mh_metric, "[^"]+", "[^"\s][^"]*"\);)' matlab; then
  echo 'pragma Justify needs a reason'
  exit 1
fi
mh_style matlab
mh_lint matlab
mh_metric --ci matlab

step "MATLAB: MEX gateway C lint"
OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow \
  -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef \
  -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$OCT_INC" \
  -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- \
  -std=c99 $M_INC -isystem "$OCT_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr \
  --std=c99 --quiet $M_INC matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
M_START=$SECONDS
cargo build --offline --locked $J --release -p ricemath-mie-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src \
  -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_mie_capi.a \
  -ldl -lpthread -lm -o target/matlab/ricemath_mie_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-mie-wasm --example fixture_results \
  > target/matlab/fixture_results.tsv
RICEMATH_MIE_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui \
  --no-window-system --norc --quiet --eval \
  "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
echo "MATLAB steps: $((SECONDS - M_START)) s in the build and test step"
E_START=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi
require_tool eslint
require_tool prettier
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
  tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly \
    --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
    --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
else
  fail "required JavaScript package @types/node is not installed"
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
# Check that each lint exception names its rule and reason.
while IFS= read -r -d '' f; do
  perl -ne '
    if (/eslint-disable/ && !m{// eslint-disable-next-line [\w@/.-]+(?:,\s*[\w@/.-]+)* -- \S}) {
      print STDERR "$ARGV:$.: lint exception needs a named rule and -- reason\n";
      exit 1;
    }
  ' "$f"
done < <(find excel -type f \( -name '*.ts' -o -name '*.mjs' -o -name '*.js' \) -print0)
if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else
  fail "required JavaScript package typescript-eslint is not installed"
fi
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml is not present"
fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_MIE_WASM="$PWD/target/wasm/ricemath_mie_wasm.wasm" \
  RICEMATH_MIE_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
  node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi
echo "Excel steps: $((SECONDS - E_START)) s"
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_START=$SECONDS
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef
-Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Werror -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-mie-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_LIB="target/$XLL_TARGET/release/libricemath_mie_capi.a"
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" \
  -p ricemath-mie-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 |
  sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_mie.xll
"$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- \
  --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src \
  -isystem "$("$XLL_CC" -print-sysroot)/usr/x86_64-w64-mingw32/include"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 \
  --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-mie-wasm --example fixture_results > target/xll/fixture_results.tsv
# Keep Wine's filesystem links inside the target directory skipped by the Rust example checks.
mkdir -p target/xll/windows-gnu
WINEPREFIX="$PWD/target/xll/windows-gnu/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_mie.xll target/xll/fixture_results.tsv tests/fixtures
echo "XLL steps: $((SECONDS - XLL_START)) s"
step "C#: .NET binding, format, replay, loader and user page"
command -v dotnet >/dev/null || { echo "dotnet is not installed: the C# steps cannot run" >&2; exit 1; }
python3 -I tools/gen_csharp_uncertain.py --check
dotnet build csharp/tests/RiceMath.Mie.Tests.csproj --nologo -v quiet -warnaserror
dotnet format csharp/src/RiceMath.Mie.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.Mie.Tests.csproj --verify-no-changes --no-restore
mkdir -p target/csharp
cargo run --offline --locked $J --quiet -p ricemath-mie-wasm --example fixture_results > target/csharp/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-mie-wasm --example fixture_results -- --excel > target/csharp/extended_results.tsv
CS_TEST=target/csharp/bin/RiceMath.Mie.Tests/Debug/net10.0/RiceMath.Mie.Tests.dll
RICEMATH_MIE_LIB="$PWD/target/release/libricemath_mie_capi.so" dotnet "$CS_TEST" target/csharp/fixture_results.tsv target/csharp/extended_results.tsv
RICEMATH_MIE_LIB="$PWD/target/release/libricemath_mie_capi.so" dotnet "$CS_TEST" loader success
env -u RICEMATH_MIE_LIB LD_LIBRARY_PATH="$PWD/target/release" dotnet "$CS_TEST" loader success
RICEMATH_MIE_LIB=/nonexistent/libricemath_mie_capi.so dotnet "$CS_TEST" loader failure
step "C#: NuGet package for this platform, replay from the package"
bash csharp/pack.sh

step "user text: no plan row, no task name, no task word before a task name (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
