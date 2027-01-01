//! Lớp nền tảng của MiuDesk: cửa sổ trong suốt luôn nằm trên, chuột trên mèo, vùng làm việc của màn hình, DPI.
//!
//! Hiện có bản Windows. Các hệ điều hành khác sẽ thêm module riêng cùng giao diện.

#[cfg(windows)]
pub mod autostart;
#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use crate::windows::{MouseButton, MouseInput, Overlay};

/// Trả phần bộ nhớ không dùng tới của tiến trình cho hệ điều hành (Windows: thu nhỏ
/// working set). Trang nào cần lại sẽ được nạp lại, nên chỉ gọi lúc yên.
#[cfg(windows)]
pub fn trim_memory() {
    use ::windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
    // AN TOÀN: GetCurrentProcess trả tay cầm giả luôn hợp lệ; (MAX, MAX) là cách
    // Windows quy định để yêu cầu thu nhỏ working set hết mức.
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}
