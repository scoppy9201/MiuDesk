# CI và phát hành MiuDesk

[CI](workflows/ci.yml) chạy trên PR tới `dev`, `staging` hoặc `main`, push lên một trong ba nhánh đó hoặc khi chạy thủ công. Job đầu tiên chặn tệp bí mật, dấu xung đột và tệp lớn hơn 1 MB, rồi [chọn phần cần kiểm tra](scripts/plan.sh):

| Job | Chạy khi | Nội dung |
|---|---|---|
| Review chất lượng mã | PR có đổi mã | [`scripts/review.py`](../scripts/review.py) soát phần mã mới thêm |
| Linux | Có đổi mã | `cargo fmt --check`, Clippy `-D warnings`, kiểm thử |
| Windows | Đổi Cargo, `miudesk`, `miu-platform`, `miu-audio` hoặc mã có `cfg(windows)`; luôn chạy trước khi vào `staging` và `main` | Clippy, kiểm thử, build release, tải lên `miudesk.exe` |
| Website và tài liệu | Đổi `website/`, `docs/` hoặc crate dùng cho WebAssembly | Build `miu.wasm`, soát liên kết tài liệu, build website |
| Kết quả CI | Luôn chạy | Tổng hợp; chỉ cần đặt job này làm kiểm tra bắt buộc |

## Review chất lượng mã

| Mức | Quy tắc |
|---|---|
| Lỗi (chặn PR) | `dbg!`, `todo!`, `unimplemented!`; khối `unsafe` mới thiếu chú thích `// AN TOÀN:` ngay trên; `#[allow(...)]` mới thiếu lý do |
| Nhắc nhở | `unwrap()` ngoài kiểm thử và ví dụ; `println!`/`eprintln!` trong crate thư viện; hàm có dòng mới dài quá 120 dòng |

Chạy trên máy: `python3 scripts/review.py` (so với `origin/dev`) hoặc `bash scripts/check.sh`.

## Tự gộp vào dev và xoá nhánh

PR vào `dev` được [tự gộp](scripts/merge-dev.sh) bằng merge commit khi mọi kiểm tra đạt, đúng commit đã kiểm tra, rồi nhánh của PR được xoá. Nếu `dev` đã đổi trong lúc kiểm tra, CI chạy lại trên `dev`; lượt này không đạt thì một issue được tạo để báo.

CI không tự gộp khi PR là bản nháp, có nhãn `no-automerge`, sửa `.github`, đến từ fork hoặc hướng vào `staging` hoặc `main`. PR gộp tay được [xoá nhánh](workflows/cleanup-branch.yml) tương tự; `main`, `dev`, `staging` và nhánh có commit mới sau khi gộp luôn được giữ lại.

## Cài đặt trên GitHub

- **Settings → Actions → General → Workflow permissions**: chọn *Read and write permissions* để job tự gộp và xoá nhánh hoạt động.
- **Settings → Rules**: bảo vệ `main`, `staging` và `dev`, đặt kiểm tra bắt buộc là **Kết quả CI**.
- **Settings → Pages → Source**: *GitHub Actions*.

[Website](workflows/pages.yml) đăng khi `main` đổi website, tài liệu hoặc crate dùng cho WebAssembly. [Phát hành](workflows/release.yml) chạy theo tag `v*`, build `miudesk.exe` và SHA-256 rồi đính vào GitHub Release. Xem [Đóng gói và phát hành](../docs/development/packaging.md).
