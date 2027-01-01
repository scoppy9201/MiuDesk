# Kiểm chứng

Chạy trước khi commit:

```sh
bash scripts/check.sh          # fmt, clippy, test, review chất lượng mã
bash scripts/check.sh --full   # thêm clippy Windows, wasm, kiểm tra docs và build website
```

CI chạy đúng các bước này; `scripts/review.py` chặn `dbg!`, `todo!`, `unsafe` thiếu chú thích `// AN TOÀN:` và `#[allow]` không giải thích.

- Thay đổi hình nhân vật: xem ảnh từ ví dụ `preview`.
- Thay đổi cửa sổ, khay, DPI: chạy thử trên Windows thật. Nếu không chạy được, ghi rõ trong PR là chưa xác minh.
- Trên máy có Smart App Control chặn build script, build và test trong WSL; `cargo check`/`clippy` cho Windows dùng target `x86_64-pc-windows-gnu`.
