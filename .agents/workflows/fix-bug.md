# Sửa lỗi

1. Tái hiện: ghi bước, màn hình/DPI, phiên bản Windows.
2. Nếu lỗi nằm ở hành vi hoặc chuyển động, viết test trong `miu-core` tái hiện trước.
3. Sửa ở tầng thấp nhất có thể (`miu-core` → `miu-render` → `miu-platform`).
4. Chạy [kiểm chứng](../rules/verification.md), ghi lại phần chưa xác minh.
