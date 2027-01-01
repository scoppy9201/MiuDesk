//! Lớp nền tảng của MiuDesk: cửa sổ trong suốt luôn nằm trên, chuột toàn cục, DPI.
//!
//! Hiện có bản Windows. Các hệ điều hành khác sẽ thêm module riêng cùng giao diện.

#[cfg(windows)]
pub mod autostart;
#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use crate::windows::Overlay;
