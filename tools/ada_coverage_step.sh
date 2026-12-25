#!/usr/bin/env bash
# Gate step: every function with an uncertainty form in the C header has one in ada/.
# Extra arguments (--include-dir, --ada-dir) go to the program; tests use them on a copy.
# Exits 1 when a form is missing; the gate then stops before GATE GREEN.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"
if ! python3 -I "$here/ada_uncertainty_coverage.py" --check "$@"; then
  echo "gate: ERROR: a function with an uncertainty form has no Ada form (names above)" >&2
  exit 1
fi
