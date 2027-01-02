//! MiuDesk – người bạn nhỏ trên màn hình máy tính.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
#[cfg(any(windows, test))]
mod pacing;
#[cfg(any(windows, test))]
mod presence;
#[cfg(any(windows, test))]
mod screens;
#[cfg(windows)]
mod tray;
#[cfg(any(windows, test))]
mod trim;

fn main() {
    #[cfg(windows)]
    {
        // `--settings` giữ cho lối tắt cũ: giờ chỉ mở tệp cài đặt nằm cạnh rồi thoát.
        let result = if std::env::args().any(|a| a == "--settings") {
            app::open_settings().map_err(Into::into)
        } else {
            app::run()
        };
        if let Err(e) = result {
            eprintln!("MiuDesk gặp lỗi: {e}");
            std::process::exit(1);
        }
    }
    #[cfg(not(windows))]
    {
        eprintln!("Bản này hiện chỉ chạy trên Windows. macOS sẽ có ở giai đoạn sau.");
        std::process::exit(1);
    }
}
