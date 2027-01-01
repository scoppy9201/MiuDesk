# Nhật ký thay đổi

## Chưa phát hành

- Mỗi tên một chú mèo (`Appearance::from_name`): 7 màu lông, 5 kiểu lông (mướp, trơn, tuxedo, tam thể, Xiêm), 5 màu mắt, dáng người, cỡ tai, mắt, đuôi và phụ kiện (chuông, nơ, hoa, khăn). Cùng tên luôn ra cùng một con.
- App desktop: chọn mèo bằng `miudesk --ten <tên>` (tạm thời, trước khi có cửa sổ cài đặt).
- Website: ô đặt tên cho mèo, nút ngẫu nhiên, mô tả tiếng Việt và liên kết chia sẻ `?ten=...`.

- Hành vi mới: ngáp, liếm chân rửa mặt khi rảnh; rê chuột lắc lư sát mèo thì mèo phục xuống, ngoáy mông rồi vồ.
- Âm thanh tổng hợp bằng code (`miu-audio`): meo khi thức dậy, "mew" khi giật mình, "mrrp" khi vồ, ngáp, gừ gừ khi ngủ. Khay hệ thống có mục tắt/bật tiếng.
- Website: hiển thị trạng thái mới, nút bật tiếng mèo (Web Audio) dùng cùng bộ tổng hợp.

- Vẽ lại chú mèo kiểu chibi: đầu to, tô chuyển màu, mắt to hai đốm sáng, đuôi thon có khoanh vằn, đùi sau tròn.
- Mượt hơn: bám nhịp màn hình bằng DWM, vẽ lệch dưới 1 pixel, thân nghiêng theo gia tốc, đuôi đung đưa theo lò xo, quay đầu không bị bẹp.
- Trang giới thiệu (Vite + Vue) với chú mèo WebAssembly chạy theo chuột, đổi màu lông trực tiếp.
- Bộ hướng dẫn `.agents/`, tài liệu kiến trúc và triết lý thiết kế.

## 0.1.0

- Bản đầu: mèo vector chạy theo chuột trên Windows, các trạng thái đứng, đi, chạy, ngồi, ngủ, giật mình; khay hệ thống.
