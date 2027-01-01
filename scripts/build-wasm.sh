#!/usr/bin/env bash
# Build chú mèo WebAssembly cho trang giới thiệu: website/public/miu.wasm
set -euo pipefail
cd "$(dirname "$0")/.."
rustup target add wasm32-unknown-unknown >/dev/null 2>&1 || true
cargo build --release -p miu-wasm --target wasm32-unknown-unknown
mkdir -p website/public
cp "${CARGO_TARGET_DIR:-target}"/wasm32-unknown-unknown/release/miu_wasm.wasm website/public/miu.wasm
echo "Đã tạo website/public/miu.wasm ($(wc -c < website/public/miu.wasm) byte)"
