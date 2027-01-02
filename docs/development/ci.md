---
title: CI và tự động merge
order: 5
---

# CI và tự động merge

## Luồng nhánh

```text
nhánh tính năng ──PR──▶ dev ──PR──▶ main ──tag v*──▶ Release
```

PR vào `dev` từ chính repository tự merge khi CI đạt, trừ PR sửa `.github/`. PR vào `main` cần người duyệt.

## Các job

| Job | Chạy khi | Nội dung |
|---|---|---|
| Lập kế hoạch | Luôn chạy | Chặn tệp bí mật, dấu xung đột, tệp lớn hơn 1 MB; chọn job cần chạy |
| Review chất lượng mã | PR có đổi mã Rust | `scripts/review.py` |
| Linux | Có đổi mã | `cargo fmt --check`, Clippy `-D warnings`, kiểm thử |
| Windows | Đổi mã Windows; luôn chạy trước khi vào `main` | Clippy, kiểm thử, build release, tải lên `miudesk.exe` và `miudesk-settings.exe` |
| Website và tài liệu | Đổi `website/`, `docs/` hoặc crate dùng cho wasm | Build wasm, `docs:check`, build website |
| Kết quả CI | Luôn chạy | Tổng hợp; đặt job này làm kiểm tra bắt buộc |

## Sau khi merge

- Nhánh đã merge được xoá tự động.
- Đổi trên `main` ở `website/` hoặc `docs/` thì trang web được đăng lại lên GitHub Pages.
- Gắn tag `v*` thì workflow phát hành build hai tệp chạy, đóng zip, tính SHA-256 và tạo GitHub Release.

## Cài đặt repository một lần

1. **Settings → Actions → General → Workflow permissions:** chọn *Read and write*.
2. **Settings → Pages → Source:** chọn *GitHub Actions*.
3. **Settings → Rules:** với `dev` và `main`, bắt buộc kiểm tra *Kết quả CI*.

Chi tiết kỹ thuật nằm ở `.github/CI.md`.
