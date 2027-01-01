#!/usr/bin/env bash
# Chọn các phần cần kiểm tra và chặn tệp không nên đưa lên.
# Với PR, HEAD là bản đã trộn thử nên HEAD^1..HEAD là toàn bộ thay đổi của PR.
set -euo pipefail

rust=true windows=true website=true auto=false

if [ "$EVENT" = pull_request ]; then
  mapfile -d '' -t files < <(git diff -z --name-only --no-renames HEAD^1 HEAD)
  mapfile -d '' -t kept < <(git diff -z --name-only --no-renames --diff-filter=d HEAD^1 HEAD)

  rust=false windows=false website=false github=false
  for f in "${files[@]}"; do
    case "$f" in
      .github/*) github=true rust=true windows=true website=true ;;
      website/* | docs/*) website=true ;;
      *.md | LICENSE-* | .agents/*) ;;
      *) rust=true ;;
    esac
    case "$f" in
      Cargo.toml | Cargo.lock | */Cargo.toml | crates/miudesk/* | crates/miu-platform/* | crates/miu-audio/*) windows=true ;;
      crates/miu-core/* | crates/miu-render/* | crates/miu-wasm/* | scripts/build-wasm.sh) website=true ;;
    esac
  done
  # Tệp có mã riêng cho Windows ở crate khác.
  for f in "${kept[@]}"; do
    [[ "$f" == *.rs ]] || continue
    if grep -qE 'cfg.*windows' -- "$f"; then windows=true; fi
  done

  bad=0
  for f in "${kept[@]}"; do
    case "${f##*/}" in
      .env.example | .env.sample) ;;
      .env | .env.* | *.pem | *.key | *.p12 | *.pfx | id_rsa | id_ed25519)
        echo "::error file=$f::Không đưa tệp bí mật lên kho mã: $f"; bad=1 ;;
    esac
    if grep -qIE '^(<<<<<<<|>>>>>>>) ' -- "$f"; then
      echo "::error file=$f::Còn dấu xung đột chưa xử lý: $f"; bad=1
    fi
    size=$(wc -c < "$f")
    if [ "$size" -gt 1048576 ]; then
      echo "::error file=$f::Tệp lớn hơn 1 MB, không đưa vào kho mã: $f"; bad=1
    fi
  done
  [ "$bad" = 0 ] || exit 1

  if [ "$BASE" = main ] || [ "$BASE" = staging ]; then
    # Trước khi vào staging hoặc main, chạy đủ mọi phần.
    windows=$rust website=true
  elif [ "$BASE" = dev ] && [ "$HEAD_REPO" = "$GITHUB_REPOSITORY" ]; then
    if [ "$github" = true ]; then
      echo "::notice::PR sửa .github nên cần tự xem và gộp tay."
    else
      auto=true
    fi
  fi
fi

{
  echo "rust=$rust"
  echo "windows=$windows"
  echo "website=$website"
  echo "auto=$auto"
} | tee -a "$GITHUB_OUTPUT"
