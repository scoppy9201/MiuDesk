---
title: Triết lý thiết kế
order: 2
---

# Triết lý thiết kế

1. **Không cản việc.** Mèo không bao giờ chặn chuột, lấy focus hay bật thông báo. Người dùng phải quên là nó đang chạy, cho tới khi nhìn thấy nó.
2. **Sống động từ chuyển động thật.** Mọi cử động tính từ con trỏ và thời gian, không phải đoạn phim lặp. Có quán tính, có trễ nhịp (đuôi, đầu), có nghỉ ngơi.
3. **Nhẹ.** Chỉ vẽ vùng quanh nhân vật, hạ nhịp khi nghỉ, không chạy nền vô ích.
4. **Đẹp ở mọi kích thước.** Vector, tô chuyển màu mềm, viền ấm; không dùng ảnh bitmap phóng to.
5. **Tiếng Việt trước.** Mọi chữ người dùng thấy đều tiếng Việt tự nhiên.
6. **Của riêng mình.** Nhân vật, âm thanh, giao diện là sáng tác của dự án.
7. **Giao diện native.** Cửa sổ của MiuDesk phải trông như ứng dụng Windows 11 thật: thanh tiêu đề, phông Segoe UI, nền Mica, khoảng cách và điều khiển theo chuẩn của hệ điều hành. Không dùng cửa sổ thô kiểu công cụ debug.

## Giao diện ứng dụng

MiuDesk dùng cùng nền tảng giao diện với ZEXA: [GPUI](https://www.gpui.rs) kèm thư viện gpui-component.

| Phần | Cách làm |
|---|---|
| Menu khay hệ thống | Menu native của Windows (`tray-icon`) |
| Cửa sổ cài đặt | GPUI và gpui-component. Thanh tiêu đề, nút thu nhỏ và đóng theo Windows 11, nền Mica, chế độ sáng và tối theo hệ thống |
| Chú mèo | Cửa sổ layered trong suốt, vẽ riêng (không qua GPUI) |

Bản 0.1 đang dùng egui cho cửa sổ cài đặt. egui chỉ là bước tạm và sẽ được thay bằng GPUI.

Quy tắc màu và bố cục: nền trung tính, mỗi khối chỉ tách bằng một cách (nền hoặc viền), màu cam chỉ dành cho lựa chọn và nút chính. Không dùng quầng sáng, dải chuyển màu trang trí hay khung màu quanh biểu tượng.
