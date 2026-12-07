#!/usr/bin/env bash
# Build the WebAssembly module and stage it with the licence files in wasm/js/ for `npm pack`.
# The copied files are git-ignored; never commit them.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cargo build --release --locked --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_mie_wasm.wasm" "$root/wasm/js/mie.wasm"
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$file" "$root/wasm/js/$file"
done
echo "staged: wasm/js/mie.wasm wasm/js/LICENSE-MIT wasm/js/LICENSE-APACHE wasm/js/NOTICE"
