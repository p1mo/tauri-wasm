#!/bin/sh
# Fake-IPC contract test. This does not open a Tauri window.
set -eu
cd "$(dirname "$0")/.."
cargo test --all-features
cargo check --all-features --target wasm32-unknown-unknown
wasm-pack test --node --features e2e
