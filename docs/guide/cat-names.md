---
title: Tên và ngoại hình
order: 6
---

# Tên và ngoại hình

## Nhân vật dựng sẵn

Gõ đúng một trong các tên dưới đây để chọn nhân vật dựng sẵn. Không phân biệt hoa thường.

| Tên | Loài | Ngoại hình |
|---|---|---|
| Miu | Mèo | mướp cam, mắt xanh lá |
| Mun | Mèo | đen tuyền, mắt vàng, chuông đỏ |
| Tiêu | Mèo | tuxedo đen yếm trắng, nơ đỏ |
| Bông | Mèo | tam thể, cài hoa hồng |
| Sữa | Mèo | Xiêm, mắt xanh dương, khăn xanh |
| Khói | Mèo | mướp xám khói, mũm mĩm, chuông tím |
| Âm Dương | Mèo | trắng, một mắt xanh dương một mắt vàng, nơ hồng |
| Cam Cam | Cáo | cam đỏ, chân nâu, đuôi xù chóp trắng |
| Tuyết | Cáo | trắng tuyết, mắt xanh dương |
| Bánh Bao | Thỏ | trắng, tai dài, nơ hồng |
| Hạt Dẻ | Thỏ | nâu, bụng và chân trắng |
| Gấu Mật | Gấu | nâu, mõm vàng nhạt, tai tròn |
| Trúc | Gấu trúc | trắng đen, quầng mắt, cài hoa |
| Lu Lu | Cún | kem, tai cụp nâu, chuông xanh |
| Bánh Mì | Cún | corgi cam, ngực trắng, chân ngắn, khăn xanh |
| Su Su | Chuột hamster | vàng cam, bụng trắng, má phúng phính, nơ đỏ |
| Sô Cô La | Cún | nâu yếm trắng, khăn vàng |
| Hổ Con | Hổ | cam vằn đen, tai tròn |

Các loài dùng chung một bộ xương và mọi hành vi của mèo. Chỗ khác nhau là tai (nhọn, dài, tròn, cụp), mõm, đuôi (dài, xù, cục bông) và quầng mắt của gấu trúc. Danh sách nằm ở `crates/miu-render/src/roster.rs`.

## Tên tự do

Mọi tên khác sinh ra một chú mèo riêng. Mỗi cái tên sinh ra một chú mèo riêng. Cùng tên thì luôn ra cùng một con, không phân biệt hoa thường và khoảng trắng hai đầu: `Miu`, ` miu ` và `MIU` là một.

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
