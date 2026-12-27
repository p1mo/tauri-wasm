#!/bin/sh
# Build the Sycamore window and open it in Tauri.
set -eu
cd "$(dirname "$0")"

rustup target add wasm32-unknown-unknown >/dev/null
command -v wasm-pack >/dev/null || {
  echo "wasm-pack is required" >&2
  exit 1
}

wasm-pack build ui --target web --out-dir ../dist --out-name app
cp index.html dist/index.html
cargo run --manifest-path src-tauri/Cargo.toml
