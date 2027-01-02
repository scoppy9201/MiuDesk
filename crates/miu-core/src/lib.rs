//! Lõi của MiuDesk: chuyển động, máy trạng thái hành vi và tư thế hoạt ảnh.
//!
//! Crate này không phụ thuộc hệ điều hành hay bộ vẽ, nên dùng chung được cho
//! app desktop, trang web (WASM) và kiểm thử.

pub mod behavior;
pub mod emotion;
pub mod food;
pub mod math;
pub mod math3;
pub mod pose;
pub mod rig;
pub mod spring;
pub mod toy;

pub use behavior::{Button, Event, Input, Pet, PetConfig, State, Trick};
pub use emotion::Emotion;
pub use food::Food;
pub use math::Vec2;
pub use math3::{Camera, Vec3};
pub use pose::Pose;
pub use rig::{Rig, Skeleton};
pub use toy::{Toy, ToyKind};
