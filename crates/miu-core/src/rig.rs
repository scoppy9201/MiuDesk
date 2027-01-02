//! Bộ xương 3D của mèo và lò xo cho từng khớp.
//!
//! Mỗi khung hình, [`target_skeleton`] dựng tư thế mong muốn từ [`Pose`] (các mức đi,
//! ngồi, ngủ…), rồi [`Rig`] kéo từng khớp về đó bằng lò xo riêng: thân chắc, đầu vừa,
//! tai và đuôi mềm. Nhờ vậy đầu, tai, đuôi trễ nhịp rồi nảy về một cách tự nhiên.
//!
//! Toạ độ cục bộ của mèo: `x` hướng về phía trước (mũi), `y` sang trái thân mèo,
//! `z` lên trời. Toạ độ thế giới xoay cục bộ quanh trục đứng một góc `heading`;
//! xem [`crate::math3`] về hướng các trục thế giới.

use std::f32::consts::{PI, TAU};

use crate::behavior::State;
use crate::food::Food;
use crate::math3::Vec3;
use crate::pose::Pose;
use crate::spring::{Spring, Spring3, SpringParams};

/// Số đốt đuôi (không tính gốc đuôi).
/// Số pixel cho một đơn vị bộ xương khi mèo ở cỡ mặc định (tỉ lệ 1).
pub const PIXELS_PER_UNIT: f32 = 1.35;
pub const TAIL_SEGMENTS: usize = 10;
/// Độ cao cả thân được nhấc lên khi bị xách, đơn vị bộ xương.
pub const DANGLE_LIFT: f32 = 12.0;
const TAIL_SEGMENT_LEN: f32 = 4.6;

/// Chiều dài hai đoạn chân: từ gốc tới gối, từ gối tới bàn chân.
const FRONT_LEG: (f32, f32) = (14.0, 14.5);
const BACK_LEG: (f32, f32) = (15.0, 14.0);

/// Thứ tự chân trong [`Skeleton::legs`].
pub const FRONT_LEFT: usize = 0;
pub const FRONT_RIGHT: usize = 1;
pub const BACK_LEFT: usize = 2;
pub const BACK_RIGHT: usize = 3;

/// Một chân: gốc (vai hoặc hông), gối và bàn chân.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Leg {
    pub root: Vec3,
    pub knee: Vec3,
    pub paw: Vec3,
}

/// Vị trí mọi khớp, theo toạ độ thế giới tương đối với điểm đứng của mèo.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Skeleton {
    pub hips: Vec3,
    pub spine: Vec3,
    pub chest: Vec3,
    pub neck: Vec3,
    /// Tâm đầu.
    pub head: Vec3,
    /// Đầu mũi; hướng từ `head` tới `snout` là hướng mặt.
    pub snout: Vec3,
    pub ear_left: Vec3,
    pub ear_right: Vec3,
    pub legs: [Leg; 4],
    /// `tail[0]` là gốc đuôi, `tail[TAIL_SEGMENTS]` là chóp đuôi.
    pub tail: [Vec3; TAIL_SEGMENTS + 1],
}

impl Skeleton {
    /// Ba trục của đầu: phía trước, bên trái, phía trên (đều là vector đơn vị).
    /// Bộ vẽ dùng để đặt mắt, mũi, miệng cho xoay theo đầu.
    pub fn head_basis(&self) -> (Vec3, Vec3, Vec3) {
        let forward = (self.snout - self.head).normalize_or(Vec3::new(1.0, 0.0, 0.0));
        let ears = (self.ear_left + self.ear_right) * 0.5 - self.head;
        let left = (self.ear_left - self.ear_right)
            .normalize_or(forward.cross(Vec3::new(0.0, 0.0, 1.0)) * -1.0);
        let up = forward
            .cross(left)
            .normalize_or(ears.normalize_or(Vec3::new(0.0, 0.0, 1.0)));
        let left = up.cross(forward).normalize_or(left);
        (forward, left, up)
    }

    /// Mọi điểm của bộ xương, để kiểm tra hoặc tính khung bao.
    pub fn points(&self) -> impl Iterator<Item = Vec3> + '_ {
        [
            self.hips,
            self.spine,
            self.chest,
            self.neck,
            self.head,
            self.snout,
            self.ear_left,
            self.ear_right,
        ]
        .into_iter()
        .chain(self.legs.iter().flat_map(|l| [l.root, l.knee, l.paw]))
        .chain(self.tail.iter().copied())
    }

    /// Cả bộ xương xoay thêm `yaw` quanh trục đứng qua gốc toạ độ, như đổi góc nhìn.
    pub fn turned(&self, yaw: f32) -> Skeleton {
        self.map(|q| q.rotate_z(yaw))
    }

    fn map(&self, f: impl Fn(Vec3) -> Vec3) -> Skeleton {
        let leg = |l: &Leg| Leg {
            root: f(l.root),
            knee: f(l.knee),
            paw: f(l.paw),
        };
        Skeleton {
            hips: f(self.hips),
            spine: f(self.spine),
            chest: f(self.chest),
            neck: f(self.neck),
            head: f(self.head),
            snout: f(self.snout),
            ear_left: f(self.ear_left),
            ear_right: f(self.ear_right),
            legs: [
                leg(&self.legs[0]),
                leg(&self.legs[1]),
                leg(&self.legs[2]),
                leg(&self.legs[3]),
            ],
            tail: self.tail.map(&f),
        }
    }
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Quãng đường thân đi trong một chu kỳ bước khi đi bộ, theo đơn vị bộ xương.
/// Bằng `PetConfig::stride` đổi ra đơn vị (38 px ở tỉ lệ 1); khi chạy bước dài thêm
/// `RUN_STRIDE` lần. Bàn chân chạm đất quét đúng quãng này nên không bị trượt.
pub const STRIDE_UNITS: f32 = 38.0 / PIXELS_PER_UNIT;
pub const RUN_STRIDE: f32 = 1.77;

/// Bàn chân trong một chu kỳ bước: `u` là pha 0..1, `stance` là phần thời gian chạm đất.
/// Trả về (dịch trước sau từ -1 tới 1, độ nhấc 0..1).
///
/// Lúc chạm đất bàn chân lùi đều (đứng yên so với mặt đất). Lúc vung, đường đi là
/// đường cong Hermite có vận tốc đầu và cuối khớp với lúc chạm đất, nên chân không
/// khựng lại ở điểm nhấc lên và đặt xuống.
fn foot_cycle(u: f32, stance: f32) -> (f32, f32) {
    let u = u.rem_euclid(1.0);
    if u < stance {
        (1.0 - 2.0 * u / stance, 0.0)
    } else {
        let s = (u - stance) / (1.0 - stance);
        // Vận tốc lúc chạm đất, đổi sang thang của `s`.
        let m = -2.0 * (1.0 - stance) / stance;
        let (s2, s3) = (s * s, s * s * s);
        let x = -(2.0 * s3 - 3.0 * s2 + 1.0)
            + m * (s3 - 2.0 * s2 + s)
            + (-2.0 * s3 + 3.0 * s2)
            + m * (s3 - s2);
        // Nhấc nhanh, hạ chậm hơn một chút như chân thật.
        let up = (PI * s.powf(0.8)).sin();
        (x, up)
    }
}

/// Giải chân hai đoạn: tìm gối sao cho hai đoạn giữ đúng độ dài, gối lệch về phía `pole`.
pub fn solve_knee(root: Vec3, paw: Vec3, lengths: (f32, f32), pole: Vec3) -> Vec3 {
    let (a, b) = lengths;
    let d = paw - root;
    let dist = d.length().clamp(1e-3, a + b - 1e-3);
    let dir = d.normalize_or(v(0.0, 0.0, -1.0));
    // Định lý cos: khoảng cách từ gốc tới hình chiếu của gối trên đường gốc–bàn chân.
    let along = (a * a - b * b + dist * dist) / (2.0 * dist);
    let height = (a * a - along * along).max(0.0).sqrt();
    let side = (pole - dir * pole.dot(dir)).normalize_or(v(-1.0, 0.0, 0.0));
    root + dir * along + side * height
}

/// Tư thế đứng mặc định, theo toạ độ cục bộ.
fn standing() -> Skeleton {
    let leg = |root: Vec3, paw: Vec3, lengths: (f32, f32)| Leg {
        root,
        knee: solve_knee(root, paw, lengths, v(-1.0, 0.0, 0.0)),
        paw,
    };
    let base = v(-30.0, 0.0, 33.0);
    let mut tail = [base; TAIL_SEGMENTS + 1];
    for i in 1..=TAIL_SEGMENTS {
        // Đuôi vểnh ra sau rồi cong dần lên trời.
        let t = i as f32 / TAIL_SEGMENTS as f32;
        let angle = (150.0 - 70.0 * t).to_radians();
        tail[i] = tail[i - 1] + v(angle.cos(), 0.0, angle.sin()) * TAIL_SEGMENT_LEN;
    }
    Skeleton {
        hips: v(-20.0, 0.0, 30.0),
        spine: v(-1.0, 0.0, 32.5),
        chest: v(17.0, 0.0, 31.0),
        neck: v(26.0, 0.0, 40.0),
        head: v(33.0, 0.0, 49.0),
        snout: v(44.0, 0.0, 46.5),
        ear_left: v(31.0, 7.5, 62.0),
        ear_right: v(31.0, -7.5, 62.0),
        legs: [
            leg(v(19.0, 6.0, 26.0), v(20.0, 6.0, 0.0), FRONT_LEG),
            leg(v(19.0, -6.0, 26.0), v(20.0, -6.0, 0.0), FRONT_LEG),
            leg(v(-22.0, 7.0, 27.0), v(-22.0, 7.0, 0.0), BACK_LEG),
            leg(v(-22.0, -7.0, 27.0), v(-22.0, -7.0, 0.0), BACK_LEG),
        ],
        tail,
    }
}

/// Đuôi quấn quanh chân, nằm trên mặt đất phía gần người xem (dùng khi ngồi và ngủ).
fn wrapped_tail(base: Vec3, radius: f32, lift: f32) -> [Vec3; TAIL_SEGMENTS + 1] {
    let mut tail = [base; TAIL_SEGMENTS + 1];
    for (i, p) in tail.iter_mut().enumerate().skip(1) {
        let t = i as f32 / TAIL_SEGMENTS as f32;
        // Vòng cung từ sau mông, qua phía gần người xem, tới trước chân.
        let a = PI + t * 1.45 * PI * 0.5 + t * t * 0.9;
        *p = v(
            base.x + 6.0 + radius * a.cos() + t * 4.0,
            base.y - radius * a.sin().abs() * 0.9 - t * 3.0,
            (base.z * (1.0 - t).powi(2) + lift).max(1.5),
        );
    }
    tail
}

fn blend(a: &Skeleton, b: &Skeleton, t: f32) -> Skeleton {
    if t <= 0.0 {
        return *a;
    }
    let leg = |x: &Leg, y: &Leg| Leg {
        root: x.root.lerp(y.root, t),
        knee: x.knee.lerp(y.knee, t),
        paw: x.paw.lerp(y.paw, t),
    };
    let mut tail = a.tail;
    for (p, q) in tail.iter_mut().zip(b.tail.iter()) {
        *p = p.lerp(*q, t);
    }
    Skeleton {
        hips: a.hips.lerp(b.hips, t),
        spine: a.spine.lerp(b.spine, t),
        chest: a.chest.lerp(b.chest, t),
        neck: a.neck.lerp(b.neck, t),
        head: a.head.lerp(b.head, t),
        snout: a.snout.lerp(b.snout, t),
        ear_left: a.ear_left.lerp(b.ear_left, t),
        ear_right: a.ear_right.lerp(b.ear_right, t),
        legs: [
            leg(&a.legs[0], &b.legs[0]),
            leg(&a.legs[1], &b.legs[1]),
            leg(&a.legs[2], &b.legs[2]),
            leg(&a.legs[3], &b.legs[3]),
        ],
        tail,
    }
}

fn sitting() -> Skeleton {
    let mut s = standing();
    s.hips = v(-13.0, 0.0, 13.0);
    s.spine = v(-3.0, 0.0, 25.0);
    s.chest = v(9.0, 0.0, 35.0);
    s.neck = v(15.0, 0.0, 45.0);
    s.head = v(19.0, 0.0, 55.0);
    s.snout = v(30.0, 0.0, 54.0);
    s.ear_left = v(16.5, 7.5, 68.0);
    s.ear_right = v(16.5, -7.5, 68.0);
    s.legs[FRONT_LEFT] = Leg {
        root: v(11.0, 5.5, 27.0),
        knee: Vec3::ZERO,
        paw: v(14.0, 5.0, 0.0),
    };
    s.legs[FRONT_RIGHT] = Leg {
        root: v(11.0, -5.5, 27.0),
        knee: Vec3::ZERO,
        paw: v(14.0, -5.0, 0.0),
    };
    s.legs[BACK_LEFT] = Leg {
        root: v(-12.0, 8.5, 12.0),
        knee: Vec3::ZERO,
        paw: v(4.0, 8.5, 0.0),
    };
    s.legs[BACK_RIGHT] = Leg {
        root: v(-12.0, -8.5, 12.0),
        knee: Vec3::ZERO,
        paw: v(4.0, -8.5, 0.0),
    };
    s.tail = wrapped_tail(v(-20.0, 0.0, 9.0), 13.0, 1.5);
    s
}

fn sleeping() -> Skeleton {
    let mut s = standing();
    s.hips = v(-15.0, 0.0, 11.0);
    s.spine = v(-1.0, 0.0, 13.5);
    s.chest = v(12.0, 0.0, 12.5);
    s.neck = v(18.0, -1.0, 13.0);
    s.head = v(24.0, -3.0, 12.0);
    s.snout = v(34.0, -5.0, 8.0);
    s.ear_left = v(22.0, 4.5, 24.0);
    s.ear_right = v(22.0, -10.0, 22.0);
    s.legs[FRONT_LEFT] = Leg {
        root: v(13.0, 5.0, 8.0),
        knee: Vec3::ZERO,
        paw: v(23.0, 4.0, 1.0),
    };
    s.legs[FRONT_RIGHT] = Leg {
        root: v(13.0, -5.0, 8.0),
        knee: Vec3::ZERO,
        paw: v(23.0, -4.0, 1.0),
    };
    s.legs[BACK_LEFT] = Leg {
        root: v(-15.0, 7.0, 8.0),
        knee: Vec3::ZERO,
        paw: v(-4.0, 8.0, 1.0),
    };
    s.legs[BACK_RIGHT] = Leg {
        root: v(-15.0, -7.0, 8.0),
        knee: Vec3::ZERO,
        paw: v(-4.0, -8.0, 1.0),
    };
    s.tail = wrapped_tail(v(-24.0, 0.0, 8.0), 14.0, 1.0);
    s
}

fn crouching(time: f32) -> Skeleton {
    let mut s = standing();
    let wiggle = (time * 16.0).sin() * 2.5;
    s.hips = v(-19.0, wiggle, 21.0);
    s.spine = v(-1.0, wiggle * 0.4, 18.0);
    s.chest = v(15.0, 0.0, 15.0);
    s.neck = v(24.0, 0.0, 19.0);
    s.head = v(32.0, 0.0, 23.0);
    s.snout = v(43.0, 0.0, 21.0);
    s.ear_left = v(30.0, 8.0, 35.0);
    s.ear_right = v(30.0, -8.0, 35.0);
    for (i, leg) in s.legs.iter_mut().enumerate() {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        if i < 2 {
            leg.root = v(17.0, 6.0 * side, 11.0);
            leg.paw = v(25.0, 6.0 * side, 0.0);
        } else {
            leg.root = v(-20.0, 7.5 * side + wiggle, 18.0);
            leg.paw = v(-15.0, 7.5 * side, 0.0);
        }
    }
    // Đuôi duỗi thấp ra sau, chóp giật giật.
    let base = v(-29.0, wiggle, 22.0);
    for (i, p) in s.tail.iter_mut().enumerate() {
        let t = i as f32 / TAIL_SEGMENTS as f32;
        let twitch = (time * 22.0 - t * 4.0).sin() * 3.0 * t * t;
        *p = base
            + v(
                -TAIL_SEGMENT_LEN * i as f32 * 0.98,
                twitch,
                -t * 14.0 + t * t * 8.0,
            );
    }
    s
}

/// Vươn vai: chân trước duỗi dài ra trước, ngực sát đất, mông chổng cao, đuôi dựng.
/// Đứng thẳng trên hai chân sau, hai chân trước buông trước ngực, đầu ngó sang hai bên.
fn rearing(time: f32) -> Skeleton {
    let mut s = standing();
    let look = (time * 1.4).sin() * 6.0;
    s.hips = v(-10.0, 0.0, 22.0);
    s.spine = v(-6.0, 0.0, 38.0);
    s.chest = v(-2.0, 0.0, 53.0);
    s.neck = v(0.0, 0.0, 63.0);
    s.head = v(2.0, look * 0.4, 73.0);
    s.snout = v(13.0, look, 71.0);
    s.ear_left = v(0.0, 7.5 + look * 0.3, 86.0);
    s.ear_right = v(0.0, -7.5 + look * 0.3, 86.0);
    for (i, leg) in s.legs.iter_mut().enumerate() {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        if i < 2 {
            leg.root = v(1.0, 6.0 * side, 52.0);
            leg.paw = v(9.0, 5.0 * side, 41.0);
        } else {
            leg.root = v(-10.0, 7.5 * side, 20.0);
            leg.paw = v(-6.0, 7.5 * side, 0.0);
        }
        leg.knee = Vec3::ZERO;
    }
    // Đuôi chống xuống đất phía sau cho vững.
    let base = v(-17.0, 0.0, 17.0);
    for (i, p) in s.tail.iter_mut().enumerate() {
        let len = TAIL_SEGMENT_LEN * i as f32;
        *p = base + v(-len * 0.7, 0.0, -len * 0.55);
        p.z = p.z.max(1.5);
    }
    s
}

fn stretching() -> Skeleton {
    let mut s = standing();
    s.hips = v(-17.0, 0.0, 27.0);
    s.spine = v(-2.0, 0.0, 20.0);
    s.chest = v(13.0, 0.0, 11.0);
    s.neck = v(23.0, 0.0, 13.0);
    s.head = v(31.0, 0.0, 16.0);
    s.snout = v(42.0, 0.0, 15.0);
    s.ear_left = v(28.0, 8.0, 28.0);
    s.ear_right = v(28.0, -8.0, 28.0);
    for (i, leg) in s.legs.iter_mut().enumerate() {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        if i < 2 {
            leg.root = v(15.0, 6.0 * side, 8.0);
            leg.paw = v(33.0, 6.0 * side, 0.0);
        } else {
            leg.root = v(-18.0, 7.5 * side, 24.0);
            leg.paw = v(-18.0, 7.5 * side, 0.0);
        }
    }
    // Đuôi dựng thẳng lên, chóp cong nhẹ.
    let base = v(-27.0, 0.0, 30.0);
    for (i, p) in s.tail.iter_mut().enumerate() {
        let t = i as f32 / TAIL_SEGMENTS as f32;
        let len = TAIL_SEGMENT_LEN * i as f32;
        *p = base + v(-len * (0.25 + 0.5 * t * t), 0.0, len * (1.0 - 0.4 * t * t));
    }
    s
}

fn startled() -> Skeleton {
    let mut s = standing();
    // Dựng lông: lưng cong vồng, đuôi dựng đứng, tai cụp ra sau.
    s.hips.z += 5.0;
    s.spine = v(-1.0, 0.0, 45.0);
    s.chest.z += 5.0;
    s.neck = v(24.0, 0.0, 42.0);
    s.head = v(31.0, 0.0, 48.0);
    s.snout = v(42.0, 0.0, 45.0);
    s.ear_left = v(25.0, 10.0, 57.0);
    s.ear_right = v(25.0, -10.0, 57.0);
    for leg in &mut s.legs {
        leg.root.z += 5.0;
        leg.paw.y *= 1.35;
    }
    let base = s.hips + v(-9.0, 0.0, 4.0);
    for (i, p) in s.tail.iter_mut().enumerate() {
        *p = base + v(-0.3 * i as f32, 0.0, TAIL_SEGMENT_LEN * i as f32);
    }
    s
}

/// Nằm nghiêng lăn ngửa, bốn chân giơ lên trời đạp đạp.
fn rolled(time: f32) -> Skeleton {
    let mut s = sleeping();
    s.hips = v(-15.0, 0.0, 9.0);
    s.spine = v(-1.0, 0.0, 10.0);
    s.chest = v(12.0, 0.0, 10.0);
    s.neck = v(19.0, -1.0, 11.0);
    s.head = v(26.0, -2.0, 12.0);
    s.snout = v(35.0, -4.0, 14.0);
    s.ear_left = v(27.0, 9.0, 18.0);
    s.ear_right = v(22.0, -9.0, 22.0);
    for (i, leg) in s.legs.iter_mut().enumerate() {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        // Mỗi chân đạp lệch nhịp nhau.
        let kick = (time * 7.0 + i as f32 * 1.7).sin() * 3.0;
        if i < 2 {
            leg.root = v(12.0, 5.0 * side, 11.0);
            leg.paw = v(19.0 + kick * 0.5, 6.0 * side, 25.0 + kick);
        } else {
            leg.root = v(-14.0, 7.0 * side, 11.0);
            leg.paw = v(-9.0 + kick * 0.5, 8.0 * side, 22.0 + kick);
        }
    }
    // Đuôi duỗi trên mặt đất, chóp phẩy nhẹ.
    let base = v(-26.0, 0.0, 6.0);
    for (i, p) in s.tail.iter_mut().enumerate() {
        let t = i as f32 / TAIL_SEGMENTS as f32;
        let flick = (time * 3.0 - t * 3.0).sin() * 4.0 * t;
        *p = base
            + v(
                -TAIL_SEGMENT_LEN * i as f32 * 0.95,
                -t * 6.0 + flick,
                -t * 4.0,
            );
    }
    s
}

/// Bị xách gáy: cả thân nhấc lên, chân buông thẳng, đuôi thõng xuống.
fn dangling() -> Skeleton {
    let mut s = standing();
    let lift = DANGLE_LIFT;
    s = s.map(|q| q + v(0.0, 0.0, lift));
    s.hips.z -= 3.0;
    for leg in &mut s.legs {
        let hang = leg.root + v(1.5, 0.0, -25.0);
        leg.paw = hang;
    }
    let base = s.hips + v(-8.0, 0.0, -2.0);
    for (i, p) in s.tail.iter_mut().enumerate() {
        let t = i as f32 / TAIL_SEGMENTS as f32;
        *p = base
            + v(
                -4.0 * t,
                0.0,
                -TAIL_SEGMENT_LEN * i as f32 * 0.9 + t * t * 6.0,
            );
    }
    s.snout.z += 2.0;
    s
}

/// Đi và chạy: dáng bước thay đổi từ đi (chân lần lượt) sang phi (hai chân trước
/// rồi hai chân sau).
fn apply_gait(s: &mut Skeleton, p: &Pose) {
    if p.gait <= 0.0 {
        return;
    }
    let walk_offsets = [0.25, 0.75, 0.0, 0.5];
    let run_offsets = [0.5, 0.6, 0.0, 0.1];
    // Nhảy cóc: hai chân trước gần như cùng nhịp, hai chân sau cùng đạp nửa nhịp sau.
    let hop_offsets = [0.5, 0.56, 0.0, 0.04];
    let stance = 0.6 - 0.2 * p.run;
    // Chân chạm đất quét đúng quãng thân đi trong phần chạm đất của chu kỳ.
    let stride = STRIDE_UNITS * (1.0 + (RUN_STRIDE - 1.0) * p.run);
    let amount = smoothstep(p.gait * 2.5);
    let reach = stride * stance * 0.5 * amount;
    let lift = (4.5 + 4.0 * p.run) * amount;
    for (i, leg) in s.legs.iter_mut().enumerate() {
        let offset = walk_offsets[i] + (run_offsets[i] - walk_offsets[i]) * p.run;
        let offset = offset + (hop_offsets[i] - offset) * p.bound;
        let (dx, up) = foot_cycle(p.gait_phase / TAU + offset, stance);
        leg.paw.x += dx * reach;
        leg.paw.z += up * lift;
        // Vai và hông nhích theo chân, cho chân gắn liền với thân.
        leg.root.x += dx * reach * 0.15;
        leg.root.z += up * 0.8 * amount;
    }
    let phase = p.gait_phase;
    let bob = -(2.0 * phase).sin().abs() * 1.4 * p.gait * (1.0 - p.run);
    let gallop = phase.sin() * 3.5 * p.run;
    for j in [&mut s.hips, &mut s.spine] {
        j.z += bob - gallop * 0.6;
    }
    for j in [
        &mut s.chest,
        &mut s.neck,
        &mut s.head,
        &mut s.snout,
        &mut s.ear_left,
        &mut s.ear_right,
    ] {
        j.z += bob + gallop;
    }
    s.spine.z += (phase * 2.0).cos() * 2.0 * p.run;
    s.legs[0].root.z += bob + gallop;
    s.legs[1].root.z += bob + gallop;
    s.legs[2].root.z += bob - gallop * 0.6;
    s.legs[3].root.z += bob - gallop * 0.6;
    // Nhảy cóc: mỗi nhịp cả người bật lên thành vòng cung, chúi đầu khi đáp.
    if p.bound > 0.0 {
        let arc = phase.sin().max(0.0);
        let rise = arc * (9.0 + 7.0 * p.run) * p.bound * amount;
        let tip = phase.cos() * 2.5 * p.bound * amount;
        *s = s.map(|q| q + v(0.0, 0.0, rise));
        for j in [&mut s.chest, &mut s.neck, &mut s.head, &mut s.snout] {
            j.z -= tip;
        }
        s.hips.z += tip;
    }
    // Chạy nhanh thì hạ đầu, duỗi đuôi ra sau.
    for j in [&mut s.head, &mut s.snout, &mut s.ear_left, &mut s.ear_right] {
        j.z -= 5.0 * p.run;
        j.x += 3.0 * p.run;
    }
    for (i, t) in s.tail.iter_mut().enumerate() {
        let k = i as f32 / TAIL_SEGMENTS as f32;
        t.z -= 14.0 * p.run * k * k;
        t.x -= 6.0 * p.run * k;
    }
}

/// Cử chỉ chồng lên tư thế nền: liếm chân, ngáp, nhảy vồ.
fn apply_gestures(s: &mut Skeleton, p: &Pose) {
    // Liếm chân: nhấc chân trước phải lên miệng, cúi đầu xuống.
    if p.groom > 0.0 {
        let lick = (p.time * 9.0).sin() * 1.5;
        // Cúi đầu xuống gặp bàn chân. Bàn chân giơ trước cằm, lệch về phía người xem
        // để cái đầu to không che mất.
        let down = v(2.0, -1.0, -8.0) * p.groom;
        let paw = s.snout + down + v(5.0, -10.0, -7.0 + lick);
        let leg = &mut s.legs[FRONT_RIGHT];
        leg.paw = leg.paw.lerp(paw, p.groom);
        for j in [&mut s.head, &mut s.snout, &mut s.ear_left, &mut s.ear_right] {
            *j += down;
        }
        s.snout += v(-3.0, 0.0, -2.0) * p.groom;
    }
    // Ngáp: ngửa đầu.
    if p.yawn > 0.0 {
        s.snout += v(-2.5, 0.0, 5.5) * p.yawn;
        s.head += v(-1.0, 0.0, 1.0) * p.yawn;
        s.ear_left += v(-2.0, 1.0, -1.5) * p.yawn;
        s.ear_right += v(-2.0, -1.0, -1.5) * p.yawn;
    }
    eating(s, p);
    // Được vuốt ve: ngửa đầu, dụi qua lại.
    if p.pet > 0.0 {
        let rub = (p.time * 4.0).sin() * 2.0 * p.pet;
        let up = v(-1.5, rub, 3.0) * p.pet;
        for j in [&mut s.head, &mut s.snout, &mut s.ear_left, &mut s.ear_right] {
            *j += up + v(0.0, rub * 0.5, 0.0);
        }
        s.snout.z += 2.5 * p.pet;
    }
    // Vả: nhấc chân trước phía gần lên cao rồi quật về trước.
    if p.swat > 0.0 {
        let t = p.swat;
        let raise = (t / 0.4).min(1.0);
        let strike = ((t - 0.4) / 0.3).clamp(0.0, 1.0);
        let back = ((t - 0.75) / 0.25).clamp(0.0, 1.0);
        let weight = raise * (1.0 - back);
        let target = s.chest + v(8.0 + 14.0 * strike, -3.0, 20.0 - 14.0 * strike);
        let leg = &mut s.legs[FRONT_RIGHT];
        leg.paw = leg.paw.lerp(target, weight);
        s.ear_left += v(-2.0, 0.0, -2.0) * weight;
        s.ear_right += v(-2.0, 0.0, -2.0) * weight;
    }
    // Chóng mặt: đầu lắc vòng tròn.
    if p.dizzy > 0.0 {
        let a = p.time * 6.0;
        let wobble = v(0.0, a.sin() * 3.5, a.cos() * 2.0) * p.dizzy;
        for j in [&mut s.head, &mut s.snout, &mut s.ear_left, &mut s.ear_right] {
            *j += wobble;
        }
        s.chest += wobble * 0.3;
    }
    binky(s, p);
    // Thỏ giật mình thì dậm mạnh chân sau xuống đất, "thịch" hai cái.
    if p.bound > 0.5 && p.startle > 0.05 {
        let stomp = (p.time * 14.0).sin().max(0.0) * 7.0 * p.startle;
        for leg in &mut s.legs[2..] {
            leg.paw.z += stomp;
        }
    }
    pounce(s, p);
    species_gestures(s, p);
}

/// Động tác riêng của từng loài: đuổi đuôi, nhồi bột, rửa mặt, gãi lưng, nghe ngóng.
fn species_gestures(s: &mut Skeleton, p: &Pose) {
    chase_tail(s, p.chase_tail);
    knead(s, p.knead, p.time);
    face_wash(s, p.wash, p.time);
    back_scratch(s, p.scratch, p.time);
    listen(s, p.listen, p.time);
    sniff(s, p.sniff, p.time);
    waggle(s, p.waggle, p.time);
    curl(s, p.curl, p.time);
    paw_rub(s, p.paw_rub, p.time);
    howl(s, p.howl);
    spray(s, p.spray, p.time);
    wonder_tilt(s, p.wonder * (1.0 - p.listen) * (1.0 - p.sleep));
}

/// Đuổi đuôi: ngoái đầu về một bên phía sau, đuôi cong ra trước cùng bên cho gần miệng.
fn chase_tail(s: &mut Skeleton, k: f32) {
    if k <= 0.0 {
        return;
    }
    let turn = v(-14.0, 14.0, -8.0) * k;
    for j in [&mut s.head, &mut s.ear_left, &mut s.ear_right] {
        *j += turn;
    }
    s.snout += v(-30.0, 22.0, -12.0) * k;
    s.neck += v(-5.0, 7.0, -3.0) * k;
    s.chest.y += 4.0 * k;
    // Đuôi quét ngang ra cùng bên, chóp đuôi chìa tới trước mõm.
    let base = s.tail[0];
    let tip = v(-6.0, 26.0, 22.0);
    for (i, t) in s.tail.iter_mut().enumerate() {
        let u = i as f32 / TAIL_SEGMENTS as f32;
        let curl = base.lerp(tip, u) + v(-10.0 * (PI * u).sin(), 0.0, 0.0);
        *t = t.lerp(curl, k);
    }
}

/// Nhồi bột: hai chân trước thay nhau nhấc lên ấn xuống, đầu hơi cúi.
fn knead(s: &mut Skeleton, k: f32, time: f32) {
    if k <= 0.0 {
        return;
    }
    for (i, phase) in [(FRONT_LEFT, 0.0), (FRONT_RIGHT, PI)] {
        let press = (time * 5.5 + phase).sin().max(0.0);
        s.legs[i].paw += v(5.0 + 3.0 * press, 0.0, 10.0 * press) * k;
    }
    // Vai lắc theo chân đang ấn, đầu cúi lim dim.
    let rock = (time * 5.5).sin() * 2.0 * k;
    for j in [&mut s.chest, &mut s.neck] {
        j.y += rock;
    }
    for j in [&mut s.head, &mut s.snout, &mut s.ear_left, &mut s.ear_right] {
        *j += v(0.0, rock * 0.6, -2.0 * k);
    }
}

/// Rửa mặt: cúi đầu, hai chân trước đưa lên mõm xoa lên xoa xuống.
fn face_wash(s: &mut Skeleton, k: f32, time: f32) {
    if k <= 0.0 {
        return;
    }
    let down = v(-1.0, 0.0, 3.0) * k;
    for j in [&mut s.head, &mut s.snout, &mut s.ear_left, &mut s.ear_right] {
        *j += down;
    }
    let rub = (time * 10.0).sin() * 3.5;
    for (i, side) in [(FRONT_LEFT, 1.0), (FRONT_RIGHT, -1.0)] {
        // Hai bàn chân trước mõm, lệch về phía người xem để đầu không che mất.
        let target = s.snout + v(5.0, 3.5 * side - 8.0, -15.0 + rub * side);
        let leg = &mut s.legs[i];
        leg.paw = leg.paw.lerp(target, k);
    }
}

/// Gãi lưng: đang đứng hai chân thì ngả lưng ra sau, ngoáy hông qua lại.
fn back_scratch(s: &mut Skeleton, k: f32, time: f32) {
    if k <= 0.0 {
        return;
    }
    let wiggle = (time * 9.0).sin() * 4.5 * k;
    s.hips.y += wiggle;
    s.spine.y += wiggle * 0.6;
    for leg in &mut s.legs[2..] {
        leg.root.y += wiggle;
    }
    for j in [
        &mut s.chest,
        &mut s.neck,
        &mut s.head,
        &mut s.snout,
        &mut s.ear_left,
        &mut s.ear_right,
    ] {
        j.x -= 4.0 * k;
    }
    for leg in &mut s.legs[..2] {
        leg.root.x -= 4.0 * k;
        leg.paw.x -= 4.0 * k;
    }
    s.snout.z += 2.0 * k;
}

/// Nghe ngóng: dỏng tai cao, nghiêng đầu chậm sang trái rồi sang phải.
fn listen(s: &mut Skeleton, k: f32, time: f32) {
    if k <= 0.0 {
        return;
    }
    let tilt = (time * 2.4).sin() * k;
    s.ear_left += v(1.0, 0.0, 4.0 * k - 6.0 * tilt);
    s.ear_right += v(1.0, 0.0, 4.0 * k + 6.0 * tilt);
    s.head.y += 3.0 * tilt;
    s.snout += v(0.0, 4.0 * tilt, 1.5 * k);
}

/// Đánh hơi: cúi mõm sát đất, quét chậm qua hai bên, mũi hít hít từng nhịp ngắn.
fn sniff(s: &mut Skeleton, k: f32, time: f32) {
    if k <= 0.0 {
        return;
    }
    let sweep = (time * 1.7).sin() * 6.0 * k;
    // Hít ba nhịp nhanh rồi nghỉ, như mũi heo phập phồng.
    let beat = (time * 3.0).fract();
    let huff = if beat < 0.45 {
        (beat * 40.0).sin().abs() * 1.4 * k
    } else {
        0.0
    };
    let down = v(2.0, sweep, -9.0) * k;
    s.head += down;
    s.ear_left += down;
    s.ear_right += down;
    s.snout += down + v(huff, sweep * 0.4, -4.0 * k);
    s.neck += v(1.5, sweep * 0.4, -5.0) * k;
    s.chest.z -= 2.5 * k;
    // Tai cụp xuống che mắt một chút, đuôi ngoáy nhẹ vì đang mải.
    s.ear_left.x += 2.0 * k;
    s.ear_right.x += 2.0 * k;
    let curl = (time * 6.0).sin() * 2.0 * k;
    if let Some(tip) = s.tail.last_mut() {
        tip.y += curl;
    }
}

/// Nhảy lắc của ong: cả thân lượn hình số 8, đoạn giữa lắc mông thật nhanh.
fn waggle(s: &mut Skeleton, k: f32, time: f32) {
    if k <= 0.0 {
        return;
    }
    let a = time * 2.2;
    let drift = v(a.sin() * 7.0, (2.0 * a).sin() * 5.0, 0.0) * k;
    // Lắc mạnh nhất khi bay qua giữa hình số 8.
    let middle = a.cos().abs();
    let shake = (time * 26.0).sin() * 5.0 * middle * k;
    for j in [
        &mut s.hips,
        &mut s.spine,
        &mut s.chest,
        &mut s.neck,
        &mut s.head,
        &mut s.snout,
        &mut s.ear_left,
        &mut s.ear_right,
    ] {
        *j += drift;
    }
    for leg in &mut s.legs {
        leg.root += drift;
        leg.paw += drift;
    }
    s.hips.y += shake;
    for leg in &mut s.legs[2..] {
        leg.root.y += shake;
        leg.paw.y += shake;
    }
    for t in &mut s.tail {
        *t += drift + v(0.0, shake * 1.3, 0.0);
    }
}

/// Tò mò: con trỏ dừng cạnh thì nghiêng đầu sang một bên, một tai cụp một tai dỏng.
fn wonder_tilt(s: &mut Skeleton, k: f32) {
    if k <= 0.0 {
        return;
    }
    // Lệch nhẹ và đối xứng: lệch nhiều thì trục đầu (tính từ hai tai) xoay theo, mắt bị che.
    s.ear_left.z -= 1.2 * k;
    s.ear_right.z += 1.2 * k;
    s.head.y += 0.6 * k;
    s.snout.z -= 0.6 * k;
}

/// Tru (sói): đang ngồi thì ưỡn ngực, ngửa cổ cho mõm chĩa lên trời, tai ngả ra sau.
fn howl(s: &mut Skeleton, k: f32) {
    if k <= 0.0 {
        return;
    }
    s.chest += v(0.0, 0.0, 2.0) * k;
    s.neck += v(-1.0, 0.0, 4.0) * k;
    let lift = v(-3.0, 0.0, 7.0) * k;
    s.head += lift;
    // Mõm xoay từ hướng trước lên gần thẳng đứng.
    let reach = (s.snout - s.head).length();
    let up = (v(0.35, 0.0, 1.0)).normalize_or(v(0.0, 0.0, 1.0)) * reach;
    let snout = s.head + up;
    s.snout = (s.snout + lift).lerp(snout, k);
    s.ear_left += lift + v(-4.0, 0.0, -2.0) * k;
    s.ear_right += lift + v(-4.0, 0.0, -2.0) * k;
}

/// Phun nước (voi): đứng vững, ngẩng đầu cho vòi vươn lên trước, tai xoè ra, hai chân
/// trước hơi khuỵu lấy đà; đầu gật nhẹ theo từng đợt phun.
fn spray(s: &mut Skeleton, k: f32, time: f32) {
    if k <= 0.0 {
        return;
    }
    let pump = (time * 4.0).sin().max(0.0) * 1.5;
    let lift = v(-2.0, 0.0, 5.0 + pump) * k;
    s.neck += lift * 0.5;
    s.head += lift;
    let reach = (s.snout - s.head).length();
    let up = v(0.45, 0.0, 1.0).normalize_or(v(0.0, 0.0, 1.0)) * reach;
    s.snout = (s.snout + lift).lerp(s.head + up, k);
    s.ear_left += lift + v(0.0, 2.0, 0.0) * k;
    s.ear_right += lift + v(0.0, -2.0, 0.0) * k;
    for leg in &mut s.legs[..2] {
        leg.paw.x += 2.0 * k;
    }
    s.chest.z -= 1.0 * k;
}

/// Xoa tay (rái cá): đang ngồi thì chụm hai bàn tay trước ngực, xoa ngược chiều nhau như
/// chà hòn sỏi; đầu cúi nhìn xuống tay, thỉnh thoảng ngẩng lên một chút.
fn paw_rub(s: &mut Skeleton, k: f32, time: f32) {
    if k <= 0.0 {
        return;
    }
    let peek = smoothstep(((time * 0.7).sin() - 0.6) / 0.4);
    let nod = v(1.5, 0.0, -3.0 + 2.5 * peek) * k;
    for j in [&mut s.head, &mut s.ear_left, &mut s.ear_right] {
        *j += nod;
    }
    s.snout += nod + v(0.0, 0.0, -2.5 * (1.0 - peek)) * k;
    let rub = (time * 10.0).sin() * 2.4;
    let hands = s.chest + v(9.0, 0.0, 3.0);
    for (i, side) in [(FRONT_LEFT, 1.0), (FRONT_RIGHT, -1.0)] {
        // Lệch về phía người xem một chút để đầu không che mất đôi tay.
        let target = hands + v(rub * side * 0.6, 2.2 * side - 3.0, rub * side * 0.4);
        let leg = &mut s.legs[i];
        leg.paw = leg.paw.lerp(target, k);
        leg.knee = leg
            .knee
            .lerp(leg.root.lerp(leg.paw, 0.5) + v(2.0, 0.0, -1.0), k);
    }
}

/// Cuộn tròn: hông dồn về ngực, lưng gù cao, đầu rúc vào bụng, chân thu gọn dưới thân.
/// Cả khối hạ xuống sát đất thành một quả bóng; lúc nằm cuộn thì thở phập phồng khẽ.
fn curl(s: &mut Skeleton, k: f32, time: f32) {
    if k <= 0.0 {
        return;
    }
    let mid = s.hips.lerp(s.chest, 0.5);
    let breathe = (time * 3.0).sin() * 0.6 * k;
    let drop = |j: &mut Vec3, pull: f32| {
        *j = j.lerp(mid, pull * k);
        j.z -= 9.0 * k;
    };
    drop(&mut s.hips, 0.45);
    drop(&mut s.chest, 0.4);
    drop(&mut s.spine, 0.0);
    s.spine.z += (5.0 + breathe) * k;
    // Đầu rúc xuống trước ngực, mõm chúi vào bụng.
    let head = s.chest + v(5.0, 0.0, -3.0);
    let shift = head.lerp(s.head, 1.0 - k) - s.head;
    for j in [&mut s.head, &mut s.ear_left, &mut s.ear_right] {
        *j += shift;
    }
    s.neck = s.neck.lerp(s.chest.lerp(s.head, 0.5), k);
    let snout = s.head + v(-3.0, 0.0, -7.0);
    s.snout = (s.snout + shift).lerp(snout, k);
    s.ear_left += v(-2.0, 0.0, -2.0) * k;
    s.ear_right += v(-2.0, 0.0, -2.0) * k;
    // Chân thu vào dưới bụng, khuất sau lớp gai.
    let hips = s.hips;
    let chest = s.chest;
    for (i, leg) in s.legs.iter_mut().enumerate() {
        let body = if i < 2 { chest } else { hips };
        leg.root = leg.root.lerp(body, 0.5 * k);
        let paw = body + v(0.0, (leg.root.y - body.y) * 0.6, -6.0);
        leg.paw = leg.paw.lerp(paw, k);
        leg.knee = leg.root.lerp(leg.paw, 0.5);
    }
    for t in &mut s.tail {
        *t = t.lerp(hips + v(-3.0, 0.0, -2.0), k);
    }
}

/// Nhảy cẫng: bật cao, giữa không trung vặn đầu một phía, hông một phía, đá hai chân sau.
/// Ăn vặt: cúi đầu, mõm nhóp nhép, thêm dáng riêng theo món.
fn eating(s: &mut Skeleton, p: &Pose) {
    if p.eat <= 0.0 {
        return;
    }
    let e = p.eat;
    let chew = (p.time * 16.0).sin() * 0.6 * e;
    s.snout += v(0.5, 0.0, -1.6 + chew) * e;
    s.head += v(0.3, 0.0, -0.8) * e;
    let head = [&mut s.head, &mut s.snout, &mut s.ear_left, &mut s.ear_right];
    match p.food {
        // Cá khô dai: thỉnh thoảng giật đầu lắc sang hai bên để xé miếng.
        Food::Fish => {
            let tug = smoothstep(((p.time * 0.9).sin() - 0.3) / 0.7);
            let shake = (p.time * 22.0).sin() * 1.6 * tug * e;
            for j in head {
                *j += v(-0.4 * tug * e, shake, 0.0);
            }
        }
        // Gặm xương: cúi thấp, nghiêng đầu sang một bên cho răng hàm cắn.
        Food::Bone => {
            let gnaw = (p.time * 7.0).sin() * 0.8 * e;
            for j in head {
                *j += v(0.6 * e, 1.2 * e, -1.6 * e + gnaw * 0.5);
            }
            s.chest += v(0.0, 0.0, -2.0 * e);
        }
        // Nhai tre: ngả người ra sau, ngẩng mặt nhai thong thả.
        Food::Bamboo => {
            for j in head {
                *j += v(-2.2 * e, 0.0, 1.6 * e);
            }
            s.chest += v(-1.5 * e, 0.0, 0.5 * e);
        }
        // Liếm mật ong: cúi sát miệng hũ, đầu gật gật theo nhịp liếm.
        Food::Honey => {
            let lick = (p.time * 5.0).sin().max(0.0) * e;
            for j in head {
                *j += v(0.4 * e, 0.0, -0.8 * e - lick);
            }
        }
        Food::Carrot | Food::Berry => {}
    }
}

fn binky(s: &mut Skeleton, p: &Pose) {
    if p.binky > 0.0 {
        let arc = (PI * p.binky).sin();
        let twist = (TAU * p.binky).sin() * 9.0;
        let kick = (PI * ((p.binky - 0.25) / 0.5).clamp(0.0, 1.0)).sin();
        let mut up = s.map(|q| q + v(0.0, 0.0, arc * 30.0));
        for j in [
            &mut up.chest,
            &mut up.neck,
            &mut up.head,
            &mut up.snout,
            &mut up.ear_left,
            &mut up.ear_right,
        ] {
            j.y += twist;
        }
        up.legs[0].root.y += twist;
        up.legs[1].root.y += twist;
        up.legs[0].paw.y += twist;
        up.legs[1].paw.y += twist;
        up.hips.y -= twist * 0.8;
        for leg in &mut up.legs[2..] {
            leg.root.y -= twist * 0.8;
            leg.paw += v(-10.0 * kick, -twist * 1.2, 12.0 * kick);
        }
        for t in &mut up.tail {
            t.y -= twist;
        }
        *s = up;
    }
}

/// Nhảy vồ: cả thân bay lên, chân trước vươn ra, chân sau duỗi về sau. Cáo còn cong lưng chúi đầu.
fn pounce(s: &mut Skeleton, p: &Pose) {
    if p.hop > 0.0 {
        let lift = p.hop * (26.0 + 20.0 * p.dive);
        let mut up = s.map(|q| q + v(0.0, 0.0, lift));
        for (i, leg) in up.legs.iter_mut().enumerate() {
            let reach = if i < 2 { 9.0 } else { -9.0 };
            leg.paw += v(reach * p.hop, 0.0, 6.0 * p.hop);
        }
        // Cáo cong lưng như cầu vồng: đầu và chân trước chúi xuống, hông vểnh lên.
        let arch = p.dive * p.hop;
        if arch > 0.0 {
            for j in [
                &mut up.head,
                &mut up.snout,
                &mut up.ear_left,
                &mut up.ear_right,
                &mut up.neck,
            ] {
                j.z -= 12.0 * arch;
                j.x += 4.0 * arch;
            }
            up.chest.z -= 6.0 * arch;
            up.hips.z += 8.0 * arch;
            for leg in &mut up.legs[..2] {
                leg.paw += v(6.0 * arch, 0.0, -14.0 * arch);
            }
            for leg in &mut up.legs[2..] {
                leg.root.z += 8.0 * arch;
                leg.paw += v(-6.0 * arch, 0.0, 10.0 * arch);
            }
        }
        *s = up;
    }
}

/// Dựng tư thế mong muốn (toạ độ thế giới, tương đối với điểm đứng) từ các mức trong `Pose`.
pub fn target_skeleton(p: &Pose) -> Skeleton {
    let mut s = standing();

    apply_gait(&mut s, p);

    if p.crouch > 0.0 {
        s = blend(&s, &crouching(p.time), p.crouch);
    }
    if p.stretch > 0.0 {
        s = blend(&s, &stretching(), p.stretch);
    }
    if p.sit > 0.0 {
        s = blend(&s, &sitting(), p.sit);
    }
    if p.rear > 0.0 {
        s = blend(&s, &rearing(p.time), p.rear);
    }
    if p.sleep > 0.0 {
        s = blend(&s, &sleeping(), p.sleep);
    }
    if p.startle > 0.0 {
        s = blend(&s, &startled(), p.startle);
    }
    if p.roll > 0.0 {
        s = blend(&s, &rolled(p.time), p.roll);
    }
    if p.dangle > 0.0 {
        s = blend(&s, &dangling(), p.dangle);
    }

    apply_gestures(&mut s, p);

    // Thở, nghiêng người theo gia tốc, nhìn theo con trỏ.
    let breath = p.breath.sin() * (0.6 + 0.4 * p.sleep);
    s.chest.z += breath;
    s.spine.z += breath * 0.6;
    let lean = p.lean * 0.5;
    for j in [
        &mut s.chest,
        &mut s.neck,
        &mut s.head,
        &mut s.snout,
        &mut s.ear_left,
        &mut s.ear_right,
    ] {
        j.x += lean;
    }
    let awake = 1.0 - p.sleep;
    // Con trỏ lệch ngang trên màn hình thì đầu quay sang bên thân tương ứng;
    // trục trái của mèo trong toạ độ thế giới là (-sin h, cos h).
    let look_side = -p.look.x * p.heading.sin() * 7.0 * awake;
    let look_up = -p.look.y * 5.0 * awake;
    s.snout += v(0.0, look_side, look_up);
    s.head += v(0.0, look_side * 0.4, look_up * 0.4);

    // Vẫy đuôi: sóng chạy dọc thân đuôi, biên độ lớn dần về phía chóp.
    let wag = (1.0 + 1.8 * p.gait + 2.5 * p.crouch + 1.5 * p.pet + 2.2 * p.wag)
        * (1.0 - 0.85 * p.sleep)
        * (1.0 - p.startle)
        * (1.0 - 0.7 * p.dangle);
    for (i, t) in s.tail.iter_mut().enumerate().skip(1) {
        let k = i as f32 / TAIL_SEGMENTS as f32;
        t.y += (p.tail_phase - k * 3.4).sin() * wag * 6.0 * k * k;
    }

    // Hướng mặt: xoay cả bộ xương quanh trục đứng.
    let yaw = p.heading;
    let mut world = s.map(|q| q.rotate_z(yaw));
    for (leg, lengths) in world
        .legs
        .iter_mut()
        .zip([FRONT_LEG, FRONT_LEG, BACK_LEG, BACK_LEG])
    {
        let back = v(-1.0, 0.0, 0.0).rotate_z(yaw);
        leg.knee = solve_knee(leg.root, leg.paw, lengths, back);
    }
    world
}

/// Nhóm lò xo cho từng phần cơ thể.
mod feel {
    use super::SpringParams;
    pub const BODY: SpringParams = SpringParams::new(6.5, 0.85);
    pub const NECK: SpringParams = SpringParams::new(5.5, 0.7);
    pub const HEAD: SpringParams = SpringParams::new(4.5, 0.55);
    pub const EAR: SpringParams = SpringParams::new(5.5, 0.32);
    pub const PAW: SpringParams = SpringParams::new(16.0, 0.95);
    pub const SQUASH: SpringParams = SpringParams::new(3.2, 0.32);
    /// Lò xo đuôi mềm dần về phía chóp.
    pub fn tail(k: f32) -> SpringParams {
        SpringParams::new(6.0 - 3.2 * k, 0.5 - 0.15 * k)
    }
}

/// Cú giật co giãn khi chuyển trạng thái: dương là vươn cao, âm là nén xuống.
fn squash_kick(from: State, to: State) -> f32 {
    match (from, to) {
        (_, State::Startled) => 2.6,
        (_, State::Dragged) => 1.6,
        (State::Dragged, _) => -2.8,
        (_, State::Rolling) => -1.6,
        (_, State::Swat) => 0.9,
        (_, State::Petted) => -0.8,
        (_, State::Pounce) => 2.0,
        (State::Pounce, _) => -2.4,
        // Nhảy cẫng: bật lên rồi đáp nhún.
        (_, State::Binky) => 1.8,
        (State::Binky, _) => -2.4,
        // Vừa hết giật mình thì hạ người xuống.
        (State::Startled, _) => -1.2,
        // Lấy đà: nén người một chút trước khi phóng đi.
        (State::Idle | State::Sit, State::Run) => -1.0,
        (_, State::Rear) => 1.2,
        (_, State::Eat) => -0.8,
        (State::Run, State::Idle | State::Sit) => -2.6,
        (_, State::Sit | State::Sleep) => -1.4,
        (_, State::Crouch) => -1.2,
        (_, State::Yawn) => 1.2,
        (_, State::Stretch) => -1.0,
        (State::Sleep, _) => 1.6,
        _ => 0.0,
    }
}

/// Bộ xương đang chuyển động, giữ trạng thái lò xo giữa các khung hình.
#[derive(Clone, Debug)]
pub struct Rig {
    body: [Spring3; 3],
    neck: Spring3,
    head: [Spring3; 2],
    ears: [Spring3; 2],
    roots: [Spring3; 4],
    paws: [Spring3; 4],
    tail: [Spring3; TAIL_SEGMENTS + 1],
    squash: Spring,
    state: Option<State>,
    ear_timer: f32,
    rng: u32,
    skeleton: Skeleton,
}

impl Default for Rig {
    fn default() -> Self {
        Rig::new(&Pose::default())
    }
}

impl Rig {
    /// Dựng bộ xương đứng yên ngay ở tư thế `pose`, không có chuyển động dư.
    pub fn new(pose: &Pose) -> Self {
        let s = target_skeleton(pose);
        let sp = Spring3::new;
        Self {
            body: [sp(s.hips), sp(s.spine), sp(s.chest)],
            neck: sp(s.neck),
            head: [sp(s.head), sp(s.snout)],
            ears: [sp(s.ear_left), sp(s.ear_right)],
            roots: s.legs.map(|l| sp(l.root)),
            paws: s.legs.map(|l| sp(l.paw)),
            tail: s.tail.map(sp),
            squash: Spring::new(0.0),
            state: None,
            ear_timer: 3.0,
            rng: 0x2F6B_1D57,
            skeleton: s,
        }
    }

    pub fn skeleton(&self) -> &Skeleton {
        &self.skeleton
    }

    /// Mức co giãn hiện tại: dương là vươn cao và thon, âm là nén thấp và bè.
    pub fn squash(&self) -> f32 {
        self.squash.value.clamp(-0.22, 0.2)
    }

    fn all_springs(&mut self) -> impl Iterator<Item = &mut Spring3> {
        self.body
            .iter_mut()
            .chain(std::iter::once(&mut self.neck))
            .chain(self.head.iter_mut())
            .chain(self.ears.iter_mut())
            .chain(self.roots.iter_mut())
            .chain(self.paws.iter_mut())
            .chain(self.tail.iter_mut())
    }

    fn random(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Tiến `dt` giây. `moved` là quãng mèo vừa đi trên mặt đất (toạ độ thế giới, đơn vị
    /// thiết kế); các khớp bị kéo lại phía sau rồi đuổi theo, tạo quán tính.
    /// Giữ độ dài xương: bị kéo giật quá mạnh (xách rồi lắc) thì lò xo trễ nhiều,
    /// nhưng thân, cổ, đầu, tai không bị kéo dài hay ép ngắn quá 20%, bàn chân không
    /// xa gốc chân hơn chiều dài chân.
    fn keep_bone_lengths(&mut self, t: &Skeleton) {
        let s = &mut self.skeleton;
        let limit = |child: Vec3, parent: Vec3, rest: f32| -> Vec3 {
            let d = child - parent;
            let len = d.length();
            let clamped = len.clamp(rest * 0.8, rest * 1.2);
            if (clamped - len).abs() < 1e-4 {
                child
            } else {
                parent + d.normalize_or(Vec3::new(1.0, 0.0, 0.0)) * clamped
            }
        };
        let rest = |a: Vec3, b: Vec3| (a - b).length();
        s.spine = limit(s.spine, s.hips, rest(t.spine, t.hips));
        s.chest = limit(s.chest, s.spine, rest(t.chest, t.spine));
        s.neck = limit(s.neck, s.chest, rest(t.neck, t.chest));
        s.head = limit(s.head, s.neck, rest(t.head, t.neck));
        s.snout = limit(s.snout, s.head, rest(t.snout, t.head));
        s.ear_left = limit(s.ear_left, s.head, rest(t.ear_left, t.head));
        s.ear_right = limit(s.ear_right, s.head, rest(t.ear_right, t.head));
        for i in 0..4 {
            let anchor = if i < 2 {
                (s.chest, t.chest)
            } else {
                (s.hips, t.hips)
            };
            s.legs[i].root = limit(s.legs[i].root, anchor.0, rest(t.legs[i].root, anchor.1));
            self.roots[i].value = s.legs[i].root;
            // Bàn chân không xa gốc chân hơn chiều dài cả chân.
            let (upper, lower) = if i < 2 { FRONT_LEG } else { BACK_LEG };
            let reach = (upper + lower) * 0.98;
            let d = s.legs[i].paw - s.legs[i].root;
            if d.length() > reach {
                s.legs[i].paw = s.legs[i].root + d.normalize_or(Vec3::new(0.0, 0.0, -1.0)) * reach;
                self.paws[i].value = s.legs[i].paw;
            }
        }
        self.body[1].value = s.spine;
        self.body[2].value = s.chest;
        self.neck.value = s.neck;
        self.head[0].value = s.head;
        self.head[1].value = s.snout;
        self.ears[0].value = s.ear_left;
        self.ears[1].value = s.ear_right;
    }

    pub fn update(&mut self, dt: f32, pose: &Pose, state: State, moved: Vec3) {
        // Dịch chuyển quá lớn là dịch tức thời (đổi màn hình, đổi cấu hình): không kéo trễ.
        if moved.length() < 60.0 {
            for s in self.all_springs() {
                s.shift(-moved);
            }
        }

        if let Some(prev) = self.state
            && prev != state
        {
            self.squash.kick(squash_kick(prev, state));
        }
        self.state = Some(state);
        self.squash.step(0.0, feel::SQUASH, dt);

        // Giật tai ngẫu nhiên mỗi 2,5–6 giây khi thức.
        self.ear_timer -= dt;
        if self.ear_timer <= 0.0 {
            self.ear_timer = 2.5 + 3.5 * self.random();
            if pose.sleep < 0.5 {
                let which = usize::from(self.random() < 0.5);
                self.ears[which].velocity += Vec3::new(0.0, 0.0, -90.0);
            }
        }

        let t = target_skeleton(pose);
        let [hips, spine, chest] = &mut self.body;
        let s = &mut self.skeleton;
        s.hips = hips.step(t.hips, feel::BODY, dt);
        s.spine = spine.step(t.spine, feel::BODY, dt);
        s.chest = chest.step(t.chest, feel::BODY, dt);
        s.neck = self.neck.step(t.neck, feel::NECK, dt);
        s.head = self.head[0].step(t.head, feel::HEAD, dt);
        s.snout = self.head[1].step(t.snout, feel::HEAD, dt);
        s.ear_left = self.ears[0].step(t.ear_left, feel::EAR, dt);
        s.ear_right = self.ears[1].step(t.ear_right, feel::EAR, dt);
        for i in 0..4 {
            s.legs[i].root = self.roots[i].step(t.legs[i].root, feel::BODY, dt);
            s.legs[i].paw = self.paws[i].step(t.legs[i].paw, feel::PAW, dt);
        }

        self.keep_bone_lengths(&t);
        let s = &mut self.skeleton;

        // Đuôi: gốc bám theo hông, mỗi đốt đuổi theo đích bằng lò xo rồi được kéo lại
        // cho đúng độ dài đốt, nên đuôi uốn theo quán tính mà không bị giãn.
        let root_offset = t.tail[0] - t.hips;
        s.tail[0] = s.hips + root_offset;
        self.tail[0].value = s.tail[0];
        for i in 1..=TAIL_SEGMENTS {
            let k = i as f32 / TAIL_SEGMENTS as f32;
            let p = self.tail[i].step(t.tail[i], feel::tail(k), dt);
            let dir = (p - s.tail[i - 1]).normalize_or(t.tail[i] - t.tail[i - 1]);
            let fixed =
                s.tail[i - 1] + dir.normalize_or(Vec3::new(-1.0, 0.0, 0.0)) * TAIL_SEGMENT_LEN;
            self.tail[i].value = fixed;
            s.tail[i] = fixed;
        }

        // Gối giải lại từ gốc và bàn chân đã qua lò xo, để chân luôn đúng độ dài.
        let back = Vec3::new(-1.0, 0.0, 0.0).rotate_z(pose.heading);
        for (i, lengths) in [FRONT_LEG, FRONT_LEG, BACK_LEG, BACK_LEG]
            .into_iter()
            .enumerate()
        {
            let leg = &mut s.legs[i];
            leg.paw.z = leg.paw.z.max(0.0);
            leg.knee = solve_knee(leg.root, leg.paw, lengths, back);
        }
        // Không khớp nào được lún xuống dưới mặt đất (gối khi phục người, đuôi khi nảy).
        *s = s.map(|p| Vec3::new(p.x, p.y, p.z.max(0.0)));

        // Co giãn quanh điểm đứng: vươn thì cao và thon, nén thì thấp và bè.
        let q = self.squash.value.clamp(-0.22, 0.2);
        if q.abs() > 1e-4 {
            let (sx, sz) = (1.0 - 0.5 * q, 1.0 + q);
            *s = s.map(|p| Vec3::new(p.x * sx, p.y * sx, p.z * sz));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn settle(rig: &mut Rig, pose: &Pose, state: State, seconds: f32) {
        for _ in 0..(seconds / DT) as usize {
            rig.update(DT, pose, state, Vec3::ZERO);
        }
    }

    fn still_pose() -> Pose {
        // Giữ đuôi không vẫy để so vị trí cho dễ.
        Pose {
            heading: 0.0,
            ..Pose::default()
        }
    }

    #[test]
    fn knee_solver_keeps_segment_lengths_and_bends_toward_the_pole() {
        let root = v(0.0, 0.0, 26.0);
        let paw = v(3.0, 0.0, 0.0);
        let knee = solve_knee(root, paw, (14.0, 14.5), v(-1.0, 0.0, 0.0));
        assert!(((knee - root).length() - 14.0).abs() < 1e-3);
        assert!(((paw - knee).length() - 14.5).abs() < 1e-3);
        assert!(knee.x < 1.5, "gối phải lệch về phía sau: {knee:?}");
        // Bàn chân xa quá tầm: chân duỗi thẳng, không sinh NaN.
        let knee = solve_knee(root, v(0.0, 0.0, -40.0), (14.0, 14.5), v(-1.0, 0.0, 0.0));
        assert!(knee.is_finite());
    }

    #[test]
    fn standing_cat_rests_on_the_ground_and_is_symmetric() {
        let mut rig = Rig::new(&still_pose());
        settle(&mut rig, &still_pose(), State::Idle, 2.0);
        let s = rig.skeleton();
        for leg in &s.legs {
            assert!(leg.paw.z.abs() < 0.5, "bàn chân phải chạm đất: {leg:?}");
        }
        let (fl, fr) = (s.legs[FRONT_LEFT].paw, s.legs[FRONT_RIGHT].paw);
        assert!(
            (fl.y + fr.y).abs() < 0.5 && (fl.x - fr.x).abs() < 0.5,
            "hai chân trước đối xứng"
        );
        assert!(s.head.z > s.chest.z && s.snout.x > s.head.x);
        assert!(s.tail[0].x < s.hips.x, "đuôi mọc ở phía sau");
        assert!(s.ear_left.y > 0.0 && s.ear_right.y < 0.0);
    }

    #[test]
    fn rearing_lifts_the_head_high_and_front_paws_off_the_ground() {
        let up = target_skeleton(&Pose {
            rear: 1.0,
            ..still_pose()
        });
        let stand = target_skeleton(&still_pose());
        assert!(up.head.z > stand.head.z + 15.0);
        assert!(up.legs[0].paw.z > 30.0 && up.legs[1].paw.z > 30.0);
        assert!(up.legs[2].paw.z < 3.0 && up.legs[3].paw.z < 3.0);
    }

    #[test]
    fn fox_dive_jumps_higher_and_goes_nose_down() {
        let at = |dive: f32| {
            target_skeleton(&Pose {
                hop: 1.0,
                dive,
                ..still_pose()
            })
        };
        let (cat, fox) = (at(0.0), at(1.0));
        assert!(fox.hips.z > cat.hips.z + 15.0);
        assert!(fox.snout.z - fox.hips.z < cat.snout.z - cat.hips.z - 15.0);
    }

    #[test]
    fn hopping_bunny_bounces_and_moves_paws_in_pairs() {
        let peak = |bound: f32| {
            let (mut top, mut pair_gap) = (0.0_f32, 0.0_f32);
            for i in 0..64 {
                let pose = Pose {
                    gait: 1.0,
                    bound,
                    gait_phase: i as f32 / 64.0 * TAU,
                    ..still_pose()
                };
                let s = target_skeleton(&pose);
                top = top.max(s.hips.z);
                pair_gap = pair_gap.max((s.legs[2].paw.z - s.legs[3].paw.z).abs());
            }
            (top, pair_gap)
        };
        let (walk_top, walk_gap) = peak(0.0);
        let (hop_top, hop_gap) = peak(1.0);
        assert!(
            hop_top > walk_top + 5.0,
            "thỏ phải bật lên: {walk_top} -> {hop_top}"
        );
        assert!(
            hop_gap < walk_gap * 0.5,
            "hai chân sau đạp cùng nhịp: {walk_gap} -> {hop_gap}"
        );
    }

    #[test]
    fn walking_lifts_each_paw_in_turn_and_keeps_contact_most_of_the_time() {
        let mut rig = Rig::new(&still_pose());
        let mut lifted = [0usize; 4];
        let mut highest = [0.0_f32; 4];
        let mut airborne_together = 0;
        let frames = 240;
        for i in 0..frames {
            let pose = Pose {
                gait: 1.0,
                gait_phase: (i as f32 * DT * 1.6 * TAU) % TAU,
                ..still_pose()
            };
            rig.update(DT, &pose, State::Walk, Vec3::ZERO);
            if i < 60 {
                continue;
            }
            let s = rig.skeleton();
            let mut up = 0;
            for (k, leg) in s.legs.iter().enumerate() {
                highest[k] = highest[k].max(leg.paw.z);
                if leg.paw.z > 1.0 {
                    lifted[k] += 1;
                    up += 1;
                }
            }
            if up > 2 {
                airborne_together += 1;
            }
        }
        for k in 0..4 {
            assert!(highest[k] > 2.5, "chân {k} phải nhấc lên: {}", highest[k]);
            let share = lifted[k] as f32 / (frames - 60) as f32;
            assert!(share < 0.6, "chân {k} nhấc quá lâu: {share}");
        }
        assert!(
            airborne_together < 10,
            "đi bộ không được nhấc quá hai chân một lúc"
        );
    }

    #[test]
    fn planted_paws_do_not_slide_on_the_ground() {
        for run in [0.0, 1.0] {
            let stride = STRIDE_UNITS * (1.0 + (RUN_STRIDE - 1.0) * run);
            let steps = 400;
            // Vị trí bàn chân trên mặt đất (toạ độ thế giới) ở đầu mỗi lần chạm đất.
            let mut planted: [Option<f32>; 4] = [None; 4];
            let mut worst = 0.0f32;
            for i in 0..steps {
                let phase = i as f32 / steps as f32 * 2.0 * TAU;
                let pose = Pose {
                    gait: 1.0,
                    run,
                    gait_phase: phase % TAU,
                    ..Pose::default()
                };
                let travel = phase / TAU * stride;
                let sk = target_skeleton(&pose);
                for k in 0..4 {
                    let paw = sk.legs[k].paw;
                    if paw.z < 0.05 {
                        let world = paw.x + travel;
                        let start = *planted[k].get_or_insert(world);
                        worst = worst.max((world - start).abs());
                    } else {
                        planted[k] = None;
                    }
                }
            }
            assert!(worst < 0.6, "run={run}: bàn chân trượt {worst:.2} đơn vị");
        }
    }

    #[test]
    fn swing_starts_and_ends_at_the_planted_speed() {
        let stance = 0.6;
        let e = 1e-3;
        let speed =
            |u: f32| (foot_cycle(u + e, stance).0 - foot_cycle(u - e, stance).0) / (2.0 * e);
        for u in [stance, 1.0 - 2.0 * e] {
            let planted = speed(0.3);
            assert!((speed(u) - planted).abs() < planted.abs() * 0.15, "u={u}");
        }
    }

    #[test]
    fn sitting_lowers_the_hips_and_sleeping_lowers_the_head() {
        let mut rig = Rig::new(&still_pose());
        settle(&mut rig, &still_pose(), State::Idle, 1.5);
        let stand = *rig.skeleton();
        settle(
            &mut rig,
            &Pose {
                sit: 1.0,
                ..still_pose()
            },
            State::Sit,
            2.0,
        );
        let sit = *rig.skeleton();
        assert!(sit.hips.z < stand.hips.z - 10.0, "ngồi phải hạ mông");
        assert!(sit.head.z >= stand.head.z - 1.0, "ngồi vẫn ngẩng đầu");
        settle(
            &mut rig,
            &Pose {
                sleep: 1.0,
                ..still_pose()
            },
            State::Sleep,
            3.0,
        );
        let sleep = *rig.skeleton();
        assert!(sleep.head.z < 20.0, "ngủ thì gục đầu: {}", sleep.head.z);
        assert!(
            sleep.tail.iter().skip(4).all(|p| p.z < 12.0),
            "đuôi quấn sát đất"
        );
    }

    #[test]
    fn heading_turns_the_whole_body() {
        let pose = Pose {
            heading: PI,
            ..still_pose()
        };
        let mut rig = Rig::new(&pose);
        settle(&mut rig, &pose, State::Idle, 1.0);
        let s = rig.skeleton();
        assert!(s.snout.x < s.hips.x, "quay trái thì mũi ở bên trái");
        let (forward, left, up) = s.head_basis();
        assert!(forward.x < -0.8, "{forward:?}");
        assert!((forward.dot(left)).abs() < 1e-3 && (forward.dot(up)).abs() < 1e-3);
        assert!(up.z > 0.7);
    }

    #[test]
    fn moving_drags_the_tail_and_head_behind() {
        let pose = still_pose();
        let mut rig = Rig::new(&pose);
        settle(&mut rig, &pose, State::Idle, 1.0);
        let rest = *rig.skeleton();
        // Mèo bị kéo nhanh sang phải trong 0,2 giây.
        for _ in 0..12 {
            rig.update(DT, &pose, State::Idle, Vec3::new(6.0, 0.0, 0.0));
        }
        let s = rig.skeleton();
        let tip = TAIL_SEGMENTS;
        assert!(
            s.tail[tip].x < rest.tail[tip].x - 3.0,
            "chóp đuôi phải trễ lại phía sau"
        );
        assert!(s.head.x < rest.head.x, "đầu trễ nhịp một chút");
        // Rồi mọi thứ về chỗ cũ, có nảy nhưng không trôi mất.
        settle(&mut rig, &pose, State::Idle, 3.0);
        assert!((rig.skeleton().tail[tip] - rest.tail[tip]).length() < 2.5);
    }

    #[test]
    fn turning_swings_the_ears_behind_then_they_settle() {
        let mut rig = Rig::new(&still_pose());
        settle(&mut rig, &still_pose(), State::Idle, 1.0);
        let ear = |rig: &Rig, pose: &Pose| {
            let t = target_skeleton(pose);
            (rig.skeleton().ear_left - rig.skeleton().head) - (t.ear_left - t.head)
        };
        // Quay nửa vòng trong 0,25 giây.
        let mut worst = 0.0_f32;
        let mut pose = still_pose();
        for i in 1..=15 {
            pose.heading = -PI * i as f32 / 15.0;
            rig.update(DT, &pose, State::Walk, Vec3::ZERO);
            worst = worst.max(ear(&rig, &pose).length());
        }
        assert!(worst > 0.8, "tai phải trễ theo cú quay: {worst}");
        // Dừng trước lúc giật tai ngẫu nhiên đầu tiên (giây thứ 3).
        settle(&mut rig, &pose, State::Idle, 1.5);
        let rest = ear(&rig, &pose).length();
        assert!(rest < 0.1, "{rest}");
    }

    #[test]
    fn tail_segments_keep_their_length() {
        let mut rig = Rig::new(&still_pose());
        for i in 0..600 {
            let pose = Pose {
                gait: 1.0,
                run: 1.0,
                gait_phase: i as f32 * 0.3 % TAU,
                tail_phase: i as f32 * 0.1,
                ..still_pose()
            };
            rig.update(
                DT,
                &pose,
                State::Run,
                Vec3::new(8.0, (i as f32 * 0.05).sin() * 4.0, 0.0),
            );
            let s = rig.skeleton();
            for w in s.tail.windows(2) {
                let len = (w[1] - w[0]).length();
                // Co giãn làm đổi tỉ lệ một chút, không được giãn quá 25%.
                assert!(
                    (len - TAIL_SEGMENT_LEN).abs() < TAIL_SEGMENT_LEN * 0.25,
                    "đốt đuôi dài {len}"
                );
            }
        }
    }

    #[test]
    fn state_changes_kick_a_squash_that_settles() {
        let pose = still_pose();
        let mut rig = Rig::new(&pose);
        settle(&mut rig, &pose, State::Idle, 0.5);
        rig.update(DT, &pose, State::Startled, Vec3::ZERO);
        let mut peak = 0.0_f32;
        for _ in 0..20 {
            rig.update(DT, &pose, State::Startled, Vec3::ZERO);
            peak = peak.max(rig.squash());
        }
        assert!(peak > 0.05, "giật mình phải vươn người lên: {peak}");
        settle(&mut rig, &pose, State::Startled, 3.0);
        assert!(rig.squash().abs() < 0.01);
    }

    #[test]
    fn jumps_stretch_on_takeoff_and_squash_on_landing() {
        let pose = still_pose();
        let peak = |from: State, to: State| {
            let mut rig = Rig::new(&pose);
            settle(&mut rig, &pose, from, 0.5);
            let mut extreme = 0.0_f32;
            for _ in 0..20 {
                rig.update(DT, &pose, to, Vec3::ZERO);
                let q = rig.squash();
                if q.abs() > extreme.abs() {
                    extreme = q;
                }
            }
            extreme
        };
        assert!(peak(State::Idle, State::Binky) > 0.05);
        assert!(peak(State::Binky, State::Idle) < -0.05);
        assert!(peak(State::Pounce, State::Idle) < -0.05);
        assert!(peak(State::Idle, State::Run) < -0.02);
    }

    #[test]
    fn motion_does_not_depend_on_frame_rate() {
        let run = |fps: f32| {
            let dt = 1.0 / fps;
            let mut rig = Rig::new(&still_pose());
            let mut t = 0.0_f32;
            while t < 1.2 {
                let pose = Pose {
                    sit: (t * 2.0).min(1.0),
                    look: crate::Vec2::new(0.5, -0.3),
                    time: t,
                    ..still_pose()
                };
                rig.update(dt, &pose, State::Sit, Vec3::ZERO);
                t += dt;
            }
            *rig.skeleton()
        };
        let (a, b) = (run(30.0), run(144.0));
        for (p, q) in a.points().zip(b.points()) {
            assert!((p - q).length() < 1.5, "{p:?} so với {q:?}");
        }
    }

    #[test]
    fn violent_shaking_never_stretches_the_body_or_ears() {
        let pose = Pose::default();
        let mut rig = Rig::new(&pose);
        let rest = target_skeleton(&pose);
        let len = |a: Vec3, b: Vec3| (a - b).length();
        for i in 0..240 {
            // Giật qua lại 44 đơn vị mỗi khung, ngay dưới ngưỡng dịch tức thời.
            let dir = if (i / 4) % 2 == 0 { 1.0 } else { -1.0 };
            rig.update(DT, &pose, State::Dragged, Vec3::new(44.0 * dir, 0.0, 0.0));
            let s = rig.skeleton();
            for (a, b, ra, rb) in [
                (s.chest, s.spine, rest.chest, rest.spine),
                (s.head, s.neck, rest.head, rest.neck),
                (s.ear_left, s.head, rest.ear_left, rest.head),
                (s.ear_right, s.head, rest.ear_right, rest.head),
            ] {
                let r = len(ra, rb);
                // Co giãn (squash) được phép thêm khoảng 25%.
                assert!(len(a, b) < r * 1.5, "xương dài {} so với {r}", len(a, b));
            }
            for (i, leg) in s.legs.iter().enumerate() {
                let (u, l) = if i < 2 { FRONT_LEG } else { BACK_LEG };
                assert!(
                    len(leg.paw, leg.root) <= (u + l) * 1.25,
                    "chân {i} bị kéo dài"
                );
            }
        }
    }

    #[test]
    fn kneading_presses_the_front_paws_in_turn() {
        let at = |time: f32| {
            let pose = Pose {
                sit: 1.0,
                knead: 1.0,
                time,
                ..still_pose()
            };
            let s = target_skeleton(&pose);
            (s.legs[FRONT_LEFT].paw.z, s.legs[FRONT_RIGHT].paw.z)
        };
        let (l, r) = at(0.3);
        assert!(l > r + 3.0, "{l} {r}");
        let (l, r) = at(0.3 + PI / 5.5);
        assert!(r > l + 3.0, "{l} {r}");
    }

    #[test]
    fn washing_brings_both_paws_to_the_face() {
        let pose = Pose {
            sit: 1.0,
            wash: 1.0,
            ..still_pose()
        };
        let s = target_skeleton(&pose);
        for i in [FRONT_LEFT, FRONT_RIGHT] {
            let d = (s.legs[i].paw - s.snout).length();
            assert!(d < 20.0, "chân {i} cách mõm {d}");
        }
    }

    #[test]
    fn chasing_the_tail_brings_the_tail_tip_near_the_head() {
        let still = target_skeleton(&still_pose());
        let pose = Pose {
            chase_tail: 1.0,
            ..still_pose()
        };
        let s = target_skeleton(&pose);
        let gap = |s: &Skeleton| (s.tail[TAIL_SEGMENTS] - s.snout).length();
        assert!(gap(&s) < gap(&still) * 0.7, "{} {}", gap(&s), gap(&still));
    }

    #[test]
    fn listening_perks_the_ears_and_tilts_the_head() {
        let ears = |time: f32| {
            let pose = Pose {
                listen: 1.0,
                time,
                ..still_pose()
            };
            let s = target_skeleton(&pose);
            s.ear_left.z - s.ear_right.z
        };
        let tilt = PI / 2.0 / 2.4;
        assert!(ears(tilt) < -4.0 && ears(tilt * 3.0) > 4.0);
    }

    #[test]
    fn grooming_paw_reaches_the_mouth() {
        let pose = Pose {
            sit: 1.0,
            groom: 1.0,
            ..Pose::default()
        };
        let mut rig = Rig::new(&Pose::default());
        for _ in 0..240 {
            rig.update(DT, &pose, State::Groom, Vec3::ZERO);
        }
        let s = rig.skeleton();
        let paw = s.legs[FRONT_RIGHT].paw;
        let other = s.legs[FRONT_LEFT].paw;
        assert!(paw.z > other.z + 10.0, "chân phải giơ lên: {paw:?}");
        assert!(
            (paw - s.snout).length() < 16.0,
            "chân phải tới gần miệng: {paw:?} {:?}",
            s.snout
        );
    }
}
