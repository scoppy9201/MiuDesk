#!/usr/bin/env bash
# Gộp PR đã đạt kiểm tra vào dev, xoá nhánh, rồi kiểm tra lại dev nếu cần.
# Cần: PR, HEAD_SHA (commit đã kiểm tra), TESTED_BASE (dev lúc kiểm tra).
set -euo pipefail

api="repos/$GITHUB_REPOSITORY"
here=$(dirname "$0")

IFS=$'\t' read -r state draft base branch hold < <(gh api "$api/pulls/$PR" --jq \
  '[.state, .draft, .base.ref, .head.ref, any(.labels[]; .name == "no-automerge")] | @tsv')

if [ "$state" != open ]; then echo "PR đã đóng."; exit 0; fi
if [ "$base" != dev ]; then echo "PR không còn hướng vào dev."; exit 0; fi
if [ "$draft" = true ]; then echo "::notice::PR đang là bản nháp nên chưa gộp."; exit 0; fi
if [ "$hold" = true ]; then echo "::notice::PR có nhãn no-automerge nên chưa gộp."; exit 0; fi

# Gộp có thể bị từ chối tạm thời khi PR khác vừa vào dev.
# Tham số sha bảo đảm chỉ gộp đúng commit đã kiểm tra.
merge=
for i in 1 2 3 4 5; do
  if merge=$(gh api -X PUT "$api/pulls/$PR/merge" -f merge_method=merge -f sha="$HEAD_SHA" --jq .sha); then
    break
  fi
  merge=
  [ "$i" = 5 ] || sleep "${RETRY_WAIT:-10}"
done
if [ -z "$merge" ]; then
  echo "::error::Không gộp được PR #$PR. Kiểm tra xung đột với dev hoặc commit mới trên nhánh."
  exit 1
fi
echo "Đã gộp PR #$PR vào dev: $merge"

# Một bước phụ hỏng không được che mất bước còn lại.
rc=0
bash "$here/delete-branch.sh" "$branch" "$HEAD_SHA" || rc=1

onto=$(gh api "$api/commits/$merge" --jq '.parents[0].sha') || { onto=; rc=1; }
if [ "$onto" != "$TESTED_BASE" ]; then
  echo "dev đã đổi từ lúc kiểm tra, chạy lại CI trên dev."
  gh workflow run ci.yml -R "$GITHUB_REPOSITORY" --ref dev || rc=1
fi
exit "$rc"
