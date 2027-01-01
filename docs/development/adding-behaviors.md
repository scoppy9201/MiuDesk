---
title: Thêm hành vi mới
order: 4
---

# Thêm hành vi mới

Ví dụ: thêm hành vi "duỗi người" khi mèo vừa thức dậy.

## 1. Trạng thái và thời lượng (`miu-core`)

- Thêm `State::Stretch` trong `crates/miu-core/src/behavior.rs` và thời lượng `stretch_time` trong `PetConfig`.
- Chuyển vào trạng thái này ở chỗ mèo thức dậy; hết thời lượng thì về `Idle`.
- Nếu cần âm thanh, thêm một `Event` và phát nó khi vào trạng thái.

## 2. Giá trị hoạt ảnh (`Pose`)

Thêm trường `stretch: f32` trong `crates/miu-core/src/pose.rs`, làm mượt bằng `approach` trong `update_pose`. Bộ vẽ chỉ đọc `Pose`, không giữ trạng thái riêng.

## 3. Vẽ (`miu-render`)

Trong `crates/miu-render/src/cat.rs`, dùng `pose.stretch` để kéo dài thân, hạ chân trước. Giữ nhân vật trong khung `LOGICAL_SIZE`.

## 4. Kiểm thử và xem trước

- Thêm bài kiểm thử trong `behavior.rs`: hành vi xảy ra đúng lúc, giá trị `Pose` nằm trong 0..1.
- Thêm tư thế vào `examples/preview.rs`, xuất ảnh và xem trước khi commit.
- Cập nhật [Hành vi của mèo](../guide/behaviors.md) và `CHANGELOG.md`.
