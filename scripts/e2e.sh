#!/bin/sh
# Build the wasm frontend and run it inside a real Tauri webview.
set -eu
cd "$(dirname "$0")/.."

rustup target add wasm32-unknown-unknown >/dev/null
command -v wasm-pack >/dev/null || {
  echo "wasm-pack is required" >&2
  exit 1
}

wasm-pack build e2e/ui --target web --out-dir ../dist --out-name e2e
cp e2e/ui/index.html e2e/dist/index.html

cargo build --manifest-path e2e/src-tauri/Cargo.toml

report="${E2E_REPORT:-e2e/e2e-report.txt}"
export E2E_REPORT="$report"
bin="e2e/src-tauri/target/debug/tauri-wasm-e2e"

if [ -n "${DISPLAY:-}" ]; then
  "$bin"
else
  xvfb-run -a "$bin"
fi
