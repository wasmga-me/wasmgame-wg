#!/bin/sh
# Builds all 40 native Rust games in this workspace to freestanding WebAssembly
# modules in games/out/<id>/<id>.wasm with demangled function names.
set -e
cd "$(dirname "$0")"

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo not found" >&2
  exit 1
fi
if ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "wasm32-unknown-unknown target not installed (run: rustup target add wasm32-unknown-unknown)" >&2
  exit 1
fi

cargo build --release --target wasm32-unknown-unknown --workspace

count=0
for dir in */Cargo.toml; do
  g=$(dirname "$dir")
  grep -q cdylib "$dir" || continue
  crate=$(echo "$g" | tr - _)
  in_wasm="target/wasm32-unknown-unknown/release/${crate}.wasm"
  [ -f "$in_wasm" ] || { echo "missing built module $in_wasm" >&2; exit 1; }
  mkdir -p "out/$g"
  python3 ../tools/wasm-names.py "$in_wasm" "out/$g/$g.wasm"
  sz=$(wc -c < "out/$g/$g.wasm")
  printf "built out/%s/%s.wasm (%d bytes)\n" "$g" "$g" "$sz"
  count=$((count + 1))
done
echo "Total built: $count Wasm game modules."
