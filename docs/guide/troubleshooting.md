---
title: Khắc phục sự cố
order: 8
---

# Khắc phục sự cố

## Windows chặn tệp

Tệp `miudesk.exe` chưa được ký số, nên SmartScreen có thể hiện "Windows đã bảo vệ máy tính của bạn".

1. Chắc chắn bạn tải từ trang [Releases](https://github.com/scoppy9201/MiuDesk/releases) chính thức.
2. So mã SHA-256 của tệp với `SHA256SUMS.txt` đi kèm bản phát hành:

   ```powershell
   Get-FileHash .\miudesk.exe -Algorithm SHA256
   ```

3. Bấm **Thông tin thêm** rồi **Vẫn chạy**.

Trên máy bật Smart App Control, tệp chưa ký có thể bị chặn hẳn và không có nút bỏ qua. Khi đó hãy [tự build từ mã nguồn](../development/building.md).

## Không thấy mèo

- Mèo có thể đang tạm ẩn: bấm **Ctrl+Alt+Shift+M**, hoặc bấm chuột phải biểu tượng ở khay hệ thống và chọn **Hiện lại**. Nếu bạn bật **Tự ẩn khi để yên**, chỉ cần động chuột.
- Biểu tượng nằm trong khay ẩn: bấm mũi tên `^` ở thanh tác vụ.
- Mèo đi theo con trỏ sang mọi màn hình và không đứng dưới thanh tác vụ. Nếu vẫn không thấy, rê chuột chậm qua lại để mèo chạy tới.

## Mèo bị mờ hoặc quá nhỏ

MiuDesk đọc tỉ lệ hiển thị (DPI) của Windows. Nếu bạn vừa đổi tỉ lệ, thoát và mở lại ứng dụng. Để mèo to hơn, tăng **Kích thước** trong cài đặt.

## Không nghe tiếng mèo

- Kiểm tra **Tắt tiếng** trong menu khay và **Âm lượng** trong cài đặt.
- Nhân vật chỉ kêu khi có chuyện: thức dậy, giật mình, vồ, ngáp, được vuốt ve, bị vả, bị xách. Tiếng gừ gừ (hoặc tiếng thay thế của từng loài) chỉ có khi ngủ hoặc được vuốt ve.

## Sửa tay tệp cấu hình nhưng không có tác dụng

Tệp phải là JSON hợp lệ. Nếu có lỗi cú pháp, MiuDesk giữ cấu hình cũ. Xem [Tệp cấu hình](configuration.md).

## Vẫn chưa được?

Mở [Issue trên GitHub](https://github.com/scoppy9201/MiuDesk/issues/new/choose) kèm phiên bản Windows, tỉ lệ hiển thị và mô tả những gì bạn thấy.
