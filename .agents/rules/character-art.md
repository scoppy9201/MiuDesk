# Nhân vật và hoạt ảnh

- Nhân vật là sáng tác riêng của dự án. Không chép hình, tỉ lệ đặc trưng, màu thương hiệu hay âm thanh từ sản phẩm khác (kể cả Cat Cursor, repo không có giấy phép).
- `Pose` là ranh giới: `miu-core` tính giá trị đã làm mượt, `miu-render` chỉ đọc và vẽ. Không đặt trạng thái hoạt ảnh trong bộ vẽ.
- Toạ độ vẽ: gốc là điểm giữa hai chân trên mặt đất, mặt hướng +x, y hướng xuống. Nhân vật phải nằm gọn trong `LOGICAL_SIZE` ở mọi tư thế (có test).
- Sau khi sửa hình, chạy `cargo run -p miu-render --example preview -- preview` và xem ảnh các tư thế trước khi commit; đính ảnh trước/sau vào PR.
