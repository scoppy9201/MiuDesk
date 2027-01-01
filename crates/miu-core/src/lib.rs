//! Lõi của MiuDesk: chuyển động, máy trạng thái hành vi và tư thế hoạt ảnh.
//!
//! Crate này không phụ thuộc hệ điều hành hay bộ vẽ, nên dùng chung được cho
//! app desktop, trang web (WASM) và kiểm thử.

pub mod behavior;
pub mod math;
pub mod pose;

pub use behavior::{Event, Input, Pet, PetConfig, State};
pub use math::Vec2;
pub use pose::Pose;
