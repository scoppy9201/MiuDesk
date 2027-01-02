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
| Cho ăn… | Nhân vật ngồi xuống gặm món ăn vặt của loài. Tên mục đổi theo loài: Cho ăn cá khô (mèo, hổ con), Cho gặm xương (cún), Cho ăn mật ong (gấu), Cho nhai tre (gấu trúc), Cho ăn quả mọng (cáo), Cho ăn cà rốt (thỏ, hamster) |
| Kích thước | Đổi nhanh cỡ nhân vật: Nhỏ, Vừa, To, Rất to. Lưu luôn vào cấu hình |
| Tạm ẩn / Hiện lại | Giấu mèo đi, ứng dụng vẫn chạy. Phím tắt ở mọi nơi: **Ctrl+Alt+Shift+M** |
| Tắt tiếng / Bật tiếng | Bật tắt toàn bộ âm thanh |
| Thoát MiuDesk | Đóng ứng dụng |

## Cửa sổ cài đặt

Cửa sổ mở ra là một hộp nhỏ ở góc phải dưới màn hình, các mục nằm thành hàng tab trên cùng; phóng to hoặc kéo rộng cửa sổ thì các mục chuyển sang thanh bên trái. Mọi thay đổi được lưu và áp dụng ngay, không cần khởi động lại; riêng trình tạo nhân vật chỉ lưu khi bấm "Lưu và dùng".

| Mục | Ý nghĩa |
|---|---|
| Nhân vật | Chọn một trong các nhân vật dựng sẵn, hoặc gõ tên để có một chú mèo riêng. Xem [Tên và ngoại hình](cat-names.md). |
| Tạo nhân vật | Tự phối nhân vật (xem bên dưới) |
| Hiển thị | Kích thước, tốc độ chạy, khoảng cách tới con trỏ, nhường chỗ, nhịp khung hình tối đa (30, 60, 120), độ rõ khi gõ phím, tự ẩn |
| Âm thanh | Âm lượng, tắt tiếng, bật tắt từng loại tiếng |
| Đồ chơi | Món nhân vật lấy ra chơi lúc rảnh |
| Hệ thống | Chạy MiuDesk cùng Windows (chỉ cho tài khoản của bạn) |

### Tạo nhân vật

1. Chọn loài. Mỗi loài có sẵn một bộ lông khởi đầu hợp với nó (gấu trúc trắng đen, cáo cam đỏ...).
2. Chọn kiểu lông (mướp, trơn, tuxedo, tam thể, Xiêm) và màu lông. Có thể gõ mã màu như `#f6a656`. Màu bóng, bụng và viền tự suy ra.
3. Chọn màu phụ. Tên của nó đổi theo kiểu lông: màu vằn, màu yếm và bàn chân, màu mảng loang, hoặc màu tai và đuôi.
4. Chọn màu mắt; bật "Hai mắt khác màu" để mắt trái một màu riêng.
5. Chọn phụ kiện và màu của nó, rồi chỉnh dáng người: mũm mĩm, cỡ tai, cỡ mắt, độ dài đuôi.
6. Đặt tên rồi bấm "Lưu và dùng". Tên không được trùng nhân vật dựng sẵn.

Sân khấu ở trên vẽ ngay từng thay đổi. "Ngẫu nhiên" phối thử một bộ mới cùng loài; "Lấy từ nhân vật đang dùng" chép nhân vật hiện tại để chỉnh tiếp. Nhân vật đã lưu nằm ở cuối mục, có nút Sửa và Xoá; lưu được tối đa 24 nhân vật.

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
| `--settings` | Chỉ mở cửa sổ cài đặt (`miudesk-settings.exe` nằm cạnh) |
