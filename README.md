<div align="center">

<img src="website/public/favicon.svg" alt="" width="96" />

# MiuDesk

**Người bạn nhỏ trên màn hình máy tính.**

Một chú mèo (hay thỏ, cáo, cún…) chạy theo con trỏ chuột, ngồi chờ khi bạn dừng tay, ngáp, rình vồ con trỏ và cuộn tròn ngủ khi bạn đi vắng. Viết bằng Rust, giao diện tiếng Việt, mã nguồn mở.

[![CI](https://github.com/scoppy9201/MiuDesk/actions/workflows/ci.yml/badge.svg)](https://github.com/scoppy9201/MiuDesk/actions/workflows/ci.yml)
[![Giấy phép](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-ef8f3c)](#giấy-phép)
![Rust](https://img.shields.io/badge/Rust-2024-2b1e16)
![Nền tảng](https://img.shields.io/badge/platform-Windows%2010%2F11-6aa85a)

[Trang giới thiệu](https://scoppy9201.github.io/MiuDesk/) · [Tài liệu](https://scoppy9201.github.io/MiuDesk/docs/guide/introduction) · [Tải về](https://github.com/scoppy9201/MiuDesk/releases) · [Báo lỗi](https://github.com/scoppy9201/MiuDesk/issues)

<br />

<img src="docs/media/play.png" alt="Mèo mướp đi theo con trỏ, thỏ trắng gặm cà rốt, cáo vả cuộn len" width="720" />

</div>

## Tính năng

- **Không cản việc:** cửa sổ trong suốt, luôn nằm trên, chuột bấm xuyên qua.
- **Chuyển động mềm:** có gia tốc và quán tính; thân nghiêng theo hướng chạy, đuôi đung đưa như lò xo; bám nhịp làm tươi của màn hình.
- **Biết chơi:** đi, chạy, ngồi, ngáp, liếm chân, rình rồi vồ con trỏ, ngủ khi bạn vắng mặt.
- **Chơi cùng bạn:** bấm để vuốt ve, chuột phải bị vả, lăn chuột thì nằm ngửa, kéo để xách đi, lắc mạnh là chóng mặt.
- **46 nhân vật dựng sẵn** chia nhóm Mèo, Bạn thú, Lễ hội: mèo nhiều kiểu lông, cáo, thỏ, gấu, gấu trúc, cún, hổ con, hamster, gấu mèo, gấu trúc đỏ, chuột nhắt, dê con, rồng con; mỗi loài có dáng và tiếng riêng.
- **Mỗi tên một chú mèo:** tên quyết định màu lông, kiểu lông (mướp, tam thể, Xiêm, tuxedo…), màu mắt và phụ kiện.
- **Có tiếng kêu:** tiếng meo, "mrrp" và gừ gừ được tổng hợp bằng code, không dùng tệp âm thanh.
- **Cửa sổ cài đặt tiếng Việt:** tên, kích thước, tốc độ, âm lượng, chạy cùng Windows. Thay đổi áp dụng ngay.
- **Nhẹ:** chỉ vẽ một khung nhỏ quanh mèo và giảm nhịp khung hình khi mèo ngủ. Vẽ bằng vector nên sắc nét ở mọi DPI.

<p align="center"><img src="docs/media/characters.png" alt="46 nhân vật dựng sẵn của MiuDesk" width="860" /></p>

Ảnh trên do chính bộ vẽ của MiuDesk xuất ra: `cargo run --release -p miu-render --example media -- docs/media`.

## Cài đặt

Tải `miudesk-windows-x64.zip` ở trang [Releases](https://github.com/scoppy9201/MiuDesk/releases), giải nén rồi chạy `miudesk.exe`. Cần Windows 10 hoặc 11; bản macOS đang được làm.

Tệp chưa được ký số nên Windows SmartScreen có thể cảnh báo: bấm **Thông tin thêm → Vẫn chạy**. Xem [cách xử lý](https://scoppy9201.github.io/MiuDesk/docs/guide/troubleshooting) nếu Smart App Control chặn.

Build từ mã nguồn cần [Rust](https://rustup.rs) bản stable:

```sh
cargo run --release -p miudesk
```

## Sử dụng

| Việc | Cách làm |
|---|---|
| Mở cài đặt | Bấm chuột phải biểu tượng mèo ở khay hệ thống → **Cài đặt…** |
| Tạm ẩn, tắt tiếng, thoát | Menu ở khay hệ thống |
| Thử nhanh một chú mèo | `miudesk --name Mochi` |
| Chỉ mở cửa sổ cài đặt | `miudesk --settings` |

Cấu hình nằm ở `%APPDATA%\MiuDesk\config.json`. Chi tiết xem [hướng dẫn sử dụng](docs/guide/usage.md).

## Cấu trúc thư mục

```text
crates/
  miu-core/       chuyển động, máy trạng thái hành vi, tư thế (không phụ thuộc hệ điều hành)
  miu-render/     vẽ nhân vật vector bằng tiny-skia, ngoại hình theo tên
  miu-audio/      tổng hợp tiếng mèo và trình phát
  miu-config/     đọc, ghi và theo dõi tệp cấu hình
  miu-platform/   cửa sổ trong suốt, chuột toàn cục, DPI, chạy cùng Windows
  miu-wasm/       chú mèo chạy trong trình duyệt
  miudesk/        chương trình chính, khay hệ thống, cửa sổ cài đặt
docs/
  guide/          hướng dẫn cho người dùng
  development/    tài liệu cho người phát triển
website/          trang giới thiệu và tài liệu (Vite + Vue + Tailwind)
scripts/          check.sh, review.py, build-wasm.sh
.github/          CI, tự động merge, phát hành, mẫu Issue và PR
.agents/          quy tắc cho người đóng góp và công cụ AI
```

Xem thêm [kiến trúc](docs/development/architecture.md).

## Phát triển

```sh
bash scripts/check.sh          # fmt, clippy, test, review chất lượng mã
bash scripts/check.sh --full   # thêm clippy Windows, wasm và build website

bash scripts/build-wasm.sh     # chạy website ở máy
cd website && npm install && npm run dev
```

Pull request vào `dev` được CI kiểm tra và tự merge khi đạt. Quy trình xem [CONTRIBUTING.md](CONTRIBUTING.md) và [.github/CI.md](.github/CI.md).

## Sắp tới

- Bản macOS.
- Thêm trò chơi: đuổi bóng len, nằm trên thanh tác vụ.
- Bộ cài đặt có ký số.

## Giấy phép

Mã nguồn dùng hai giấy phép, bạn chọn một: [MIT](LICENSE-MIT) hoặc [Apache 2.0](LICENSE-APACHE).

Nhân vật và hình vẽ là sáng tác riêng của dự án, không lấy từ sản phẩm khác.
