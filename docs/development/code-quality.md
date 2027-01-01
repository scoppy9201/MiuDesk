---
title: Chất lượng mã
order: 4
---

# Chất lượng mã

Mọi PR phải qua cùng một bộ kiểm tra, trên máy bạn và trên CI.

## Chạy trên máy

```sh
bash scripts/check.sh          # fmt, Clippy, kiểm thử, review
bash scripts/check.sh --full   # thêm Clippy cho Windows, build wasm, soát tài liệu, build website
```

## Review tự động

`scripts/review.py` chỉ soát **dòng mới thêm** trong tệp `.rs` so với nhánh gốc (mặc định `origin/dev`), nên mã cũ không làm PR của bạn đỏ.

| Mức | Quy tắc | Cách sửa |
|---|---|---|
| Lỗi | `dbg!`, `todo!`, `unimplemented!` | Xoá hoặc hoàn thiện trước khi gửi |
| Lỗi | Khối `unsafe` thiếu chú thích | Thêm `// AN TOÀN: <vì sao an toàn>` ngay dòng trên |
| Lỗi | `#[allow(...)]` thiếu lý do | Thêm chú thích giải thích vì sao tắt cảnh báo |
| Nhắc | `unwrap()` ngoài kiểm thử và ví dụ | Dùng `?`, `expect("lý do")` hoặc xử lý lỗi |
| Nhắc | `println!`, `eprintln!` trong crate thư viện | Trả lỗi về cho bên gọi |
| Nhắc | Hàm dài hơn 120 dòng | Tách thành hàm nhỏ |

```sh
python3 scripts/review.py            # so với origin/dev
python3 scripts/review.py main       # so với nhánh khác
```

Lỗi làm lệnh trả mã khác 0 và chặn PR. Nhắc nhở chỉ hiện chú thích trên PR.

## Quy ước

- Rust 2024, `cargo fmt` mặc định, Clippy không cảnh báo.
- Chú thích và thông báo viết bằng tiếng Việt; tên hàm, biến, tệp bằng tiếng Anh.
- Tên tệp tài liệu là tiếng Anh, chữ thường, nối bằng gạch ngang. `npm run docs:check` trong `website/` kiểm tra điều này.
