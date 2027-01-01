# Kiểm chứng

Chạy trước khi commit:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --target x86_64-pc-windows-gnu -p miudesk -- -D warnings   # khi sửa mã Windows
cargo test --workspace
bash scripts/build-wasm.sh && (cd website && npm run build)             # khi sửa website hoặc miu-core/miu-render
```

- Thay đổi hình nhân vật: xem ảnh từ ví dụ `preview`.
- Thay đổi cửa sổ, khay, DPI: chạy thử trên Windows thật. Nếu không chạy được, ghi rõ trong PR là chưa xác minh.
- Trên máy có Smart App Control chặn build script, build và test trong WSL; `cargo check`/`clippy` cho Windows dùng target `x86_64-pc-windows-gnu`.
