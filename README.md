# MiuDesk 🐱

**Người bạn nhỏ trên màn hình máy tính.** Một chú mèo vector chạy theo con trỏ chuột, ngồi chờ khi bạn dừng tay, cuộn tròn ngủ khi bạn đi vắng và giật mình khi bạn bấm vào nó. Viết hoàn toàn bằng Rust, giao diện tiếng Việt.

## Tính năng hiện có (v0.1)

- Cửa sổ trong suốt, luôn nằm trên, chuột bấm xuyên qua: không cản trở công việc.
- Chuyển động có gia tốc, quán tính, thân nghiêng và đuôi đung đưa theo lò xo; bám nhịp màn hình; tự đổi giữa đứng, đi, chạy, ngồi, ngủ, giật mình.
- Mỗi tên một chú mèo: gõ tên là ra màu lông, kiểu lông (mướp, tam thể, Xiêm, tuxedo...), màu mắt và phụ kiện riêng. Chạy `miudesk --ten Mochi` để đón mèo của bạn.
- Nhân vật vẽ bằng vector nên sắc nét ở mọi DPI.
- Biết chơi: ngáp, liếm chân, rình rồi vồ con trỏ khi bạn rê chuột lắc lư sát bên.
- Có tiếng meo, "mrrp", gừ gừ, tổng hợp bằng code (không dùng tệp âm thanh).
- Biểu tượng ở khay hệ thống: tạm ẩn, tắt tiếng, thoát.
- Nhẹ: chỉ vẽ một khung nhỏ quanh chú mèo, giảm nhịp khung hình khi mèo ngủ.

## Chạy thử

Cần [Rust](https://rustup.rs) bản stable và Windows 10/11.

```sh
cargo run --release -p miudesk
```

Xem nhanh các tư thế dưới dạng ảnh PNG (chạy được trên mọi hệ điều hành):

```sh
cargo run -p miu-render --example preview -- preview
```

## Cấu trúc

| Thư mục | Vai trò |
|---|---|
| `crates/miu-core` | Chuyển động, máy trạng thái hành vi, tư thế hoạt ảnh. Không phụ thuộc hệ điều hành. |
| `crates/miu-audio` | Tiếng mèo tổng hợp bằng code và trình phát. |
| `crates/miu-render` | Vẽ nhân vật vector bằng `tiny-skia`. |
| `crates/miu-platform` | Cửa sổ trong suốt, chuột toàn cục, DPI (Windows). |
| `crates/miudesk` | Chương trình chính và khay hệ thống. |
| `crates/miu-wasm` | Chú mèo chạy trong trình duyệt cho trang giới thiệu. |
| `website/` | Trang giới thiệu (Vite + Vue + Tailwind). |
| `docs/` | [Kiến trúc](docs/ARCHITECTURE.md), [triết lý thiết kế](docs/DESIGN_PHILOSOPHY.md). |
| `.agents/` | Quy tắc và quy trình cho người đóng góp và công cụ AI. |
| `packaging/`, `scripts/` | Đóng gói và script build. |

## Trang giới thiệu

```sh
bash scripts/build-wasm.sh
cd website && npm install && npm run dev
```

## Lộ trình

Xem [ROADMAP.md](ROADMAP.md). Đóng góp: [CONTRIBUTING.md](CONTRIBUTING.md).

## Giấy phép

Mã nguồn phát hành theo hai giấy phép, bạn được chọn một: [MIT](LICENSE-MIT) hoặc [Apache 2.0](LICENSE-APACHE).
Nhân vật và hình vẽ là sáng tác riêng của dự án, không lấy từ sản phẩm khác.
