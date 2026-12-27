#!/bin/sh
# Host unit tests, a wasm compile check, and the IPC end-to-end suite.
set -eu
cd "$(dirname "$0")/.."
cargo test --all-features
cargo check --all-features --target wasm32-unknown-unknown
wasm-pack test --node --features e2e
