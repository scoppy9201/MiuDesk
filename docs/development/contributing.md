---
title: Quy trình đóng góp
order: 9
---

# Quy trình đóng góp

## Nhánh

| Nhánh | Vai trò |
|---|---|
| `main` | Bản ổn định, chỉ nhận PR từ `staging` khi phát hành |
| `staging` | Bản chạy thử trước phát hành, chỉ nhận PR từ `dev` |
| `dev` | Nhánh tích hợp, mọi PR tính năng hướng vào đây |
| `feat/…`, `fix/…`, `docs/…`, `chore/…` | Một mục tiêu cho mỗi nhánh |

## Kiểm tra tự động

Mỗi PR chạy [CI](https://github.com/scoppy9201/MiuDesk/blob/dev/.github/CI.md):

1. **Chọn phần cần kiểm tra**: chặn tệp bí mật, dấu xung đột, tệp nhị phân lớn; chọn job theo tệp đã đổi.
2. **Review chất lượng mã**: `scripts/review.sh` soát phần mã mới thêm. Lỗi chặn PR: `dbg!`, `todo!`, `unimplemented!`, khối `unsafe` thiếu chú thích `// AN TOÀN:`. Nhắc nhở: `unwrap()` ngoài kiểm thử, `println!` trong thư viện, hàm quá dài.
3. **Rust**: định dạng, Clippy `-D warnings`, kiểm thử trên Linux; build và Clippy trên Windows.
4. **Website và tài liệu**: build WebAssembly, soát liên kết trong `docs/`, build website.
5. **Kết quả CI**: tổng hợp, là kiểm tra duy nhất cần đặt bắt buộc.

## Tự gộp vào `dev`

PR vào `dev` được tự gộp khi mọi kiểm tra đạt, đúng commit đã kiểm tra, rồi nhánh được xoá. Không tự gộp khi PR là bản nháp, có nhãn `no-automerge`, sửa `.github`, đến từ fork hoặc hướng vào `staging` hoặc `main`. Chỉ ba nhánh `main`, `staging`, `dev` tồn tại lâu dài; mọi nhánh khác bị xoá sau khi gộp.

## Trước khi mở PR

- Chạy `bash scripts/check.sh --full`.
- Đổi hình nhân vật: đính ảnh `preview` trước/sau. Đổi website: đính ảnh chụp.
- Cập nhật `CHANGELOG.md` và tài liệu liên quan.
