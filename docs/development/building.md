---
title: Build và kiểm tra
order: 3
---

# Build và kiểm tra

## Chuẩn bị

- Rust stable (`rustup`), thêm target `wasm32-unknown-unknown` nếu build website.
- Node.js 22 trở lên cho website.

## Lệnh thường dùng

| Việc | Lệnh |
|---|---|
| Chạy app | `cargo run -p miudesk` |
| Chạy cửa sổ cài đặt | `cargo run -p miudesk-settings` (chạy được cả trong WSL) |
| Xuất ảnh các tư thế | `cargo run -p miu-render --example preview -- preview` |
| Xem mèo 3D chuyển động, nhiều bộ lông và thời gian vẽ | `cargo run --release -p miu-render --example rig -- preview` |
| Xuất tiếng mèo ra WAV | `cargo run -p miu-audio --example export_wav -- preview` |
| Build mèo WebAssembly | `bash scripts/build-wasm.sh` |
| Chạy website | `cd website && npm install && npm run dev` |

## Cổng kiểm tra

Chạy trước khi mở PR:

```sh
bash scripts/check.sh          # định dạng, clippy, test, review chất lượng
bash scripts/check.sh --full   # thêm clippy cho Windows, WebAssembly và website
```

CI chạy cùng các bước này. Xem [Quy trình đóng góp](contributing.md).

## Máy có Smart App Control

Smart App Control có thể chặn build script của Cargo hoặc chặn tệp `.exe` vừa build (chưa ký). Khi đó, build và test trong WSL; kiểm tra mã Windows bằng `cargo clippy --target x86_64-pc-windows-gnu -p miudesk`. Việc chạy thử trên Windows thật phải ghi rõ trong PR nếu chưa làm được.
