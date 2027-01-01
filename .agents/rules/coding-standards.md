# Quy ước Rust

- Edition 2024, `cargo fmt` mặc định, `cargo clippy -- -D warnings` sạch trên Linux và `x86_64-pc-windows-gnu`.
- `miu-core` không phụ thuộc hệ điều hành, bộ vẽ hay thư viện ngoài. Logic mới đặt ở đây nếu có thể để dùng lại cho web và macOS.
- Mã riêng hệ điều hành chỉ nằm trong `miu-platform` (và phần khay của `miudesk`), tách bằng `#[cfg(...)]` và `[target.'cfg(...)'.dependencies]`.
- Khối `unsafe` giữ nhỏ, chỉ quanh lời gọi Win32; giải phóng tài nguyên GDI/cửa sổ trong `Drop`.
- Chú thích và thông báo lỗi viết tiếng Việt; tên hàm, biến tiếng Anh.
- Mọi thời lượng hoạt ảnh tính theo `dt` (giây), dùng `approach` để không phụ thuộc tốc độ khung hình.
