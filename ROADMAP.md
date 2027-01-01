# Lộ trình MiuDesk

| Giai đoạn | Nội dung | Trạng thái |
|---|---|---|
| 0 | Workspace, giấy phép, CI | Xong |
| 1 | Cửa sổ trong suốt, mèo vector chạy theo chuột, khay hệ thống; vẽ lại kiểu chibi, bám nhịp màn hình | Xong (chờ chạy thử trên máy thật) |
| 2 | Thêm hành vi: ngáp, liếm lông, vờn con trỏ; âm thanh (`miu-audio`) | Xong (chờ chạy thử trên máy thật) |
| 3 | `miu-wasm` và trang giới thiệu trong `website/` | Đã có bản đầu |
| 3b | Ghép nhân vật theo tên, sân chơi tạo mèo trên web | Xong |
| 4 | Cửa sổ cài đặt tiếng Việt (`miu-settings`, egui), lưu cấu hình JSON | |
| 5 | Thêm loài (chó, cáo, thỏ), đồ chơi | |
| 6 | Bộ cài `.msi`, tự cập nhật; sau đó macOS | |

## Ghi chú kỹ thuật

- Trên Windows, cửa sổ dùng `WS_EX_LAYERED` và `UpdateLayeredWindow` để có alpha từng điểm ảnh.
  `winit` và `softbuffer` không hỗ trợ kiểu cửa sổ này, nên `miu-platform` gọi Win32 trực tiếp.
- Chỉ vẽ một khung nhỏ (240×190 ở 96 DPI) di chuyển theo chú mèo, không phủ cả màn hình.
- `miu-core` giữ mọi logic để dùng lại cho bản web (WASM) và macOS.
