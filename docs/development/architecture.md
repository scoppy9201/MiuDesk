---
title: Kiến trúc
order: 1
---

# Kiến trúc MiuDesk

```
miudesk (bin) ──► miu-config ──► serde_json
     ├──► miu-platform ──► Win32 (cửa sổ layered, chuột trên mèo, DPI, DWM)
     │
     ├──► miu-audio ──► rodio (chỉ Windows; phần tổng hợp thuần Rust)
     ├──► miu-render ──► tiny-skia
     │        ▲
     └──► miu-core ◄── miu-wasm (cdylib) ◄── website (Vue)
```

| Crate | Vai trò |
|---|---|
| `miu-core` | `Pet`: chuyển động có gia tốc, máy trạng thái (đứng, đi, chạy, ngồi, ngủ, giật mình, ngáp, liếm chân, rình, vồ, được vuốt ve, vả, nằm ngửa, bị xách, chóng mặt), `Pose` đã làm mượt, `Rig` bộ xương 3D có lò xo. Thuần Rust, không phụ thuộc ngoài. |
| `miu-audio` | Tổng hợp tiếng mèo bằng nguồn răng cưa qua các bộ cộng hưởng formant (meo, mew, mrrp, ngáp) và vòng gừ gừ; `Player` (rodio) phát trên Windows. Ví dụ `export_wav` xuất tệp để nghe thử. |
| `miu-render` | `Appearance` (ngoại hình sinh từ tên: màu, kiểu lông, tỉ lệ, phụ kiện; `appearance(cfg)` chọn theo cấu hình, kể cả nhân vật tự tạo). Vẽ nhân vật vector từ `Pose` và `Appearance`: thân, chân, đuôi thon, đầu, tô chuyển màu. Ví dụ `preview` xuất PNG. |
| `miu-platform` | Cửa sổ `WS_EX_LAYERED` trong suốt từng điểm ảnh, không lấy focus. Bấm xuyên qua (`WS_EX_TRANSPARENT`) trừ khi con trỏ nằm trên hình mèo; khi đó cú bấm, lăn chuột tới thủ tục cửa sổ và `SetCapture` giữ chuột lúc kéo. `GetCursorPos`, vùng làm việc theo màn hình, DPI theo màn hình, `DwmFlush` để bám nhịp màn hình. |
| `miu-config` | `Config` lưu ở `%APPDATA%\MiuDesk\config.json`, ghi qua tệp tạm rồi đổi tên; `Watcher` báo khi tệp đổi. |
| `miudesk` | Vòng lặp chính, khay hệ thống (`tray-icon`); khay mở `miudesk-settings.exe` nằm cạnh ở tiến trình riêng. Không phụ thuộc GPUI nên tệp chỉ khoảng 1 MB. |
| `miudesk-settings` | Tệp chạy cửa sổ cài đặt: gọi `miu-settings` với phần chạy cùng Windows của `miu-platform`. Chạy được cả trên Linux để thử giao diện. |
| `miu-settings` | Cửa sổ cài đặt dựng bằng GPUI và gpui-component: thanh danh mục bên trái, nhóm dòng cài đặt, sân khấu có nhân vật sống, màu nhấn Gừng hoặc Trà xanh. |
| `miu-wasm` | Giao diện C tối giản (`miu_*`) để trang web chạy cùng lõi và bộ vẽ. |

## Vòng lặp khung hình

1. Xử lý thông điệp Windows và menu khay.
2. Đọc vị trí con trỏ và chuột trên mèo (`Overlay::take_mouse`), `Pet::update(dt, input)`, giữ mèo trong vùng làm việc của màn hình (`Pet::confine`); lấy `Pet::drain_events()` để phát âm thanh, bật/tắt gừ gừ theo `is_purring()`.
3. Vẽ khung nhỏ quanh mèo; phần lẻ của vị trí được vẽ bên trong khung (subpixel) còn cửa sổ dời theo pixel nguyên.
4. `UpdateLayeredWindow`, rồi `DwmFlush` chờ lần làm tươi kế tiếp. Khi mèo ngủ, hạ xuống 20 khung/giây.

## Bộ xương và lò xo

`Pet` giữ một `Rig`: bộ xương 3D gồm hông, lưng, ngực, cổ, đầu, mũi, hai tai, bốn chân (gốc, gối, bàn chân) và đuôi 10 đốt.

1. `rig::target_skeleton(&Pose)` dựng tư thế mong muốn từ các mức trong `Pose`: dáng bước (đi lần lượt từng chân, chạy thì phi), ngồi, ngủ cuộn tròn, rình, giật mình, nằm ngửa, bị xách, liếm chân, ngáp, nhảy vồ, được vuốt ve, vả, chóng mặt; thêm thở, nghiêng theo gia tốc, nhìn theo con trỏ và sóng vẫy đuôi. Cuối cùng xoay cả bộ xương theo `Pose::heading`.
2. `Rig::update` kéo từng khớp về đích bằng lò xo (`spring.rs`, bước cố định 1/240 giây nên không phụ thuộc tốc độ khung hình). Thân cứng, đầu vừa, tai và đuôi mềm nên trễ nhịp rồi nảy về. Quãng mèo vừa đi được trừ vào mọi lò xo, tạo quán tính.
3. Đuôi: mỗi đốt theo lò xo riêng rồi được kéo lại đúng độ dài. Gối giải bằng IK hai đoạn từ gốc và bàn chân.
4. Đổi trạng thái thì một lò xo co giãn bị đẩy: giật mình vươn cao, ngồi xuống nén thấp.
5. Sau khi qua lò xo, thân, cổ, đầu, tai giữ độ dài xương trong khoảng ±20% và bàn chân không xa gốc chân hơn chiều dài chân, nên bị lắc mạnh cũng không bị kéo dài.

`Pose::heading` xoay như bị dắt dây theo hướng chạy (chuyển động dọc màn hình được đổi thành đi vào sâu với hệ số 0,62). Đứng yên thì mèo quay 3/4 về phía người xem. Khi phải quay ngược chiều, mèo luôn quay qua phía trước để người xem thấy mặt.

Toạ độ thế giới: `x` sang phải, `y` vào sâu màn hình, `z` lên trời. `Camera` nhìn chếch 25 độ; `project` đổi điểm 3D ra toạ độ màn hình, `depth` dùng để vẽ từ xa tới gần.

## Bộ vẽ trường khoảng cách

`CatRenderer::render_rig` vẽ mèo từ bộ xương (`miu-render/src/sdf/`):

1. `shapes.rs` chiếu các khớp lên màn hình và bọc bằng khối nón bo tròn, chia thành lớp: thân (kèm chân phía gần), đầu (má, mõm, tai), đuôi, từng chân phía xa. Lớp được xếp từ xa tới gần theo độ sâu trên mặt đất, nên khi mèo quay lưng, đuôi tự ra trước và đầu lùi sau thân.
2. `raster.rs` tính khoảng cách tới lớp ở từng điểm ảnh. Các khối trong lớp hoà mềm (smooth min). Mép khử răng cưa theo khoảng cách, viền đều ở mọi tỉ lệ, chân gần có đường gấp mờ trên thân. Sáng tối tính theo pháp tuyến của khối phồng, đèn chiếu từ trên chếch trái. Ô 8×8 pixel chỉ xét các khối ở gần nên mỗi khung hình tốn khoảng 1 ms ở tỉ lệ 1.
3. Hoa văn gắn vào toạ độ của khối: vằn theo chiều dọc sống lưng, bụng và yếm theo phía dưới thân, khoanh vằn theo độ dài đuôi, mảng tam thể theo toạ độ thân và đầu.
4. `face.rs` đặt mắt, mũi, miệng, ria, vằn trán, má hồng và phụ kiện lên mặt cầu của đầu theo `Skeleton::head_basis`. Chi tiết chỉ hiện khi hướng về người xem và co hẹp dần khi xoay ra mép.

Một đơn vị bộ xương bằng `rig::PIXELS_PER_UNIT` pixel ở tỉ lệ 1; `Pet::scale` dùng cùng hệ số nên quán tính của lò xo khớp với quãng mèo đi trên màn hình.

Xem chuyển động của bộ xương: `cargo run -p miu-render --example rig -- preview`.

## Vì sao không dùng winit/softbuffer

Hai thư viện này không tạo được cửa sổ alpha từng điểm ảnh kèm bấm xuyên qua trên Windows. Gọi Win32 trực tiếp gọn và kiểm soát được hơn; khi làm macOS sẽ thêm module tương ứng trong `miu-platform`.
