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
miu.miu_update(dt, cursorX, cursorY, clicked ? 1 : 0)
const ptr = miu.miu_render_rgba()
const w = miu.miu_width(), h = miu.miu_height()
ctx.putImageData(new ImageData(new Uint8ClampedArray(miu.memory.buffer, ptr, w * h * 4), w, h), 0, 0)
canvas.style.transform = `translate(${miu.miu_left() / dpr}px, ${miu.miu_top() / dpr}px)`
```

Toạ độ con trỏ tính bằng điểm ảnh thật (nhân `devicePixelRatio`).

## Danh sách hàm

| Hàm | Tác dụng |
|---|---|
| `miu_init(scale, x, y)` | Tạo mèo tại (x, y) |
| `miu_update(dt, x, y, clicked)` | Tiến một bước |
| `miu_render_rgba()` | Vẽ, trả con trỏ tới ảnh RGBA |
| `miu_width()`, `miu_height()` | Kích thước ảnh |
| `miu_left()`, `miu_top()` | Vị trí góc trên trái của ảnh |
| `miu_state()` | 0 đứng, 1 đi, 2 chạy, 3 ngồi, 4 ngủ, 5 giật mình, 6 ngáp, 7 liếm chân, 8 rình, 9 vồ |
| `miu_text_buffer()`, `miu_set_name(len)` | Ghi tên (UTF-8) rồi đổi mèo; bộ đệm trả về mô tả |
| `miu_take_events()` | Bit: 1 thức dậy, 2 giật mình, 4 vồ, 8 ngáp, 16 đang gừ gừ |
| `miu_sound(kind)`, `miu_sound_len()`, `miu_sample_rate()` | Mẫu âm thanh f32 mono |
