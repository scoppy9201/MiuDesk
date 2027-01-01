#!/usr/bin/env bash
# Cổng kiểm tra trước khi mở PR, chạy cùng các bước với CI.
# Dùng: bash scripts/check.sh [--full]
#   --full: thêm Clippy cho Windows (khi chạy trên Linux/WSL), WebAssembly và website.
set -euo pipefail
cd "$(dirname "$0")/.."

full=false
[ "${1:-}" = --full ] && full=true
py=$(command -v python3 || command -v python)

step() { printf '\n\033[1m== %s\033[0m\n' "$1"; }

step "Định dạng"
cargo fmt --all --check

step "Clippy"
cargo clippy --locked --workspace --all-targets -- -D warnings

step "Kiểm thử"
cargo test --locked --workspace

step "Review chất lượng mã"
"$py" scripts/review.py "${REVIEW_BASE:-}"

if $full; then
  # Trên Windows, bước Clippy ở trên đã kiểm mã Windows.
  case "$(uname -s)" in
    MINGW* | MSYS* | CYGWIN*) ;;
    *)
      step "Clippy cho Windows"
      rustup target add x86_64-pc-windows-gnu >/dev/null 2>&1 || true
      cargo clippy --locked --target x86_64-pc-windows-gnu -p miudesk --all-targets -- -D warnings
      ;;
  esac

  step "WebAssembly"
  bash scripts/build-wasm.sh

  step "Website và tài liệu"
  (cd website && { [ -d node_modules ] || npm ci; } && npm run docs:check && npm run build)
fi

printf '\n\033[32mTất cả đạt.\033[0m\n'
