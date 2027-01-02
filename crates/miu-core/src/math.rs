use std::ops::{Add, AddAssign, Mul, Sub};

/// Vector 2 chiều theo toạ độ màn hình (trục y hướng xuống).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    /// Giới hạn độ dài vector không vượt quá `max`.
    pub fn clamp_length(self, max: f32) -> Self {
        let len = self.length();
        if len > max && len > 0.0 {
            self * (max / len)
        } else {
            self
        }
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x + o.x, self.y + o.y)
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, o: Vec2) {
        self.x += o.x;
        self.y += o.y;
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x - o.x, self.y - o.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f32) -> Vec2 {
        Vec2::new(self.x * k, self.y * k)
    }
}

/// Tiến dần `current` về `target` theo hàm mũ, không phụ thuộc tốc độ khung hình.
pub fn approach(current: f32, target: f32, rate: f32, dt: f32) -> f32 {
    current + (target - current) * (1.0 - (-rate * dt).exp())
}

/// Như  nhưng tiến lên (đích lớn hơn) và lùi về với hai tốc độ khác nhau:
/// vào động tác nhanh, ra từ tốn để không giật.
pub fn ease(current: f32, target: f32, rise: f32, fall: f32, dt: f32) -> f32 {
    let rate = if target > current { rise } else { fall };
    approach(current, target, rate, dt)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ease_rises_fast_and_falls_slowly() {
        let dt = 1.0 / 60.0;
        let (mut up, mut down) = (0.0, 1.0);
        for _ in 0..6 {
            up = ease(up, 1.0, 18.0, 6.0, dt);
            down = ease(down, 0.0, 18.0, 6.0, dt);
        }
        assert!(up > 0.8, "vào nhanh: {up}");
        assert!(down > 0.3, "ra từ tốn: {down}");
    }
}
