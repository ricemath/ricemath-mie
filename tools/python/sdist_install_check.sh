#!/usr/bin/env bash
# Install the pyrmathmie source package in a new virtual environment and run the replay on it.
# Usage: sdist_install_check.sh <folder with the .tar.gz> <native results file>
# The source package holds no built C library: the ctypes layer must load the exports from the
# file of the pyo3 module. RICEMATH_MIE_LIB and PYTHONPATH are unset.
set -euo pipefail

[ "$#" -eq 2 ] || { echo "usage: $0 <sdist folder> <results file>" >&2; exit 2; }
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
[ -s "$results" ] || { echo "sdist check: results file missing or empty: $results" >&2; exit 1; }
shopt -s nullglob
archives=("$sdist_dir"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "sdist check: need exactly one .tar.gz in $sdist_dir" >&2; exit 1; }
archive="${archives[0]}"

work="$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")"
cleanup() { python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$work"; }
trap cleanup EXIT

unset RICEMATH_MIE_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"

offline=(--offline)
[ "${CARGO_NET_OFFLINE:-}" != "false" ] || offline=()

if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --no-deps --no-build-isolation "$archive"
else
  # maturin is only a program: unpack the archive, build the wheel in it, install that wheel.
  python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' \
    "$archive" "$work/src"
  (cd "$work/src"/*/ && maturin build --release "${offline[@]}" --interpreter "$py" --out "$work/wheels")
  "$py" -m pip install --no-deps --no-index --find-links "$work/wheels" pyrmathmie
fi

mkdir -p "$work/run"
cd "$work/run"
"$py" -I - <<'PY'
import importlib.util
import pathlib
import sys

spec = importlib.util.find_spec("pyrmathmie")
package = pathlib.Path(spec.origin).parent
if (package / "_lib").exists():
    sys.exit(f"sdist check: _lib/ exists in the install: {package / '_lib'}")
module = importlib.util.find_spec("pyrmathmie._native_pyo3").origin
from pyrmathmie._native import LIB  # noqa: E402

loaded = pathlib.Path(LIB._name).resolve()
if loaded != pathlib.Path(module).resolve():
    sys.exit(f"sdist check: the ctypes layer loaded {loaded}, not the module file {module}")
print(f"sdist check: ctypes layer loaded the module file {loaded.name}")
PY
"$py" "$root/python/tests/run_wheel_replay.py" "$root" "$results"
