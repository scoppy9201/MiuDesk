---
title: Đóng gói và phát hành
order: 8
---

# Đóng gói và phát hành

Workflow [release.yml](https://github.com/scoppy9201/MiuDesk/blob/main/.github/workflows/release.yml) chạy khi đẩy tag `v*` lên `main`: build `miudesk.exe` và `miudesk-settings.exe` bản release trên Windows, đóng vào `miudesk-windows-x64.zip` rồi đính cả zip, hai tệp và `SHA256SUMS.txt` vào GitHub Release. Nội dung bản phát hành lấy từ mục cùng số phiên bản trong `CHANGELOG.md` (`scripts/release_notes.py`); thiếu mục đó thì workflow dừng.

## Các bước

1. Cập nhật `version` trong `Cargo.toml` gốc.
2. Chuyển mục "Chưa phát hành" trong `CHANGELOG.md` thành phiên bản mới.
3. Gộp vào `main`, rồi tạo tag: `git tag v0.2.0 && git push origin v0.2.0`.
4. Tải bản vừa phát hành về chạy thử trên một máy Windows sạch.

## Ký số

Tệp `.exe` chưa ký bị Smart App Control chặn hẳn và SmartScreen cảnh báo. Workflow phát hành ký tệp qua [SignPath Foundation](https://signpath.org), dịch vụ ký số miễn phí cho dự án mã nguồn mở. Chứng chỉ đứng tên SignPath Foundation; khoá riêng nằm trong phần cứng của họ, không ở trong repo hay máy ai.

Cách chạy: workflow build `miudesk.exe` và `miudesk-settings.exe`, đưa cả hai lên làm artifact, SignPath lấy về ký theo chính sách đã duyệt rồi trả lại; workflow kiểm chữ ký bằng `Get-AuthenticodeSignature` từng tệp trước khi đóng zip, tính SHA-256 và đính vào Release. Chưa có khoá thì bỏ qua các bước này và phát hành bản chưa ký kèm cảnh báo.

Việc của chủ repo, làm một lần:

1. Nộp đơn tại [signpath.org/apply](https://signpath.org/apply). Điều kiện chính: giấy phép mã nguồn mở (MIT OR Apache-2.0 đạt), repo công khai, build trên máy chủ của GitHub, có trang giới thiệu và chính sách quyền riêng tư (đã có trong `docs/guide/privacy.md`).
2. Khi được duyệt, trong SignPath tạo project `MiuDesk`, signing policy `release-signing`, artifact configuration ký hai tệp `miudesk.exe` và `miudesk-settings.exe` (PE) trong gói zip của artifact, và nối với repo qua GitHub.
3. Trong repo GitHub, **Settings → Secrets and variables → Actions**:
   - Secret `SIGNPATH_API_TOKEN`: token API của SignPath.
   - Variable `SIGNPATH_ORGANIZATION_ID`: mã tổ chức trong SignPath.
   - Tuỳ chọn `SIGNPATH_PROJECT_SLUG`, `SIGNPATH_SIGNING_POLICY_SLUG` nếu đặt tên khác `MiuDesk`, `release-signing`.
4. Đẩy tag phát hành. Mỗi yêu cầu ký cần người duyệt trên SignPath theo chính sách của họ.

Chỉ bản phát hành từ workflow được ký. Tệp tự build trên máy vẫn chưa ký nên vẫn có thể bị Smart App Control chặn; khi đó build và thử trong WSL (xem [Build và kiểm tra](building.md)).

## Việc còn lại

- Bộ cài `.msi` (WiX hoặc `cargo-dist`) có biểu tượng ứng dụng.
- Tự cập nhật có kiểm chữ ký.
