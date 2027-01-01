---
title: Tên và ngoại hình
order: 6
---

# Tên và ngoại hình

Mỗi cái tên sinh ra một chú mèo riêng. Cùng tên thì luôn ra cùng một con, không phân biệt hoa thường và khoảng trắng hai đầu: `Miu`, ` miu ` và `MIU` là một.

## Những gì tên quyết định

| Đặc điểm | Các khả năng |
|---|---|
| Màu lông | cam, kem, xám, xanh tro, nâu, mun, trắng |
| Kiểu lông | mướp (có vằn), trơn, tuxedo (yếm và chân trắng), tam thể, Xiêm |
| Màu mắt | xanh lá, hổ phách, xanh dương, màu đồng, ngọc lục bảo |
| Dáng | độ mũm mĩm, cỡ tai, cỡ mắt, độ dài đuôi |
| Phụ kiện | không có, chuông, nơ, hoa cài tai, khăn quàng; 6 màu |

Mèo Xiêm luôn có mắt xanh dương. Mèo tam thể luôn có nền trắng với mảng cam và đen.

## Chia sẻ mèo của bạn

Trên trang giới thiệu, đặt tên ở mục **Sân chơi** rồi bấm **Sao chép liên kết**. Người nhận mở liên kết dạng `…/MiuDesk/?name=Mochi` sẽ thấy đúng chú mèo đó.

## Cách sinh ngoại hình

Tên được chuẩn hoá rồi băm bằng FNV-1a 64 bit. Giá trị băm khởi tạo một bộ sinh số ngẫu nhiên, lần lượt chọn kiểu lông, màu, phụ kiện theo trọng số. Thuật toán nằm ở `crates/miu-render/src/appearance.rs`. Đổi thứ tự hay trọng số sẽ làm mọi chú mèo đã có thay đổi, nên chỉ thêm lựa chọn mới ở cuối danh sách.
