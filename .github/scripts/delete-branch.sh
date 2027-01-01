#!/usr/bin/env bash
# Xoá nhánh đã gộp. Giữ lại nếu là nhánh chính hoặc có commit mới sau khi gộp.
# Dùng: delete-branch.sh <nhánh> <commit đã gộp>
set -euo pipefail

branch=$1 merged=$2

case "$branch" in
  main | dev | staging) echo "Giữ nhánh $branch."; exit 0 ;;
esac

# matching-refs trả về mọi nhánh cùng tiền tố, nên lọc đúng tên.
now=$(gh api "repos/$GITHUB_REPOSITORY/git/matching-refs/heads/$branch" \
  --jq ".[] | select(.ref == \"refs/heads/$branch\") | .object.sha")

if [ -z "$now" ]; then
  echo "Nhánh $branch đã được xoá."
elif [ "$now" != "$merged" ]; then
  echo "::warning::Nhánh $branch có commit mới sau khi gộp nên được giữ lại."
else
  gh api -X DELETE "repos/$GITHUB_REPOSITORY/git/refs/heads/$branch"
  echo "Đã xoá nhánh $branch."
fi
