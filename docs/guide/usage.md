---
title: Sử dụng hằng ngày
order: 4
---

# Sử dụng hằng ngày

## Khay hệ thống

Bấm chuột phải vào biểu tượng mèo ở góc dưới bên phải màn hình:

| Mục | Tác dụng |
|---|---|
| Cài đặt… | Mở cửa sổ cài đặt |
| Cho ăn cà rốt | Nhân vật ngồi xuống gặm một củ cà rốt |
| Kích thước | Đổi nhanh cỡ nhân vật: Nhỏ, Vừa, To, Rất to. Lưu luôn vào cấu hình |
| Tạm ẩn / Hiện lại | Giấu mèo đi, ứng dụng vẫn chạy. Phím tắt ở mọi nơi: **Ctrl+Alt+Shift+M** |
| Tắt tiếng / Bật tiếng | Bật tắt toàn bộ âm thanh |
| Thoát MiuDesk | Đóng ứng dụng |

## Cửa sổ cài đặt

Mọi thay đổi được lưu và áp dụng ngay, không cần bấm Lưu hay khởi động lại.

| Mục | Ý nghĩa |
|---|---|
| Tên mèo | Quyết định ngoại hình. Xem [Tên và ngoại hình](cat-names.md). |
| Kích thước | 60% đến 160% so với mặc định |
| Tốc độ chạy | 50% đến 180% |
| Âm lượng, Tắt tiếng mèo | Âm thanh của mèo |
| Chạy MiuDesk cùng Windows | Tự mở khi đăng nhập Windows (chỉ cho tài khoản của bạn) |

## Tệp cấu hình

Cấu hình nằm ở `%APPDATA%\MiuDesk\config.json`. Bạn có thể sửa tay, ứng dụng đọc lại trong vòng nửa giây:

```json
{
  "name": "Miu",
  "size": 1.0,
  "speed": 1.0,
  "volume": 0.7,
  "muted": false,
  "autostart": false
}
```

Giá trị ngoài khoảng cho phép được tự đưa về khoảng gần nhất. Tệp hỏng thì ứng dụng dùng cấu hình mặc định.

## Tham số dòng lệnh

| Tham số | Tác dụng |
|---|---|
| `--name <tên>` | Thử nhanh một chú mèo, không ghi vào cấu hình |
| `--settings` | Chỉ mở cửa sổ cài đặt |
