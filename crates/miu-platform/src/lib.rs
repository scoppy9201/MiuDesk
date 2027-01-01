//! Lớp nền tảng của MiuDesk: cửa sổ trong suốt luôn nằm trên, chuột trên mèo, vùng làm việc của màn hình, DPI.
//!
//! Hiện có bản Windows. Các hệ điều hành khác sẽ thêm module riêng cùng giao diện.

#[cfg(windows)]
pub mod autostart;
#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use crate::windows::{MouseButton, MouseInput, Overlay};
