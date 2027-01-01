//! Hình học 2D cho bộ vẽ trường khoảng cách: điểm, khối nón bo tròn và phép hoà mềm.

use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}

impl V2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn dot(self, o: V2) -> f32 {
        self.x * o.x + self.y * o.y
    }

    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn normalize_or(self, fallback: V2) -> V2 {
        let l = self.length();
        if l > 1e-6 { self * (1.0 / l) } else { fallback }
    }

    pub fn lerp(self, o: V2, t: f32) -> V2 {
        self + (o - self) * t
    }
}

impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        V2::new(self.x + o.x, self.y + o.y)
    }
}

impl Sub for V2 {
    type Output = V2;
    fn sub(self, o: V2) -> V2 {
        V2::new(self.x - o.x, self.y - o.y)
    }
}

impl Mul<f32> for V2 {
    type Output = V2;
    fn mul(self, k: f32) -> V2 {
        V2::new(self.x * k, self.y * k)
    }
}

/// Khoảng cách tới khối nón bo tròn nối tâm `a` (bán kính `ra`) và `b` (bán kính `rb`).
/// Âm ở bên trong. Trả về thêm vị trí dọc trục (0 ở `a`, 1 ở `b`).
pub fn round_cone(p: V2, a: V2, b: V2, ra: f32, rb: f32) -> (f32, f32) {
    let ba = b - a;
    let pa = p - a;
    let l2 = ba.dot(ba);
    let rr = ra - rb;
    let a2 = l2 - rr * rr;
    // Hai đầu trùng nhau, hoặc một hình tròn nằm trọn trong hình kia.
    if l2 < 1e-6 || a2 <= 1e-6 {
        let da = pa.length() - ra;
        let db = (p - b).length() - rb;
        return if da <= db { (da, 0.0) } else { (db, 1.0) };
    }
    let il2 = 1.0 / l2;
    let y = pa.dot(ba);
    let z = y - l2;
    let x = pa * l2 - ba * y;
    let x2 = x.dot(x);
    let y2 = y * y * l2;
    let z2 = z * z * l2;
    let k = rr.signum() * rr * rr * x2;
    let t = (y * il2).clamp(0.0, 1.0);
    if z.signum() * a2 * z2 > k {
        return ((x2 + z2).sqrt() * il2 - rb, t);
    }
    if y.signum() * a2 * y2 < k {
        return ((x2 + y2).sqrt() * il2 - ra, t);
    }
    (((x2 * a2 * il2).sqrt() + y * rr) * il2 - ra, t)
}

/// Hướng pháp tuyến gần đúng (hướng ra ngoài) của khối nón tại `p`, dùng để đổ sáng.
pub fn cone_normal(p: V2, a: V2, b: V2, t: f32) -> V2 {
    (p - a.lerp(b, t)).normalize_or(V2::new(0.0, -1.0))
}

/// Hoà mềm hai khoảng cách, bề rộng vùng hoà là `k`. Trả về khoảng cách và tỉ lệ lấy từ `a`.
pub fn smin(a: f32, b: f32, k: f32) -> (f32, f32) {
    if k <= 0.0 {
        return if a <= b { (a, 1.0) } else { (b, 0.0) };
    }
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    (b + (a - b) * h - k * h * (1.0 - h), h)
}

pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cone_is_a_circle_when_both_ends_meet() {
        let c = V2::new(10.0, 10.0);
        let (d, _) = round_cone(V2::new(15.0, 10.0), c, c, 3.0, 3.0);
        assert!((d - 2.0).abs() < 1e-4);
    }

    #[test]
    fn cone_distances_match_a_capsule() {
        let a = V2::new(0.0, 0.0);
        let b = V2::new(10.0, 0.0);
        // Giữa thân, phía trên: cách trục 5, bán kính 2.
        let (d, t) = round_cone(V2::new(5.0, 5.0), a, b, 2.0, 2.0);
        assert!((d - 3.0).abs() < 1e-4, "{d}");
        assert!((t - 0.5).abs() < 1e-4);
        // Phía sau đầu `a`.
        let (d, _) = round_cone(V2::new(-4.0, 0.0), a, b, 2.0, 2.0);
        assert!((d - 2.0).abs() < 1e-4, "{d}");
        // Bên trong.
        let (d, _) = round_cone(V2::new(3.0, 0.5), a, b, 2.0, 2.0);
        assert!(d < 0.0);
    }

    #[test]
    fn tapered_cone_is_thicker_at_the_wide_end() {
        let a = V2::new(0.0, 0.0);
        let b = V2::new(20.0, 0.0);
        let (near_a, _) = round_cone(V2::new(2.0, 5.0), a, b, 6.0, 2.0);
        let (near_b, _) = round_cone(V2::new(18.0, 5.0), a, b, 6.0, 2.0);
        assert!(near_a < 0.0 && near_b > 0.0, "{near_a} {near_b}");
    }

    #[test]
    fn nested_circles_fall_back_to_the_bigger_one() {
        let (d, _) = round_cone(
            V2::new(0.0, 9.0),
            V2::new(0.0, 0.0),
            V2::new(0.0, 1.0),
            8.0,
            2.0,
        );
        assert!((d - 1.0).abs() < 1e-4, "{d}");
    }

    #[test]
    fn smooth_min_is_never_above_min_and_fills_the_seam() {
        for (a, b) in [(1.0, 2.0), (-1.0, 0.5), (3.0, 3.0), (0.0, -4.0)] {
            let (d, h) = smin(a, b, 2.0);
            assert!(d <= a.min(b) + 1e-6);
            assert!((0.0..=1.0).contains(&h));
        }
        // Ở chỗ hai khối bằng nhau, phép hoà kéo bề mặt ra thêm k/4.
        let (d, _) = smin(1.0, 1.0, 2.0);
        assert!((d - 0.5).abs() < 1e-6);
        // Cách xa nhau hơn k thì như phép min thường.
        assert_eq!(smin(0.0, 5.0, 2.0).0, 0.0);
    }
}
