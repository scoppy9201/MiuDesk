//! Chi tiết riêng của từng loài vẽ thêm bằng nét: mặt nạ gấu mèo, đốm mặt gấu trúc đỏ,
//! sừng dê và rồng, râu dê, gai lưng và cánh non của rồng.

use super::face::{Head, ellipse, fill, line, stroke};
use super::geom::{V2, smoothstep};
use super::shapes::{CHEST_R, Frame, HEAD_R, HIPS_R};
use crate::{Appearance, Rgb, Species};
use miu_core::{Skeleton, Vec3};
use tiny_skia::Pixmap;

fn darken(c: Rgb, k: f32) -> Rgb {
    [
        (c[0] as f32 * k) as u8,
        (c[1] as f32 * k) as u8,
        (c[2] as f32 * k) as u8,
    ]
}

/// Mảng màu trên mặt, vẽ trước mắt để mắt nằm đè lên.
pub(super) fn draw_face_marks(pm: &mut Pixmap, h: &Head, look: &Appearance, roll: f32) {
    let k = h.f.scale;
    let pal = &look.palette;
    // (hướng trên mặt cầu, bán trục ngang, bán trục dọc, góc nghiêng thêm, màu)
    let marks: Vec<([f32; 3], f32, f32, f32, Rgb)> = match look.species {
        Species::Raccoon => vec![
            // Vệt trắng trên mày rồi mặt nạ đen ôm quanh mắt.
            ([0.58, 0.34, 0.5], 0.26, 0.14, 0.3, pal.cream),
            ([0.84, 0.4, -0.02], 0.5, 0.4, 0.3, pal.stripe),
        ],
        Species::RedPanda => vec![
            ([0.62, 0.34, 0.44], 0.19, 0.13, 0.2, pal.cream),
            ([0.7, 0.6, -0.3], 0.26, 0.21, 0.4, pal.cream),
        ],
        // Sói: má sáng ôm xuống cằm và chấm mày sáng trên mắt, kiểu mặt nạ husky.
        Species::Wolf => vec![
            ([0.74, 0.46, -0.34], 0.36, 0.27, 0.35, pal.cream),
            ([0.6, 0.3, 0.46], 0.15, 0.09, 0.2, pal.cream),
        ],
        _ => return,
    };
    for (dir, rx, ry, tilt, color) in marks {
        for side in [1.0, -1.0] {
            let c = h.spot(dir[0], side * dir[1], dir[2], -0.3);
            if c.vis <= 0.05 {
                continue;
            }
            if let Some(path) = ellipse(
                c.pos,
                HEAD_R * rx * k * (0.4 + 0.6 * c.vis),
                HEAD_R * ry * k,
                roll + side * tilt,
            ) {
                fill(pm, &path, color, smoothstep(0.05, 0.3, c.vis));
            }
        }
    }
}

/// Sừng và râu, vẽ sau mặt.
pub(super) fn draw_head_extras(pm: &mut Pixmap, h: &Head, look: &Appearance) {
    let (color, reach) = match look.species {
        Species::Goat => ([226, 206, 170], 7.0),
        Species::Dragon => ([252, 230, 168], 5.5),
        Species::Cow => ([240, 228, 200], 3.2),
        Species::Deer => ([112, 76, 50], 9.0),
        _ => return,
    };
    let k = h.f.scale;
    let edge = darken(color, 0.62);
    // Sừng bên xa vẽ trước.
    let near = if h.left.dot(h.viewer) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    for side in [-near, near] {
        let base_dir = (h.fwd * 0.2 + h.left * (0.36 * side) + h.up * 0.92).normalize_or(h.up);
        let tip_dir = (h.fwd * -0.55 + h.left * (0.42 * side) + h.up * 0.8).normalize_or(h.up);
        let base = h.f.at(h.s.head, base_dir * (HEAD_R - 1.0));
        let mid = h.f.at(
            h.s.head,
            (base_dir + tip_dir).normalize_or(h.up) * (HEAD_R + reach * 0.6),
        );
        let tip = h.f.at(h.s.head, tip_dir * (HEAD_R + reach));
        let across = |a: V2, b: V2| {
            let d = (b - a).normalize_or(V2::new(0.0, -1.0));
            V2::new(-d.y, d.x)
        };
        let (n0, n1) = (across(base, mid), across(mid, tip));
        let (w0, w1) = (3.8 * k, 2.4 * k);
        let Some(path) = line(&[
            base + n0 * w0,
            mid + n1 * w1,
            tip,
            mid - n1 * w1,
            base - n0 * w0,
        ]) else {
            continue;
        };
        fill(pm, &path, color, 1.0);
        if look.species == Species::Deer {
            // Gạc hươu: thêm một nhánh phụ chĩa về phía trước từ giữa gạc.
            let fork = h.f.at(
                h.s.head,
                (base_dir + tip_dir * 0.6 + h.fwd * 0.9).normalize_or(h.up)
                    * (HEAD_R + reach * 0.75),
            );
            if let Some(tine) = line(&[mid, fork]) {
                stroke(pm, &tine, color, 1.0, 2.6 * k);
                stroke(pm, &tine, edge, 0.5, 0.6 * k.sqrt());
            }
        }
        if look.species == Species::Goat {
            // Vài gờ ngang trên sừng dê.
            for t in [0.3f32, 0.6] {
                let c = base.lerp(mid, t * 1.6).lerp(mid.lerp(tip, t), t);
                let w = w0 + (w1 - w0) * t;
                if let Some(g) = line(&[c + n0 * w, c - n0 * w]) {
                    stroke(pm, &g, edge, 0.7, 0.7 * k.sqrt());
                }
            }
        }
        stroke(pm, &path, edge, 1.0, 0.9 * k.sqrt());
    }
    if look.species == Species::Goat {
        draw_beard(pm, h, look);
    }
}

/// Chòm râu dê: giọt nước nhỏ rủ xuống dưới cằm.
fn draw_beard(pm: &mut Pixmap, h: &Head, look: &Appearance) {
    let k = h.f.scale;
    let top = h.spot(0.72, 0.0, -0.68, 1.0);
    if top.vis <= 0.0 {
        return;
    }
    let (up2, side) = h.screen_axes();
    let a = smoothstep(0.0, 0.3, top.vis);
    let tip = top.pos - up2 * (6.5 * k) + side * (0.6 * k);
    let w = 2.4 * k;
    let Some(path) = line(&[
        top.pos + side * w,
        top.pos.lerp(tip, 0.55) + side * (w * 0.8),
        tip,
        top.pos.lerp(tip, 0.55) - side * (w * 0.8),
        top.pos - side * w,
    ]) else {
        return;
    };
    fill(pm, &path, look.palette.cream, a);
    stroke(pm, &path, look.palette.outline, a * 0.8, 0.9 * k.sqrt());
}

/// Gai lưng và cánh non của rồng, vẽ trước lớp thân: thân che phần gốc, chỉ chóp lộ ra.
/// Đôi cánh ong trong suốt trên vai, vỗ thật nhanh: cánh co dãn theo nhịp nên trông như
/// đang rung.
fn draw_bee_wings(pm: &mut Pixmap, s: &Skeleton, look: &Appearance, f: &Frame, time: f32) {
    let k = f.scale;
    let up = V2::new(0.0, -1.0);
    let shoulder =
        f.to_screen(s.spine.lerp(s.chest, 0.5)) + up * ((CHEST_R * look.chubby - 3.0) * k);
    let back = (f.to_screen(s.hips) - f.to_screen(s.chest)).normalize_or(V2::new(-1.0, 0.0));
    let flap = (time * 38.0).sin();
    for (lean, size) in [(0.9f32, 0.85f32), (0.35, 1.0)] {
        let dir = (up + back * lean).normalize_or(up);
        let reach = (13.0 + 2.5 * flap) * size * k;
        let c = shoulder + dir * reach;
        let angle = dir.y.atan2(dir.x);
        if let Some(path) = ellipse(c, reach * 1.02, (5.6 - 1.2 * flap.abs()) * size * k, angle) {
            fill(pm, &path, [236, 246, 255], 0.6);
            stroke(pm, &path, look.palette.outline, 0.55, 0.9 * k.sqrt());
        }
    }
}

/// Áo choàng: buộc ở cổ, phủ qua lưng, mép dưới lượn sóng theo thời gian.
fn draw_cape(pm: &mut Pixmap, s: &Skeleton, look: &Appearance, f: &Frame, time: f32) {
    let k = f.scale;
    let chub = look.chubby;
    let c = look.accessory_color;
    let edge = look.palette.outline;
    let up = V2::new(0.0, -1.0);
    let top = f.to_screen(s.neck.lerp(s.chest, 0.5)) + up * ((CHEST_R * chub * 0.55) * k);
    let hips = f.to_screen(s.hips);
    let along = hips - top;
    let back = along.normalize_or(V2::new(-1.0, 0.0));
    let len = along.length() + 12.0 * k;
    let drop = CHEST_R * chub * 2.1 * k;
    let wave = (time * 7.0).sin();
    let wave2 = (time * 7.0 + 1.7).sin();
    let down = V2::new(0.0, 1.0);
    // Áo xoè sang hai bên thân cho thấy được cả khi nhìn thẳng.
    let side = V2::new(1.0, 0.0);
    let mid = top.lerp(hips, 0.5) + back * (len * 0.25);
    let w0 = CHEST_R * chub * 0.95 * k;
    let w1 = CHEST_R * chub * 1.8 * k + along.x.abs() * 0.5;
    let bottom = mid + down * drop;
    let cape = [
        top - side * w0,
        top + side * w0,
        bottom + side * (w1 + 2.0 * wave * k) + up * (3.0 * k),
        bottom + side * (w1 * 0.45) + down * ((1.5 + 1.5 * wave2) * k),
        bottom + down * ((0.5 - 1.0 * wave) * k),
        bottom - side * (w1 * 0.45) + down * ((1.5 - 1.5 * wave2) * k),
        bottom - side * (w1 - 2.0 * wave * k) + up * (3.0 * k),
    ];
    if let Some(path) = line(&cape) {
        fill(pm, &path, c, 1.0);
        stroke(pm, &path, edge, 1.0, 1.1 * k.sqrt());
    }
    // Nếp gấp sẫm chạy dọc áo.
    let fold = [c[0] as f32 * 0.72, c[1] as f32 * 0.72, c[2] as f32 * 0.72];
    let fold = [fold[0] as u8, fold[1] as u8, fold[2] as u8];
    if let Some(crease) = line(&[
        top + side * (w0 * 0.6),
        bottom + side * (w1 * 0.7 + wave * k) + up * (4.0 * k),
    ]) {
        stroke(pm, &crease, fold, 0.8, 1.2 * k);
    }
}

/// Bờm sư tử: vòng chỏm lông tròn quanh đầu, vẽ sau cùng nên đầu che phần giữa.
fn draw_mane(pm: &mut Pixmap, s: &Skeleton, look: &Appearance, f: &Frame) {
    let k = f.scale;
    let c = f.to_screen(s.head);
    let mane = look.palette.stripe;
    let ring = HEAD_R * 1.08 * k;
    let tufts = 14;
    for i in 0..tufts {
        let a = i as f32 / tufts as f32 * std::f32::consts::TAU;
        let p = c + V2::new(a.cos(), a.sin() * 0.95) * ring;
        let r = (6.2 + 1.2 * ((i * 7) % 3) as f32 * 0.5) * k;
        if let Some(path) = ellipse(p, r, r, 0.0) {
            fill(pm, &path, mane, 1.0);
            stroke(pm, &path, look.palette.outline, 1.0, 1.0 * k.sqrt());
        }
    }
    // Lấp kín giữa vòng cho khỏi lộ khe.
    if let Some(core) = ellipse(c, ring, ring * 0.95, 0.0) {
        fill(pm, &core, mane, 1.0);
    }
}

/// Vòng gai của nhím trên màn hình: tâm, nửa trục dọc thân, nửa trục ngang, góc xoay và
/// dấu của phía lưng. Khi cuộn tròn hông dồn về ngực nên vòng gần tròn.
struct QuillRing {
    center: V2,
    half: f32,
    ry: f32,
    rot: f32,
    back: f32,
}

impl QuillRing {
    fn new(s: &Skeleton, look: &Appearance, f: &Frame) -> Self {
        let k = f.scale;
        let (hips, chest) = (f.to_screen(s.hips), f.to_screen(s.chest));
        let head = f.to_screen(s.head);
        let body_r = CHEST_R * look.chubby * k;
        let nape = chest.lerp(head, 0.45);
        let axis = nape - hips;
        let rot = axis.y.atan2(axis.x);
        // Trục y của elip quay ra màn hình thành (-sin, cos): phía lưng (y màn hình âm)
        // ngược dấu với cos.
        let back = if rot.cos() > 0.0 { -1.0 } else { 1.0 };
        Self {
            center: hips.lerp(nape, 0.45) + V2::new(0.0, -0.25 * body_r),
            half: axis.length() * 0.5 + body_r * 0.85,
            ry: body_r * 1.05,
            rot,
            back,
        }
    }

    /// Điểm trên vòng ở góc `a` (0..π là nửa phía lưng), phóng theo `grow`.
    fn at(&self, a: f32, grow: f32) -> V2 {
        let a = a * self.back;
        let (x, y) = (a.cos() * self.half * grow, a.sin() * self.ry * grow);
        let (c, s) = (self.rot.cos(), self.rot.sin());
        self.center + V2::new(x * c - y * s, x * s + y * c)
    }
}

/// Gai xoè ra sau thân: chân gai bị thân che, chóp ló ra thành viền xù.
fn draw_quills(pm: &mut Pixmap, s: &Skeleton, look: &Appearance, f: &Frame) {
    let k = f.scale;
    let pal = &look.palette;
    let ring = QuillRing::new(s, look, f);
    let n = 15;
    for (layer, shift) in [(1.42_f32, 0.0), (1.28, 0.5)] {
        let color = if shift == 0.0 {
            pal.stripe
        } else {
            darken(pal.stripe, 0.85)
        };
        for i in 0..n {
            let t = (i as f32 + shift) / n as f32;
            let a = (-0.06 + 1.12 * t) * std::f32::consts::PI;
            let wobble = 1.0 + 0.07 * (((i * 5) % 3) as f32 - 1.0);
            let tri = [
                ring.at(a - 0.11, 0.8),
                ring.at(a, layer * wobble),
                ring.at(a + 0.11, 0.8),
            ];
            if let Some(path) = line(&tri) {
                fill(pm, &path, color, 1.0);
                stroke(pm, &path, pal.outline, 0.9, 0.9 * k.sqrt());
            }
        }
    }
}

/// Nhím cuộn tròn: phủ một quả bóng gai lên cả khối, hiện dần theo mức cuộn `curl`.
pub(super) fn draw_curled_ball(
    pm: &mut Pixmap,
    s: &Skeleton,
    look: &Appearance,
    f: &Frame,
    curl: f32,
) {
    if look.species != Species::Hedgehog {
        return;
    }
    let a = smoothstep(0.45, 0.9, curl);
    if a <= 0.0 {
        return;
    }
    let k = f.scale;
    let pal = &look.palette;
    let pts3 = [s.hips, s.chest, s.head];
    let center = pts3
        .iter()
        .map(|&p| f.to_screen(p))
        .fold(V2::new(0.0, 0.0), |acc, p| acc + p * (1.0 / 3.0));
    let far = pts3
        .iter()
        .map(|&p| (f.to_screen(p) - center).length())
        .fold(0.0_f32, f32::max);
    let r = far + CHEST_R * look.chubby * k * 0.95;
    let teeth = 26;
    let pts: Vec<V2> = (0..teeth * 2)
        .map(|i| {
            let t = i as f32 / (teeth * 2) as f32 * std::f32::consts::TAU;
            let rr = if i % 2 == 0 { r } else { r * 1.13 };
            center + V2::new(t.cos() * rr, t.sin() * rr * 0.92)
        })
        .collect();
    if let Some(path) = line(&pts) {
        fill(pm, &path, darken(pal.stripe, 0.92), a);
        stroke(pm, &path, pal.outline, 0.9 * a, 0.9 * k.sqrt());
    }
    for i in 0..14 {
        let t = (i as f32 + 0.3) / 14.0 * std::f32::consts::TAU;
        let d = V2::new(t.cos(), t.sin() * 0.92);
        let depth = 0.45 + 0.25 * ((i * 7 % 3) as f32 / 2.0);
        if let Some(path) = line(&[center + d * (r * depth), center + d * (r * (depth + 0.3))]) {
            stroke(pm, &path, pal.cream, 0.55 * a, 1.1 * k);
        }
    }
}

/// Áo gai phủ nửa trên lưng, vẽ ngay sau lớp thân nên đầu vẫn đè lên. Mép trên lởm chởm
/// răng cưa, thêm vài nét gai sáng cho ra chất gai.
pub(super) fn draw_quill_coat(pm: &mut Pixmap, s: &Skeleton, look: &Appearance, f: &Frame) {
    if look.species != Species::Hedgehog {
        return;
    }
    let k = f.scale;
    let pal = &look.palette;
    let ring = QuillRing::new(s, look, f);
    let pi = std::f32::consts::PI;
    let teeth = 22;
    let mut pts = Vec::with_capacity(teeth * 2 + 2);
    for i in 0..=teeth * 2 {
        let t = i as f32 / (teeth * 2) as f32;
        let a = (-0.1 + 1.2 * t) * pi;
        let r = if i % 2 == 0 { 0.9 } else { 1.04 };
        pts.push(ring.at(a, r));
    }
    // Mép dưới: đường cong êm vắt qua hông, để bụng và chân giữ màu lông.
    for i in (1..8).rev() {
        let t = i as f32 / 8.0;
        let a = (-0.1 + 1.2 * t) * pi;
        pts.push(ring.at(a, 0.9).lerp(ring.center, 0.62));
    }
    if let Some(path) = line(&pts) {
        fill(pm, &path, darken(pal.stripe, 0.92), 1.0);
        stroke(pm, &path, pal.outline, 0.85, 0.9 * k.sqrt());
    }
    // Nét gai sáng chĩa ra ngoài.
    for i in 0..12 {
        let t = (i as f32 + 0.5) / 12.0;
        let a = (0.02 + 0.96 * t) * pi;
        let depth = 0.55 + 0.22 * ((i * 7 % 3) as f32 / 2.0);
        if let Some(path) = line(&[ring.at(a, depth), ring.at(a + 0.05, depth + 0.24)]) {
            stroke(pm, &path, pal.cream, 0.55, 1.1 * k);
        }
    }
}

pub fn draw_back(pm: &mut Pixmap, s: &Skeleton, look: &Appearance, f: &Frame, time: f32) {
    if look.species == Species::Lion {
        draw_mane(pm, s, look, f);
    }
    if look.species == Species::Hedgehog {
        draw_quills(pm, s, look, f);
    }
    if look.accessory == crate::Accessory::Cape {
        draw_cape(pm, s, look, f, time);
    }
    if look.species == Species::Bee {
        draw_bee_wings(pm, s, look, f, time);
        return;
    }
    if look.species != Species::Dragon {
        return;
    }
    let k = f.scale;
    let pal = &look.palette;
    let chub = look.chubby;
    let up = V2::new(0.0, -1.0);
    let edge = pal.outline;
    // Cánh non ở vai: hai mép cong, mép dưới lượn sóng.
    let shoulder = f.to_screen(s.spine.lerp(s.chest, 0.6)) + up * ((CHEST_R * chub - 2.0) * k);
    let back = (f.to_screen(s.hips) - f.to_screen(s.chest)).normalize_or(V2::new(-1.0, 0.0));
    let wing = [
        shoulder + back * (3.0 * k),
        shoulder + up * (16.0 * k) + back * (5.0 * k),
        shoulder + up * (13.0 * k) + back * (17.0 * k),
        shoulder + up * (6.0 * k) + back * (13.0 * k),
        shoulder + up * (4.0 * k) + back * (18.0 * k),
        shoulder + back * (12.0 * k),
    ];
    if let Some(path) = line(&wing) {
        fill(pm, &path, pal.cream, 1.0);
        stroke(pm, &path, edge, 1.0, 1.1 * k.sqrt());
    }
    if let Some(bone) = line(&[wing[0], wing[1], wing[2]]) {
        stroke(pm, &bone, pal.stripe, 1.0, 1.6 * k);
    }
    // Ba gai dọc sống lưng từ hông tới lưng.
    let points: [(Vec3, f32); 4] = [
        (s.hips.lerp(s.spine, 0.2), HIPS_R),
        (s.hips.lerp(s.spine, 0.75), 12.9),
        (s.spine.lerp(s.chest, 0.3), 12.8),
        (s.spine.lerp(s.chest, 0.85), CHEST_R),
    ];
    for (p, r) in points {
        let base = f.to_screen(p) + up * ((r * chub - 3.0) * k);
        let tip = base + up * (7.0 * k) + back * (1.6 * k);
        if let Some(path) = line(&[base + back * (3.0 * k), tip, base - back * (3.0 * k)]) {
            fill(pm, &path, pal.stripe, 1.0);
            stroke(pm, &path, edge, 1.0, 1.0 * k.sqrt());
        }
    }
}
