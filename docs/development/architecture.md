---
title: Kiến trúc
order: 1
---

# Kiến trúc MiuDesk

```
miudesk (bin) ──► miu-config ──► serde_json
     ├──► miu-platform ──► Win32 (cửa sổ layered, chuột, DPI, DWM)
     │
     ├──► miu-audio ──► rodio (chỉ Windows; phần tổng hợp thuần Rust)
     ├──► miu-render ──► tiny-skia
     │        ▲
     └──► miu-core ◄── miu-wasm (cdylib) ◄── website (Vue)
```

| Crate | Vai trò |
|---|---|
| `miu-core` | `Pet`: chuyển động có gia tốc, máy trạng thái (đứng, đi, chạy, ngồi, ngủ, giật mình), `Pose` đã làm mượt. Thuần Rust, không phụ thuộc ngoài. |
| `miu-audio` | Tổng hợp tiếng mèo bằng nguồn răng cưa qua các bộ cộng hưởng formant (meo, mew, mrrp, ngáp) và vòng gừ gừ; `Player` (rodio) phát trên Windows. Ví dụ `export_wav` xuất tệp để nghe thử. |
| `miu-render` | `Appearance` (ngoại hình sinh từ tên: màu, kiểu lông, tỉ lệ, phụ kiện). Vẽ nhân vật vector từ `Pose` và `Appearance`: thân, chân, đuôi thon, đầu, tô chuyển màu. Ví dụ `preview` xuất PNG. |
| `miu-platform` | Cửa sổ `WS_EX_LAYERED` trong suốt từng điểm ảnh, bấm xuyên qua, không lấy focus; `GetCursorPos`, `GetAsyncKeyState`, DPI theo màn hình, `DwmFlush` để bám nhịp màn hình. |
| `miu-config` | `Config` lưu ở `%APPDATA%\MiuDesk\config.json`, ghi qua tệp tạm rồi đổi tên; `Watcher` báo khi tệp đổi. |
| `miudesk` | Vòng lặp chính, khay hệ thống (`tray-icon`), cửa sổ cài đặt egui chạy ở tiến trình riêng (`--settings`). |
| `miu-wasm` | Giao diện C tối giản (`miu_*`) để trang web chạy cùng lõi và bộ vẽ. |

## Vòng lặp khung hình

1. Xử lý thông điệp Windows và menu khay.
2. Đọc chuột, `Pet::update(dt, input)`; lấy `Pet::drain_events()` để phát âm thanh, bật/tắt gừ gừ theo `is_purring()`.
3. Vẽ khung nhỏ quanh mèo; phần lẻ của vị trí được vẽ bên trong khung (subpixel) còn cửa sổ dời theo pixel nguyên.
4. `UpdateLayeredWindow`, rồi `DwmFlush` chờ lần làm tươi kế tiếp. Khi mèo ngủ, hạ xuống 20 khung/giây.

## Vì sao không dùng winit/softbuffer

Hai thư viện này không tạo được cửa sổ alpha từng điểm ảnh kèm bấm xuyên qua trên Windows. Gọi Win32 trực tiếp gọn và kiểm soát được hơn; khi làm macOS sẽ thêm module tương ứng trong `miu-platform`.
