//! MiuDesk – người bạn nhỏ trên màn hình máy tính.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod tray;

fn main() {
    #[cfg(windows)]
    if let Err(e) = app::run() {
        eprintln!("MiuDesk gặp lỗi: {e}");
        std::process::exit(1);
    }
    #[cfg(not(windows))]
    {
        eprintln!("Bản này hiện chỉ chạy trên Windows. macOS sẽ có ở giai đoạn sau.");
        std::process::exit(1);
    }
}
