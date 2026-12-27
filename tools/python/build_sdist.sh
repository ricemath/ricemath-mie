#!/usr/bin/env bash
# Build the source package of python/ into OUT. The root crate brings LICENSE-MIT, LICENSE-APACHE
# and NOTICE into the package; python/ must not add its copies too, or maturin fails with
# "already added". So the copies in python/ are moved to a temporary folder while maturin runs,
# and moved back on exit, also after a failure.
# Usage: bash tools/python/build_sdist.sh OUT   (MATURIN="python -m maturin" selects the maturin command)
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
mkdir -p "$1"
out="$(cd "$1" && pwd)"
hold="$(mktemp -d)"
restore() {
  for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
    if [ -e "$hold/$name" ]; then mv "$hold/$name" "$root/python/$name"; fi
  done
  rmdir "$hold"
}
trap restore EXIT
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -e "$root/python/$name" ]; then mv "$root/python/$name" "$hold/$name"; fi
done
cd "$root/python"
${MATURIN:-maturin} sdist --out "$out"
