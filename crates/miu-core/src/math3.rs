//! Vector 3 chiều và phép chiếu của camera cho bộ xương.
//!
//! Hệ toạ độ của bộ xương: `x` hướng sang phải màn hình, `y` hướng vào sâu trong
//! màn hình (ra xa người xem), `z` hướng lên trời. Gốc là điểm giữa bốn chân trên mặt đất.

use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Vector đơn vị; trả về `fallback` nếu độ dài gần 0.
    pub fn normalize_or(self, fallback: Vec3) -> Vec3 {
        let len = self.length();
        if len > 1e-6 {
            self * (1.0 / len)
        } else {
            fallback
        }
    }

    pub fn lerp(self, o: Vec3, t: f32) -> Vec3 {
        self + (o - self) * t
    }

    /// Xoay quanh trục `z` (trục đứng) một góc `angle` radian.
    pub fn rotate_z(self, angle: f32) -> Vec3 {
        let (s, c) = angle.sin_cos();
        Vec3::new(self.x * c - self.y * s, self.x * s + self.y * c, self.z)
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, o: Vec3) {
        *self = *self + o;
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl SubAssign for Vec3 {
    fn sub_assign(&mut self, o: Vec3) {
        *self = *self - o;
    }
}

impl Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, k: f32) -> Vec3 {
        Vec3::new(self.x * k, self.y * k, self.z * k)
    }
}

impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x, -self.y, -self.z)
    }
}

/// Camera nhìn chếch từ trên xuống một góc cố định.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    /// sin và cos của góc nghiêng camera so với phương ngang.
    sin: f32,
    cos: f32,
}

impl Camera {
    /// Góc nghiêng mặc định: 25 độ, đủ thấy lưng mèo mà dáng vẫn rõ từ bên hông.
    pub const DEFAULT_TILT_DEG: f32 = 25.0;

    pub fn new(tilt_deg: f32) -> Self {
        let (sin, cos) = tilt_deg.to_radians().sin_cos();
        Self { sin, cos }
    }

    /// Chiếu một điểm 3D ra toạ độ màn hình (đơn vị thiết kế, `y` hướng xuống),
    /// gốc là điểm trên mặt đất dưới thân mèo.
    pub fn project(&self, p: Vec3) -> (f32, f32) {
        (p.x, -(p.z * self.cos + p.y * self.sin))
    }

    /// Độ sâu của điểm: càng lớn càng xa người xem. Dùng để vẽ từ xa tới gần.
    pub fn depth(&self, p: Vec3) -> f32 {
        p.y * self.cos - p.z * self.sin
    }

    /// Hệ số co của mặt đất theo chiều sâu trên màn hình (dùng để đổi chuyển động
    /// màn hình sang chuyển động trên mặt đất).
    pub fn ground_foreshortening(&self) -> f32 {
        self.sin
    }

    /// Hướng từ cảnh vật tới camera (vector đơn vị), dùng cho đổ bóng và quay mặt.
    pub fn toward_viewer(&self) -> Vec3 {
        Vec3::new(0.0, -self.cos, self.sin)
    }
}

impl Default for Camera {
    fn default() -> Self {
        Camera::new(Camera::DEFAULT_TILT_DEG)
    }
}

/// Góc chênh ngắn nhất từ `from` tới `to`, trong khoảng (-π, π].
pub fn angle_diff(from: f32, to: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let d = (to - from).rem_euclid(TAU);
    if d > PI { d - TAU } else { d }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn rotate_and_cross_follow_right_hand_rule() {
        let x = Vec3::new(1.0, 0.0, 0.0);
        let r = x.rotate_z(PI / 2.0);
        assert!((r - Vec3::new(0.0, 1.0, 0.0)).length() < 1e-6);
        assert!((x.cross(Vec3::new(0.0, 1.0, 0.0)) - Vec3::new(0.0, 0.0, 1.0)).length() < 1e-6);
    }

    #[test]
    fn camera_puts_higher_and_farther_points_higher_on_screen() {
        let cam = Camera::default();
        assert_eq!(cam.project(Vec3::ZERO), (0.0, 0.0));
        let up = cam.project(Vec3::new(0.0, 0.0, 10.0)).1;
        let far = cam.project(Vec3::new(0.0, 10.0, 0.0)).1;
        assert!(up < 0.0 && far < 0.0, "y màn hình hướng xuống");
        assert!(
            up < far,
            "đi lên trời dịch trên màn hình nhiều hơn đi vào sâu"
        );
        assert!(cam.depth(Vec3::new(0.0, 10.0, 0.0)) > cam.depth(Vec3::ZERO));
        assert!(cam.depth(cam.toward_viewer()) < 0.0);
    }

    #[test]
    fn angle_diff_takes_the_short_way() {
        assert!((angle_diff(0.1, -0.1) + 0.2).abs() < 1e-6);
        assert!((angle_diff(3.0, -3.0) - (2.0 * PI - 6.0)).abs() < 1e-5);
        assert!(angle_diff(0.0, PI) > 0.0);
    }
}
