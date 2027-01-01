---
title: Quyền riêng tư
order: 9
---

# Quyền riêng tư

MiuDesk không có tài khoản, không có quảng cáo và không kết nối mạng.

## MiuDesk đọc gì

| Dữ liệu | Để làm gì |
|---|---|
| Vị trí con trỏ chuột | Mèo chạy theo |
| Cú bấm và lăn chuột ngay trên hình mèo | Vuốt ve, vả, nằm ngửa, xách mèo |
| Tỉ lệ hiển thị của màn hình | Vẽ mèo đúng kích thước |
| Thời điểm thao tác cuối cùng (một con số thời gian, không phải phím nào) | Làm mờ mèo khi bạn đang gõ |
| Kích thước và tên lớp của cửa sổ đang được chọn | Ẩn mèo khi có ứng dụng toàn màn hình |

## MiuDesk không làm gì

- Không đọc phím bấm. Để biết bạn đang gõ, MiuDesk chỉ hỏi Windows lần thao tác cuối là lúc nào (`GetLastInputInfo`).
- Không theo dõi cú bấm chuột ở chỗ khác. Cửa sổ của mèo chỉ nhận chuột khi con trỏ nằm đúng trên hình mèo, không dùng móc chuột toàn hệ thống.
- Không chụp màn hình, không đọc nội dung cửa sổ khác.
- Không gửi bất cứ thứ gì ra mạng. Mã nguồn không chứa thư viện mạng nào.

## Dữ liệu lưu trên máy

Chỉ có tệp cấu hình `%APPDATA%\MiuDesk\config.json` và, nếu bạn bật chạy cùng Windows, một mục trong khoá `Run` của tài khoản bạn. Xoá hai thứ đó là MiuDesk không để lại gì.

## Trang web

Trang giới thiệu chạy hoàn toàn trong trình duyệt. Tên bạn gõ chỉ nằm trên địa chỉ trang (`?name=`) để chia sẻ, không được gửi đi đâu.
