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

## Việc còn lại

- Bộ cài `.msi` (WiX hoặc `cargo-dist`) có biểu tượng ứng dụng.
- Ký số tệp để SmartScreen và Smart App Control không chặn.
- Tự cập nhật có kiểm chữ ký.
