---
title: Nhúng mèo vào trang web
order: 7
---

# Nhúng mèo vào trang web

Crate `miu-wasm` xuất các hàm C tối giản, không cần `wasm-bindgen`. Trang giới thiệu dùng đúng các hàm này (`website/src/composables/usePet.ts`).

## Nạp

```js
const { instance } = await WebAssembly.instantiateStreaming(fetch('miu.wasm'), {})
const miu = instance.exports
miu.miu_init(devicePixelRatio, x, y)
```

## Mỗi khung hình

```js
miu.miu_update(dt, cursorX, cursorY, press, held ? 1 : 0, scroll)
const ptr = miu.miu_render_rgba()
const w = miu.miu_width(), h = miu.miu_height()
ctx.putImageData(new ImageData(new Uint8ClampedArray(miu.memory.buffer, ptr, w * h * 4), w, h), 0, 0)
canvas.style.transform = `translate(${miu.miu_left() / dpr}px, ${miu.miu_top() / dpr}px)`
```

Toạ độ con trỏ tính bằng điểm ảnh thật (nhân `devicePixelRatio`).

- `press`: nút vừa bấm ở khung này, 0 không có, 1 trái, 2 phải, 3 giữa. Gửi đúng một khung.
- `held`: nút trái đang giữ. Bấm rồi nhả ngay là vuốt ve; giữ rồi kéo là xách mèo.
- `scroll`: số nấc lăn chuột từ khung trước, dương là lăn lên.

Gọi `miu_hits(x, y)` trong `pointerdown` và `wheel`. Nếu trúng mèo thì `preventDefault()` để trang không bôi đen chữ, không mở menu chuột phải và không cuộn.

## Danh sách hàm

| Hàm | Tác dụng |
|---|---|
| `miu_init(scale, x, y)` | Tạo mèo tại (x, y) |
| `miu_update(dt, x, y, press, held, scroll)` | Tiến một bước |
| `miu_hits(x, y)` | 1 nếu điểm nằm trên mèo |
| `miu_held()` | 1 nếu đang giữ chuột trên mèo hoặc đang xách |
| `miu_render_rgba()` | Vẽ, trả con trỏ tới ảnh RGBA |
| `miu_width()`, `miu_height()` | Kích thước ảnh |
| `miu_left()`, `miu_top()` | Vị trí góc trên trái của ảnh |
| `miu_state()` | 0 đứng, 1 đi, 2 chạy, 3 ngồi, 4 ngủ, 5 giật mình, 6 ngáp, 7 liếm chân, 8 rình, 9 vồ, 10 được vuốt ve, 11 vả, 12 nằm ngửa, 13 bị xách, 14 chóng mặt, 15 vươn vai, 16 chơi đồ chơi, 17 ăn, 18 chạy vòng, 19 nhảy cẫng, 20 đứng hai chân, 21 đuổi đuôi, 22 nhồi bột, 23 rửa mặt, 24 gãi lưng, 25 nghe ngóng |
| `miu_tricks()` | Bit thứ `i` bật nghĩa là động tác thứ `i` trong `Trick::ALL` hợp với loài đang hiện |
| `miu_set_toy(kind)` | Đồ chơi khi rảnh: 0 không chơi, 1 cuộn len, 2 chuột đồ chơi, 3 lông vũ, 4 cá bông, 5 bất ngờ |
| `miu_text_buffer()`, `miu_set_name(len)` | Ghi tên (UTF-8) rồi đổi mèo; bộ đệm trả về mô tả |
| `miu_take_events()` | Bit: 1 thức dậy, 2 giật mình, 4 vồ, 8 ngáp, 16 đang gừ gừ, 32 được vuốt ve, 64 vả, 128 nằm ngửa, 256 bị nhấc lên, 512 được thả, 1024 chóng mặt |
| `miu_sound(kind)`, `miu_sound_len()`, `miu_sample_rate()` | Mẫu âm thanh f32 mono theo giọng của nhân vật đang chọn: 0 tiếng chính, 1 giật mình, 2 vồ, 3 ngáp, 4 vòng gừ gừ, 5 tiếng vui khi được vuốt ve; gọi lại sau `miu_set_name` khi đổi loài |
