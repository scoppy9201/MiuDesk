//! Chiếu bộ xương 3D lên màn hình và ghép thành các lớp khối.
//!
//! Mỗi lớp là một nhóm khối nón hoà mềm vào nhau, có một đường viền chung. Các lớp
//! được vẽ từ xa tới gần theo độ sâu camera, nên khi mèo quay người, đuôi và chân
//! phía xa tự chui ra sau thân.

use super::geom::V2;
use crate::Appearance;
use miu_core::rig::{BACK_LEFT, BACK_RIGHT, TAIL_SEGMENTS};
use miu_core::{Camera, Skeleton, Vec3};

/// Bộ phận của một khối, quyết định màu lông và hoa văn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    /// Thân, `u` chạy từ 0 ở hông tới 1 ở cổ.
    Body {
        u0: f32,
        u1: f32,
    },
    Head,
    Cheek,
    Snout,
    Ear,
    /// Chân: đùi, cẳng hoặc bàn chân.
    Thigh,
    Shin,
    Paw,
    /// Đuôi, `k` chạy từ 0 ở gốc tới 1 ở chóp.
    Tail {
        k0: f32,
        k1: f32,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Prim {
    pub a: V2,
    pub b: V2,
    pub ra: f32,
    pub rb: f32,
    pub part: Part,
    /// Nhóm trong lớp: 0 là khối chính, khác 0 là chân gần dính vào thân (có đường gấp).
    pub group: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerKind {
    Body,
    Head,
    Tail,
    Leg,
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub kind: LayerKind,
    pub prims: Vec<Prim>,
    /// Bề rộng vùng hoà mềm, pixel.
    pub blend: f32,
    pub depth: f32,
    /// Độ sáng (chân phía xa tối hơn).
    pub light: f32,
    /// Bề dày ước lượng của khối, pixel, để đổ sáng theo hình tròn.
    pub thickness: f32,
}

/// Các điểm trên màn hình mà phần vẽ mặt và phụ kiện cần.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub cam: Camera,
    pub origin: V2,
    pub scale: f32,
}

/// Tỉ lệ tạo hình kiểu chibi áp lên vị trí các khớp: thân ngắn lại, thấp xuống nên chân
/// ngắn và mập. Chỉ đổi lúc vẽ; chuyển động của bộ xương giữ nguyên.
pub const STYLE_X: f32 = 0.8;
pub const STYLE_Z: f32 = 0.78;

impl Frame {
    /// Vị trí một khớp trên màn hình (đã áp tỉ lệ chibi).
    pub fn to_screen(self, p: Vec3) -> V2 {
        self.offset(
            V2::new(self.origin.x, self.origin.y),
            Vec3::new(p.x * STYLE_X, p.y, p.z * STYLE_Z),
        )
    }

    /// Điểm lệch `d` (không áp tỉ lệ chibi) so với khớp `anchor`. Dùng cho các chi tiết trên
    /// đầu để đầu luôn tròn dù thân bị nén.
    pub fn at(self, anchor: Vec3, d: Vec3) -> V2 {
        self.offset(self.to_screen(anchor), d)
    }

    fn offset(self, base: V2, d: Vec3) -> V2 {
        let (x, y) = self.cam.project(d);
        V2::new(base.x + x * self.scale, base.y + y * self.scale)
    }
}

pub struct Shapes {
    pub layers: Vec<Layer>,
    /// Trục sống lưng trên màn hình, để đặt hoa văn lên thân.
    pub spine: [V2; 4],
    pub body_radius: f32,
}

fn prim(a: V2, b: V2, ra: f32, rb: f32, part: Part) -> Prim {
    Prim {
        a,
        b,
        ra,
        rb,
        part,
        group: 0,
    }
}

/// Bán kính thân theo đơn vị bộ xương.
pub const HIPS_R: f32 = 13.0;
pub const CHEST_R: f32 = 12.5;
/// Đầu to kiểu chibi.
pub const HEAD_R: f32 = 16.5;

pub fn build(s: &Skeleton, look: &Appearance, f: &Frame) -> Shapes {
    let k = f.scale;
    let sc = |p: Vec3| f.to_screen(p);
    let depth = |p: Vec3| f.cam.depth(p);
    // Độ sâu theo mặt đất: thứ tự lớp không đổi chỉ vì một bộ phận giơ cao hơn.
    let flat = |p: Vec3| f.cam.depth(Vec3::new(p.x, p.y, 0.0));
    let chub = look.chubby;

    // Thân: hông → lưng → ngực → cổ.
    let spine = [sc(s.hips), sc(s.spine), sc(s.chest), sc(s.neck)];
    let radii = [HIPS_R * chub, 12.8 * chub, CHEST_R * chub, 9.0];
    let mut body = Layer {
        kind: LayerKind::Body,
        prims: Vec::new(),
        blend: 6.0 * k,
        depth: flat((s.hips + s.chest) * 0.5),
        light: 1.0,
        thickness: 12.0 * k,
    };
    for i in 0..3 {
        body.prims.push(prim(
            spine[i],
            spine[i + 1],
            radii[i] * k,
            radii[i + 1] * k,
            Part::Body {
                u0: i as f32 / 3.0,
                u1: (i + 1) as f32 / 3.0,
            },
        ));
    }

    let mut layers = Vec::new();
    for (i, leg) in s.legs.iter().enumerate() {
        let back = matches!(i, BACK_LEFT | BACK_RIGHT);
        let anchor = if back { s.hips } else { s.chest };
        let near = depth(leg.root) < depth(anchor) - 0.5;
        let (thigh, shin) = if back { (7.5, 5.2) } else { (6.0, 5.0) };
        let foot = (leg.paw - leg.knee).normalize_or(Vec3::new(0.0, 0.0, -1.0));
        let toe = leg.paw + Vec3::new(foot.x, foot.y, 0.0) * 0.6;
        // Gốc chân đặt hơi lên trong thân để chỗ nối liền mạch.
        let root = leg.root + Vec3::new(0.0, 0.0, 3.0);
        let mut prims = vec![
            prim(
                sc(root),
                sc(leg.knee),
                thigh * k,
                shin * 0.95 * k,
                Part::Thigh,
            ),
            prim(sc(leg.knee), sc(leg.paw), shin * k, 4.6 * k, Part::Shin),
            prim(sc(leg.paw), sc(toe), 5.0 * k, 4.8 * k, Part::Paw),
        ];
        if near {
            for p in &mut prims {
                p.group = 1 + (i as u8);
            }
            body.prims.extend(prims);
        } else {
            // Chân phía xa: lớp riêng nằm sau thân.
            prims.iter_mut().for_each(|p| p.group = 0);
            layers.push(Layer {
                kind: LayerKind::Leg,
                prims,
                blend: 2.0 * k,
                depth: flat(anchor) + 4.0 + i as f32 * 0.01,
                light: 0.86,
                thickness: 4.0 * k,
            });
        }
    }

    layers.push(tail_layer(s, f));
    layers.push(head_layer(s, look, f));
    layers.push(body);

    // Vẽ từ xa tới gần.
    layers.sort_by(|a, b| b.depth.total_cmp(&a.depth));
    Shapes {
        layers,
        spine,
        body_radius: CHEST_R * chub * k,
    }
}

/// Đuôi: từ gốc tới chóp nhỏ dần, chóp hơi xù.
fn tail_layer(s: &Skeleton, f: &Frame) -> Layer {
    let k = f.scale;
    let sc = |p: Vec3| f.to_screen(p);
    let flat = |p: Vec3| f.cam.depth(Vec3::new(p.x, p.y, 0.0));
    let mut tail = Layer {
        kind: LayerKind::Tail,
        prims: Vec::new(),
        blend: 1.5 * k,
        depth: 0.0,
        light: 0.97,
        thickness: 3.0 * k,
    };
    let n = TAIL_SEGMENTS as f32;
    let radius = |j: usize| {
        let t = j as f32 / n;
        (4.4 - 1.4 * t + 0.6 * ((t - 0.85).max(0.0) / 0.15)) * k
    };
    for j in 0..TAIL_SEGMENTS {
        tail.prims.push(prim(
            sc(s.tail[j]),
            sc(s.tail[j + 1]),
            radius(j),
            radius(j + 1),
            Part::Tail {
                k0: j as f32 / n,
                k1: (j + 1) as f32 / n,
            },
        ));
    }
    let mid = s.tail[3..9].iter().fold(Vec3::ZERO, |acc, &p| acc + p) * (1.0 / 6.0);
    // Đuôi ưu tiên nằm sau thân, chỉ ra trước khi thật sự gần camera hơn.
    tail.depth = flat(mid) + 3.0;
    tail
}

/// Đầu: khối cầu, hai má, mõm và hai tai.
fn head_layer(s: &Skeleton, look: &Appearance, f: &Frame) -> Layer {
    let k = f.scale;
    let sc = |p: Vec3| f.to_screen(p);
    let flat = |p: Vec3| f.cam.depth(Vec3::new(p.x, p.y, 0.0));
    let (fwd, left, up) = s.head_basis();
    let mut head = Layer {
        kind: LayerKind::Head,
        prims: Vec::new(),
        blend: 4.0 * k,
        depth: flat(s.head) - 3.0,
        light: 1.0,
        thickness: 14.0 * k,
    };
    let c = sc(s.head);
    head.prims
        .push(prim(c, c, HEAD_R * k, HEAD_R * k, Part::Head));
    let at = |d: Vec3| f.at(s.head, d);
    // Hai má làm mặt bầu ra hai bên, mõm nhô nhẹ phía trước dưới.
    for side in [1.0, -1.0] {
        let cheek = at(fwd * 4.0 + left * (6.5 * side) - up * 5.0);
        head.prims
            .push(prim(cheek, cheek, 10.0 * k, 10.0 * k, Part::Cheek));
    }
    head.prims.push(prim(
        at(fwd * 9.0 - up * 5.5),
        at(fwd * 11.5 - up * 5.0),
        5.5 * k,
        4.8 * k,
        Part::Snout,
    ));
    let reach = 1.22 + 0.16 * look.ear_size;
    for (ear, side) in [(s.ear_left, 1.0), (s.ear_right, -1.0)] {
        // Tách hai tai ra hai bên và hơi ngả về trước để nhìn nghiêng vẫn thấy đủ hai tai.
        let dir =
            ((ear - s.head).normalize_or(up) + left * (0.35 * side) + fwd * (0.1 + 0.3 * side))
                .normalize_or(up);
        head.prims.push(prim(
            at(dir * (HEAD_R * 0.6)),
            at(dir * (HEAD_R * reach)),
            7.6 * look.ear_size * k,
            1.5 * k,
            Part::Ear,
        ));
    }
    head
}

#[cfg(test)]
mod tests {
    use super::*;
    use miu_core::Pose;
    use miu_core::rig::target_skeleton;

    fn frame() -> Frame {
        Frame {
            cam: Camera::default(),
            origin: V2::new(120.0, 172.0),
            scale: 1.0,
        }
    }

    fn order(pose: &Pose) -> Vec<LayerKind> {
        let s = target_skeleton(pose);
        build(&s, &Appearance::default(), &frame())
            .layers
            .iter()
            .map(|l| l.kind)
            .collect()
    }

    #[test]
    fn side_view_puts_tail_behind_body_and_head_in_front() {
        let o = order(&Pose::default());
        let pos = |k| o.iter().position(|&x| x == k).unwrap();
        assert!(pos(LayerKind::Tail) < pos(LayerKind::Body), "{o:?}");
        assert!(pos(LayerKind::Head) > pos(LayerKind::Body), "{o:?}");
        // Chân phía xa luôn ở sau thân.
        for (i, k) in o.iter().enumerate() {
            if *k == LayerKind::Leg {
                assert!(i < pos(LayerKind::Body));
            }
        }
    }

    #[test]
    fn facing_away_brings_the_tail_forward() {
        let pose = Pose {
            heading: std::f32::consts::FRAC_PI_2,
            ..Pose::default()
        };
        let o = order(&pose);
        let pos = |k| o.iter().position(|&x| x == k).unwrap();
        assert!(pos(LayerKind::Tail) > pos(LayerKind::Body), "{o:?}");
        assert!(pos(LayerKind::Head) < pos(LayerKind::Body), "{o:?}");
    }

    #[test]
    fn side_view_has_two_near_legs_in_the_body_layer() {
        let s = target_skeleton(&Pose::default());
        let shapes = build(&s, &Appearance::default(), &frame());
        let body = shapes
            .layers
            .iter()
            .find(|l| l.kind == LayerKind::Body)
            .unwrap();
        let mut groups: Vec<u8> = body.prims.iter().map(|p| p.group).collect();
        groups.dedup();
        assert_eq!(groups.len(), 3, "{groups:?}");
        let legs = shapes
            .layers
            .iter()
            .filter(|l| l.kind == LayerKind::Leg)
            .count();
        assert_eq!(legs, 2);
    }
}
