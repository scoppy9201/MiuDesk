# Phát hành

1. Cập nhật `version` trong `Cargo.toml` gốc và chuyển mục "Chưa phát hành" của `CHANGELOG.md` thành phiên bản mới.
2. Tạo tag `vX.Y.Z` trên `main`; workflow `release.yml` build `miudesk.exe` và đính vào GitHub Release.
3. Tải bản phát hành về chạy thử trên Windows sạch trước khi công bố.
