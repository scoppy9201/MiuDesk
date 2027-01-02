---
title: Cài đặt
order: 3
---

# Cài đặt

## Yêu cầu

- Windows 10 hoặc Windows 11, 64-bit.
- Loa hoặc tai nghe nếu muốn nghe tiếng mèo (không bắt buộc).

Bản macOS đang được lên kế hoạch. Lõi hành vi và bộ vẽ đã dùng chung được, chỉ còn thiếu lớp cửa sổ cho macOS.

## Tải bản dựng sẵn

1. Mở trang [Releases](https://github.com/scoppy9201/MiuDesk/releases) và tải `miudesk-windows-x64.zip` của bản mới nhất.
2. Giải nén vào một thư mục, ví dụ `Documents\MiuDesk`. Thư mục có `miudesk.exe` (con vật, khoảng 1 MB) và `miudesk-settings.exe` (cửa sổ cài đặt); giữ hai tệp ở chung thư mục.
3. Chạy `miudesk.exe`. Mèo xuất hiện gần con trỏ chuột, biểu tượng mèo hiện ở khay hệ thống.

Tệp chưa được ký số, nên Windows SmartScreen có thể cảnh báo. Chọn **Thông tin thêm → Vẫn chạy** nếu bạn tải từ trang Releases chính thức.

## Tự build từ mã nguồn

Cần [Rust](https://rustup.rs) bản stable.

```sh
git clone https://github.com/scoppy9201/MiuDesk.git
cd MiuDesk
cargo build --release -p miudesk -p miudesk-settings
target/release/miudesk
```

Xem thêm [Build và kiểm tra](../development/building.md) nếu bạn muốn sửa mã.

## Gỡ cài đặt

1. Tắt **Chạy MiuDesk cùng Windows** trong cửa sổ cài đặt, rồi chọn **Thoát MiuDesk** ở khay.
2. Xoá thư mục đã giải nén và thư mục `%APPDATA%\MiuDesk`.
