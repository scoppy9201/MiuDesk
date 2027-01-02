//! Chiếu bộ xương 3D lên màn hình và ghép thành các lớp khối.
//!
//! Mỗi lớp là một nhóm khối nón hoà mềm vào nhau, có một đường viền chung. Các lớp
//! được vẽ từ xa tới gần theo độ sâu camera, nên khi mèo quay người, đuôi và chân
//! phía xa tự chui ra sau thân.

use super::geom::V2;
use crate::{Appearance, Species};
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
    /// Pixel trên một đơn vị cho bán kính khối và chi tiết trên đầu.
    pub scale: f32,
    /// Pixel trên một đơn vị cho vị trí khớp. Nhỏ hơn `scale` thì các khối phồng lên
    /// quanh bộ xương: thân gọn, chân mập, đầu to mà chuyển động không đổi.
    pub joint: f32,
}

/// Các khối phồng bao nhiêu so với khoảng cách giữa các khớp.
pub const PLUMP: f32 = 1.12;

/// Tỉ lệ tạo hình kiểu chibi áp lên vị trí các khớp: thân ngắn lại, thấp xuống nên chân
/// ngắn và mập. Chỉ đổi lúc vẽ; chuyển động của bộ xương giữ nguyên.
pub const STYLE_X: f32 = 0.8;
pub const STYLE_Z: f32 = 0.78;

impl Frame {
    /// Vị trí một khớp trên màn hình (đã áp tỉ lệ chibi).
    pub fn to_screen(self, p: Vec3) -> V2 {
        let (x, y) = self
            .cam
            .project(Vec3::new(p.x * STYLE_X, p.y, p.z * STYLE_Z));
        V2::new(
            self.origin.x + x * self.joint,
            self.origin.y + y * self.joint,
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
pub const HEAD_R: f32 = 19.0;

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

    layers.push(tail_layer(s, look, f));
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
fn tail_layer(s: &Skeleton, look: &Appearance, f: &Frame) -> Layer {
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
    let mid = s.tail[3..9].iter().fold(Vec3::ZERO, |acc, &p| acc + p) * (1.0 / 6.0);
    // Đuôi ưu tiên nằm sau thân, chỉ ra trước khi thật sự gần camera hơn.
    tail.depth = flat(mid) + 3.0;
    // Thỏ, gấu, gấu trúc: đuôi cục bông ngay sau hông.
    let pom = match look.species {
        Species::Bunny => Some(7.0),
        Species::Hamster => Some(3.2),
        Species::Bear | Species::Panda => Some(4.5),
        Species::Goat => Some(3.6),
        Species::Pig => Some(2.8),
        Species::Deer => Some(3.4),
        // Koala gần như không có đuôi: một chỏm bé xíu giấu sau hông.
        Species::Koala => Some(1.5),
        // Ong: đuôi là một chóp ngòi bé xíu.
        Species::Bee => Some(2.2),
        // Nhím: đuôi cụt xíu lẫn trong gai.
        Species::Hedgehog => Some(1.6),
        _ => None,
    };
    if let Some(r) = pom {
        let p = sc(s.tail[1]);
        tail.prims
            .push(prim(p, p, r * k, r * k, Part::Tail { k0: 0.0, k1: 0.0 }));
        tail.depth = flat(s.hips) + 3.0;
        return tail;
    }
    let radius = |j: usize| {
        let t = j as f32 / n;
        match look.species {
            // Đuôi cáo xù to ở giữa, thon lại ở chóp.
            Species::Fox => {
                (3.6 + 5.2 * (std::f32::consts::PI * t.min(0.95)).sin().powf(0.7) - 1.0 * t) * k
            }
            Species::Puppy => (5.0 - 1.6 * t) * k,
            // Đuôi gấu mèo, gấu trúc đỏ: xù đều, to gần hết chiều dài, chóp tròn.
            Species::Raccoon => (4.0 + 2.2 * (std::f32::consts::PI * t).sin().powf(0.5)) * k,
            Species::RedPanda => (4.2 + 2.8 * (std::f32::consts::PI * t).sin().powf(0.5)) * k,
            // Đuôi chuột dài, mảnh như sợi dây.
            Species::Mouse => (1.9 - 0.9 * t) * k,
            // Sóc: đuôi to xù gần bằng thân, phình mạnh ở nửa sau.
            Species::Squirrel => {
                (4.2 + 7.4 * (std::f32::consts::PI * (0.15 + 0.8 * t)).sin().powf(0.6)) * k
            }
            // Voi: đuôi mảnh như sợi dây, chóp có chùm lông nhỏ.
            Species::Elephant => (1.5 - 0.3 * t + 2.0 * ((t - 0.82).max(0.0) / 0.18).powf(0.7)) * k,
            // Sói: đuôi xù dày, rủ thấp.
            Species::Wolf => {
                (3.8 + 4.2 * (std::f32::consts::PI * t.min(0.95)).sin().powf(0.7) - 1.2 * t) * k
            }
            // Rái cá: đuôi to khoẻ ở gốc, thon đều về chóp.
            Species::Otter => (5.6 - 3.8 * t) * k,
            // Sư tử: đuôi mảnh, chóp có chùm lông tròn.
            Species::Lion => (2.2 - 0.4 * t + 3.4 * ((t - 0.8).max(0.0) / 0.2).powf(0.7)) * k,
            Species::Dragon => (5.0 - 3.6 * t) * k,
            _ => (4.4 - 1.4 * t + 0.6 * ((t - 0.85).max(0.0) / 0.15)) * k,
        }
    };
    // Đuôi cún ngắn, vẫy được: chỉ dùng phần gốc của chuỗi đốt đuôi.
    let segments = if look.species == Species::Puppy {
        TAIL_SEGMENTS * 3 / 5
    } else {
        TAIL_SEGMENTS
    };
    for j in 0..segments {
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
    if look.species == Species::Dragon {
        // Chóp đuôi rồng hình lá: khối nón to ở gốc, nhọn dần ra ngoài.
        let (a, b) = (s.tail[segments - 1], s.tail[segments]);
        let dir = (b - a).normalize_or(Vec3::new(-1.0, 0.0, 0.0));
        tail.prims.push(prim(
            sc(b + dir * 1.5),
            sc(b + dir * 10.0),
            5.2 * k,
            0.6 * k,
            Part::Tail { k0: 1.0, k1: 1.0 },
        ));
    }
    tail
}

/// Một khúc vòi voi: hai đầu tính theo trục trước và trên của đầu, bán kính hai đầu.
type TrunkPiece = (fn(Vec3, Vec3) -> Vec3, fn(Vec3, Vec3) -> Vec3, f32, f32);

/// Vòi voi nối tiếp khối mõm: rủ xuống trước ngực rồi hếch chóp ra trước.
pub const TRUNK: [TrunkPiece; 2] = [
    (
        |f, u| f * 19.5 - u * 13.0,
        |f, u| f * 20.5 - u * 24.0,
        5.0,
        3.9,
    ),
    (
        |f, u| f * 20.5 - u * 24.0,
        |f, u| f * 24.0 - u * 28.5,
        3.9,
        3.4,
    ),
];

/// Chóp vòi voi theo trục đầu, để hiệu ứng phun nước bắn ra đúng chỗ.
pub fn trunk_tip(fwd: Vec3, up: Vec3) -> Vec3 {
    (TRUNK[1].1)(fwd, up)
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
        // Hamster má phúng phính như đang nhét đầy hạt.
        let r = if look.species == Species::Hamster {
            12.5
        } else {
            10.0
        };
        head.prims
            .push(prim(cheek, cheek, r * k, r * k, Part::Cheek));
    }
    let (snout_a, snout_b, snout_ra, snout_rb) = match look.species {
        Species::Fox => (fwd * 9.0 - up * 5.0, fwd * 16.0 - up * 5.5, 6.0, 2.8),
        Species::Bear | Species::Panda | Species::Puppy => {
            (fwd * 9.5 - up * 5.5, fwd * 12.5 - up * 5.5, 7.0, 6.2)
        }
        Species::Raccoon | Species::Mouse => {
            (fwd * 9.0 - up * 5.0, fwd * 14.0 - up * 5.5, 5.8, 2.8)
        }
        Species::Goat => (fwd * 9.0 - up * 5.5, fwd * 13.0 - up * 7.0, 6.0, 5.0),
        Species::Dragon => (fwd * 9.5 - up * 5.0, fwd * 13.0 - up * 5.0, 6.6, 5.6),
        // Bê: mõm to bè; heo: mõm ngắn tròn như khúc ống.
        Species::Cow => (fwd * 9.0 - up * 6.0, fwd * 12.5 - up * 6.8, 8.2, 7.4),
        Species::Pig => (fwd * 9.0 - up * 4.2, fwd * 13.5 - up * 4.4, 6.2, 6.0),
        Species::Deer => (fwd * 9.0 - up * 5.0, fwd * 13.5 - up * 5.8, 5.6, 3.8),
        // Voi: vòi to ở gốc, thon dần, rủ cong xuống trước ngực.
        Species::Elephant => (fwd * 12.0 - up * 3.5, fwd * 19.5 - up * 13.0, 7.2, 5.0),
        // Sói: mõm dài chắc, to hơn mõm cáo.
        Species::Wolf => (fwd * 12.0 - up * 5.5, fwd * 23.0 - up * 7.5, 7.4, 4.4),
        // Rái cá: mõm ngắn bè, đầu tròn dẹt.
        Species::Otter => (fwd * 8.5 - up * 5.5, fwd * 12.0 - up * 5.8, 6.8, 6.0),
        // Nhím: mõm nhọn dài, chúi xuống một chút.
        Species::Hedgehog => (fwd * 8.5 - up * 5.0, fwd * 15.0 - up * 6.5, 5.8, 2.2),
        _ => (fwd * 9.0 - up * 5.5, fwd * 11.5 - up * 5.0, 5.5, 4.8),
    };
    head.prims.push(prim(
        at(snout_a),
        at(snout_b),
        snout_ra * k,
        snout_rb * k,
        Part::Snout,
    ));
    // Vòi voi dài quá khối đầu (bán kính HEAD_R): thêm hai khúc rủ xuống rồi hếch chóp.
    if look.species == Species::Elephant {
        for (a, b, ra, rb) in TRUNK {
            head.prims.push(prim(
                at(a(fwd, up)),
                at(b(fwd, up)),
                ra * k,
                rb * k,
                Part::Snout,
            ));
        }
    }
    let size = look.ear_size;
    for (ear, side) in [(s.ear_left, 1.0), (s.ear_right, -1.0)] {
        // Tách hai tai ra hai bên và ngả một tai về trước để nhìn nghiêng vẫn thấy đủ hai tai.
        let spread = match look.species {
            Species::Bunny => 0.15,
            Species::Mouse => 0.55,
            _ => 0.35,
        };
        let dir =
            ((ear - s.head).normalize_or(up) + left * (spread * side) + fwd * (0.1 + 0.3 * side))
                .normalize_or(up);
        let (a, b, ra, rb) = ear_shape(look.species, dir, (up, left, fwd), side, size);
        head.prims
            .push(prim(at(a), at(b), ra * size * k, rb * size * k, Part::Ear));
    }
    head
}

/// Tai của từng loài: hai đầu khối nón (tính từ tâm đầu) và bán kính hai đầu.
/// `dir` là hướng tai đã tách sang hai bên, `side` là 1 cho tai trái, -1 cho tai phải.
fn ear_shape(
    species: Species,
    dir: Vec3,
    (up, left, fwd): (Vec3, Vec3, Vec3),
    side: f32,
    size: f32,
) -> (Vec3, Vec3, f32, f32) {
    match species {
        Species::Fox => (dir * (HEAD_R * 0.6), dir * (HEAD_R * 1.55), 8.6, 1.3),
        Species::Bunny => (dir * (HEAD_R * 0.7), dir * (HEAD_R * 2.15), 4.6, 3.9),
        Species::Tiger => (dir * (HEAD_R * 0.7), dir * (HEAD_R * 1.12), 6.4, 4.2),
        // Sư tử: tai tròn nhỏ ló ra khỏi bờm.
        Species::Lion => {
            let c = dir * (HEAD_R * 0.92);
            (c, c, 4.4, 4.4)
        }
        // Voi: tai to bè như hai cái quạt chìa ra hai bên đầu.
        Species::Elephant => (
            (up * 0.25 + left * (0.82 * side) - fwd * 0.1) * HEAD_R,
            (left * (1.1 * side) - up * 0.3 - fwd * 0.15) * HEAD_R,
            9.0,
            8.2,
        ),
        // Sói: tai tam giác dựng cao, gốc rộng.
        Species::Wolf => (dir * (HEAD_R * 0.6), dir * (HEAD_R * 1.42), 7.6, 1.6),
        // Rái cá: tai tròn xíu nằm thấp hai bên đầu.
        Species::Otter => {
            let c = dir * (HEAD_R * 0.9) - up * 2.0;
            (c, c, 3.2, 3.2)
        }
        // Nhím: tai tròn bé ló ra trước hàng gai.
        Species::Hedgehog => {
            let c = dir * (HEAD_R * 0.86);
            (c, c, 3.8, 3.8)
        }
        // Sóc: tai nhọn nhỏ dựng đứng.
        Species::Squirrel => (dir * (HEAD_R * 0.62), dir * (HEAD_R * 1.32), 5.6, 1.6),
        Species::Bear | Species::Panda => {
            let c = dir * (HEAD_R * 0.9);
            (c, c, 5.8, 5.8)
        }
        Species::Hamster => {
            let c = dir * (HEAD_R * 0.88);
            (c, c, 4.6, 4.6)
        }
        Species::Puppy => (
            (up * 0.62 + left * (0.72 * side)) * HEAD_R,
            (left * (1.02 * side) - up * 0.2 + fwd * 0.12) * HEAD_R,
            5.6,
            5.2,
        ),
        Species::Raccoon => (dir * (HEAD_R * 0.62), dir * (HEAD_R * 1.18), 7.0, 2.8),
        Species::RedPanda => (dir * (HEAD_R * 0.7), dir * (HEAD_R * 1.12), 7.2, 4.6),
        // Chuột nhắt: tai tròn to gần bằng nửa cái đầu.
        Species::Mouse => {
            let c = dir * (HEAD_R * 0.98);
            (c, c, 8.8, 8.8)
        }
        // Dê: tai dẹt chìa ngang, hơi rủ xuống.
        Species::Goat => (
            (up * 0.45 + left * (0.72 * side)) * HEAD_R,
            (left * (1.28 * side) + up * 0.05 + fwd * 0.12) * HEAD_R,
            3.2,
            3.9,
        ),
        // Bê: tai to dẹt chìa ngang dưới sừng.
        Species::Cow => (
            (up * 0.4 + left * (0.74 * side)) * HEAD_R,
            (left * (1.36 * side) - up * 0.02 + fwd * 0.1) * HEAD_R,
            3.6,
            4.6,
        ),
        // Heo: tai tam giác cụp về phía trước mặt.
        Species::Pig => (
            dir * (HEAD_R * 0.72),
            (dir * 0.95 + fwd * 0.35 + left * (0.25 * side)) * (HEAD_R * 1.32),
            7.4,
            2.2,
        ),
        // Hươu: tai thuôn dài chìa xiên lên hai bên, dưới gạc.
        Species::Deer => (
            dir * (HEAD_R * 0.6),
            (dir * 0.55 + left * (0.7 * side)) * (HEAD_R * 1.45),
            5.4,
            1.8,
        ),
        // Koala: tai tròn to xù, nằm hẳn hai bên đầu.
        Species::Koala => {
            let c = (up * 0.55 + left * (0.86 * side)) * HEAD_R;
            (c, c, 9.6, 9.6)
        }
        // Ong: râu mảnh vươn cao, chóp phình thành núm tròn.
        Species::Bee => (
            dir * (HEAD_R * 0.8),
            (dir * 1.0 + fwd * 0.25) * (HEAD_R * 1.75),
            0.7,
            2.2,
        ),
        // Rồng: tai vây nhỏ vểnh ra sau.
        Species::Dragon => (
            (up * 0.5 + left * (0.66 * side)) * HEAD_R,
            (left * (1.1 * side) + up * 0.42 - fwd * 0.3) * HEAD_R,
            4.4,
            1.0,
        ),
        Species::Cat => (
            dir * (HEAD_R * 0.6),
            dir * (HEAD_R * (1.22 + 0.16 * size)),
            7.6,
            1.5,
        ),
    }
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
            joint: 1.0,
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
