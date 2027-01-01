//! Lò xo tắt dần cho chuyển động thứ cấp (đầu, tai, đuôi trễ nhịp rồi nảy về).
//!
//! Tham số hoá theo tần số dao động (Hz) và tỉ số tắt dần `zeta`:
//! `zeta < 1` có nảy quá đích, `zeta = 1` về đích nhanh nhất mà không nảy.
//! Tích phân Euler nửa ẩn với bước cố định 1/240 giây, nên kết quả gần như không
//! phụ thuộc tốc độ khung hình và không nổ khi khung hình bị giật.

use crate::math3::Vec3;

/// Bước tích phân cố định, giây.
pub const SUBSTEP: f32 = 1.0 / 240.0;

/// Thông số một lò xo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringParams {
    /// Tần số dao động riêng, Hz. Càng cao càng cứng.
    pub freq: f32,
    /// Tỉ số tắt dần. 1 là tắt dần tới hạn.
    pub zeta: f32,
}

impl SpringParams {
    pub const fn new(freq: f32, zeta: f32) -> Self {
        Self { freq, zeta }
    }

    fn coefficients(self) -> (f32, f32) {
        let omega = std::f32::consts::TAU * self.freq;
        (omega * omega, 2.0 * self.zeta * omega)
    }
}

/// Lò xo một chiều.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub value: f32,
    pub velocity: f32,
    /// Thời gian còn dư chưa đủ một bước tích phân.
    carry: f32,
}

impl Spring {
    pub fn new(value: f32) -> Self {
        Self {
            value,
            velocity: 0.0,
            carry: 0.0,
        }
    }

    /// Tiến `dt` giây về phía `target`.
    pub fn step(&mut self, target: f32, params: SpringParams, dt: f32) -> f32 {
        let (k, c) = params.coefficients();
        self.carry += dt.max(0.0);
        while self.carry >= SUBSTEP {
            self.carry -= SUBSTEP;
            let accel = k * (target - self.value) - c * self.velocity;
            self.velocity += accel * SUBSTEP;
            self.value += self.velocity * SUBSTEP;
        }
        self.value
    }

    /// Đẩy thêm vận tốc tức thời (ví dụ cú giật khi đổi động tác).
    pub fn kick(&mut self, impulse: f32) {
        self.velocity += impulse;
    }
}

/// Lò xo ba chiều, mỗi trục độc lập.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring3 {
    pub value: Vec3,
    pub velocity: Vec3,
    carry: f32,
}

impl Spring3 {
    pub fn new(value: Vec3) -> Self {
        Self {
            value,
            velocity: Vec3::ZERO,
            carry: 0.0,
        }
    }

    pub fn step(&mut self, target: Vec3, params: SpringParams, dt: f32) -> Vec3 {
        let (k, c) = params.coefficients();
        self.carry += dt.max(0.0);
        while self.carry >= SUBSTEP {
            self.carry -= SUBSTEP;
            let accel = (target - self.value) * k - self.velocity * c;
            self.velocity += accel * SUBSTEP;
            self.value += self.velocity * SUBSTEP;
        }
        self.value
    }

    /// Dời cả lò xo đi `delta` mà không đổi vận tốc (dùng khi gốc toạ độ di chuyển).
    pub fn shift(&mut self, delta: Vec3) {
        self.value += delta;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simulate(params: SpringParams, fps: f32, seconds: f32) -> (f32, f32) {
        let mut s = Spring::new(0.0);
        let mut peak = 0.0_f32;
        let dt = 1.0 / fps;
        for _ in 0..(seconds * fps).round() as usize {
            peak = peak.max(s.step(1.0, params, dt));
        }
        (s.value, peak)
    }

    #[test]
    fn settles_on_the_target() {
        let (v, _) = simulate(SpringParams::new(3.0, 0.7), 60.0, 3.0);
        assert!((v - 1.0).abs() < 1e-3, "v = {v}");
    }

    #[test]
    fn underdamped_overshoots_and_critical_does_not() {
        let (_, peak) = simulate(SpringParams::new(3.0, 0.35), 60.0, 2.0);
        assert!(peak > 1.15, "zeta thấp phải nảy quá đích: {peak}");
        let (_, peak) = simulate(SpringParams::new(3.0, 1.0), 60.0, 2.0);
        assert!(peak <= 1.0 + 1e-3, "tắt dần tới hạn không được nảy: {peak}");
    }

    #[test]
    fn result_does_not_depend_on_frame_rate() {
        let p = SpringParams::new(4.0, 0.5);
        for seconds in [0.1, 0.25, 0.6] {
            let (a, _) = simulate(p, 30.0, seconds);
            let (b, _) = simulate(p, 144.0, seconds);
            assert!((a - b).abs() < 0.03, "{seconds}s: 30fps={a}, 144fps={b}");
        }
    }

    #[test]
    fn stays_stable_through_a_long_frame_hitch() {
        let mut s = Spring::new(0.0);
        let p = SpringParams::new(12.0, 0.4);
        s.step(1.0, p, 0.5);
        assert!(
            s.value.is_finite() && (s.value - 1.0).abs() < 0.2,
            "v = {}",
            s.value
        );
    }

    #[test]
    fn spring3_shift_keeps_velocity_and_lags_behind_a_moving_anchor() {
        let p = SpringParams::new(3.0, 0.6);
        let mut s = Spring3::new(Vec3::ZERO);
        // Gốc dời sang phải 10 đơn vị: lò xo (toạ độ tương đối) lệch sang trái rồi đuổi về.
        s.shift(Vec3::new(-10.0, 0.0, 0.0));
        let v = s.step(Vec3::ZERO, p, 1.0 / 60.0);
        assert!(v.x < -9.0);
        for _ in 0..240 {
            s.step(Vec3::ZERO, p, 1.0 / 60.0);
        }
        assert!(s.value.length() < 0.05);
    }
}
