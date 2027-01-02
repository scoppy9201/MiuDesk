//! Phụ kiện đội trên đầu và đeo trên mặt: mũ Noel, kính tròn, vòng hoa, nơ tai.

use super::face::{Head, ellipse, fill, line, stroke};
use super::geom::{V2, smoothstep};
use super::shapes::HEAD_R;
use crate::{Accessory, Appearance, Rgb};
use miu_core::Vec3;
use tiny_skia::{PathBuilder, Pixmap};

const WHITE: Rgb = [252, 250, 246];
const LEAF: Rgb = [110, 172, 90];

fn darken(c: Rgb, k: f32) -> Rgb {
    [
        (c[0] as f32 * k) as u8,
        (c[1] as f32 * k) as u8,
        (c[2] as f32 * k) as u8,
    ]
}

fn lighten(c: Rgb, k: f32) -> Rgb {
    [
        (c[0] as f32 + (255.0 - c[0] as f32) * k) as u8,
        (c[1] as f32 + (255.0 - c[1] as f32) * k) as u8,
        (c[2] as f32 + (255.0 - c[2] as f32) * k) as u8,
    ]
}

/// Vẽ phụ kiện mới; trả `false` nếu phụ kiện không thuộc nhóm này.
pub(super) fn draw(pm: &mut Pixmap, h: &Head, look: &Appearance, roll: f32) -> bool {
    match look.accessory {
        Accessory::SantaHat => santa_hat(pm, h, look.accessory_color, roll),
        Accessory::Glasses => glasses(pm, h, look, roll),
        Accessory::FlowerCrown => flower_crown(pm, h, look.accessory_color),
        Accessory::EarBow => ear_bow(pm, h, look.accessory_color),
        Accessory::Mask => mask(pm, h, look),
        _ => return false,
    }
    true
}

/// Hướng "ra sau đầu" trên màn hình, để chóp mũ ngả về phía đuôi.
fn backward(h: &Head) -> V2 {
    let o = h.f.at(h.s.head, Vec3::ZERO);
    let b = h.f.at(h.s.head, h.fwd * -1.0) - o;
    if b.length() < 0.05 {
        V2::new(0.0, 0.0)
    } else {
        b.normalize_or(V2::new(0.0, 0.0)) * b.length().min(1.0)
    }
}

/// Mũ Noel: chóp đỏ cong ra sau, vành lông trắng dày, quả bông ở đỉnh.
fn santa_hat(pm: &mut Pixmap, h: &Head, color: Rgb, roll: f32) {
    let k = h.f.scale;
    let (up2, side) = h.screen_axes();
    let back = backward(h);
    let base = h.f.at(
        h.s.head,
        (h.up + h.fwd * 0.12).normalize_or(h.up) * (HEAD_R - 4.5),
    );
    let w = HEAD_R * 0.82 * k;
    let tip = base + up2 * (15.0 * k) + back * (11.0 * k) - side * (back.x.signum() * 1.0 * k);
    let bend = base + up2 * (14.0 * k) + back * (2.0 * k);
    let mut pb = PathBuilder::new();
    let l = base - side * w;
    let r = base + side * w;
    pb.move_to(l.x, l.y);
    let cl = l.lerp(bend, 0.55) - side * (2.0 * k);
    pb.quad_to(cl.x, cl.y, tip.x, tip.y);
    let cr = r.lerp(bend, 0.6) + side * (1.0 * k) + back * (3.0 * k);
    pb.quad_to(cr.x, cr.y, r.x, r.y);
    pb.close();
    let edge = darken(color, 0.55);
    if let Some(cone) = pb.finish() {
        fill(pm, &cone, color, 1.0);
        stroke(pm, &cone, edge, 1.0, 1.0 * k.sqrt());
    }
    // Vành lông: hình elip dẹt, hơi cong theo đầu.
    if let Some(band) = ellipse(base, w * 1.08, 3.6 * k, roll) {
        fill(pm, &band, WHITE, 1.0);
        stroke(pm, &band, [170, 164, 160], 1.0, 0.9 * k.sqrt());
    }
    if let Some(pom) = ellipse(tip, 3.4 * k, 3.4 * k, 0.0) {
        fill(pm, &pom, WHITE, 1.0);
        stroke(pm, &pom, [170, 164, 160], 1.0, 0.9 * k.sqrt());
    }
}

/// Kính tròn gọng mảnh, tròng hơi ánh sáng, cầu kính nối hai mắt.
fn glasses(pm: &mut Pixmap, h: &Head, look: &Appearance, roll: f32) {
    let k = h.f.scale;
    let frame = darken(look.accessory_color, 0.8);
    let mut centers = Vec::new();
    for side in [1.0, -1.0] {
        let e = h.spot(0.82, side * 0.44, 0.04, 0.6);
        if e.vis <= 0.05 {
            continue;
        }
        let a = smoothstep(0.05, 0.3, e.vis);
        let r = HEAD_R * 0.38 * look.eye_size.max(0.9) * k;
        if let Some(lens) = ellipse(e.pos, r * (0.4 + 0.6 * e.vis), r, roll) {
            fill(pm, &lens, WHITE, 0.18 * a);
            stroke(pm, &lens, frame, a, 1.5 * k.sqrt());
        }
        // Vệt sáng chéo trên tròng.
        let (up2, side_v) = h.screen_axes();
        let g0 = e.pos + up2 * (r * 0.55) - side_v * (r * 0.1);
        let g1 = e.pos + up2 * (r * 0.15) - side_v * (r * 0.5 * e.vis);
        if let Some(glint) = line(&[g0, g1]) {
            stroke(pm, &glint, WHITE, 0.55 * a, 1.1 * k.sqrt());
        }
        centers.push((e.pos, r * (0.4 + 0.6 * e.vis)));
    }
    if let [(a, ra), (b, rb)] = centers[..] {
        let d = (b - a).normalize_or(V2::new(1.0, 0.0));
        if let Some(bridge) = line(&[a + d * ra, b - d * rb]) {
            stroke(pm, &bridge, frame, 1.0, 1.3 * k.sqrt());
        }
    }
}

/// Tâm và bán kính ngang của hai lỗ mắt đang nhìn thấy, kèm độ rõ.
fn mask_holes(h: &Head, look: &Appearance) -> Vec<(V2, f32, f32)> {
    let k = h.f.scale;
    let mut holes = Vec::new();
    for side in [1.0, -1.0] {
        let e = h.spot(0.82, side * 0.44, 0.04, 0.6);
        if e.vis <= 0.05 {
            continue;
        }
        let r = HEAD_R * 0.36 * look.eye_size.max(0.9) * k;
        holes.push((e.pos, r * (0.4 + 0.6 * e.vis), smoothstep(0.05, 0.3, e.vis)));
    }
    holes
}

/// Dải vải mặt nạ vắt ngang hai mắt, vẽ trước lớp mắt để mắt lộ qua lỗ khoét.
pub(super) fn mask_band(pm: &mut Pixmap, h: &Head, look: &Appearance, roll: f32) {
    let k = h.f.scale;
    let c = look.accessory_color;
    let edge = darken(c, 0.55);
    let holes = mask_holes(h, look);
    let (up2, side_v) = h.screen_axes();
    let pts: Vec<V2> = match holes[..] {
        [(p, rp, _), (q, rq, _)] => {
            let d = (q - p).normalize_or(side_v);
            vec![p - d * (rp * 1.25), q + d * (rq * 1.25)]
        }
        [(p, rp, _)] => vec![p - side_v * (rp * 1.6), p + side_v * (rp * 1.6)],
        _ => return,
    };
    let a = holes.iter().map(|x| x.2).fold(0.0f32, f32::max);
    let r = HEAD_R * 0.36 * look.eye_size.max(0.9) * k;
    if let Some(band) = line(&pts) {
        stroke(pm, &band, edge, a, r * 1.85 + 1.2 * k);
        stroke(pm, &band, c, a, r * 1.85);
        // Vệt sáng mảnh ở mép trên cho vải có khối.
        let shine: Vec<V2> = pts.iter().map(|&p| p + up2 * (r * 0.7)).collect();
        if let Some(sh) = line(&shine) {
            stroke(pm, &sh, lighten(c, 0.35), 0.7 * a, 0.9 * k);
        }
    }
    for (p, rx, a) in holes {
        if let Some(hole) = ellipse(p, rx * 1.12, r * 1.05, roll) {
            stroke(pm, &hole, edge, a, 1.1 * k.sqrt());
        }
    }
}

/// Hai dải buộc mặt nạ bay về phía sau đầu.
fn mask(pm: &mut Pixmap, h: &Head, look: &Appearance) {
    let k = h.f.scale;
    let c = look.accessory_color;
    let edge = darken(c, 0.55);
    let back = backward(h);
    if back.length() <= 0.2 {
        return;
    }
    let o = h.f.at(h.s.head, Vec3::ZERO);
    let Some(&(p, rx, a)) = mask_holes(h, look)
        .iter()
        .max_by(|x, y| (x.0 - o).dot(back).total_cmp(&(y.0 - o).dot(back)))
    else {
        return;
    };
    let (up2, _) = h.screen_axes();
    let knot = p + back * (rx * 1.6 + 1.0 * k);
    for (lift, len) in [(1.8f32, 8.0f32), (-1.4, 6.5)] {
        let tip = knot + back * (len * k) + up2 * (lift * k);
        if let Some(tie) = line(&[knot, tip]) {
            stroke(pm, &tie, edge, a, 3.2 * k);
            stroke(pm, &tie, c, a, 2.2 * k);
        }
    }
}

/// Vòng hoa: dải lá xanh vắt qua đỉnh đầu, xen kẽ hoa màu phụ kiện và hoa trắng.
fn flower_crown(pm: &mut Pixmap, h: &Head, color: Rgb) {
    let k = h.f.scale;
    let n = 7;
    let spots: Vec<_> = (0..n)
        .map(|i| {
            let t = i as f32 / (n - 1) as f32 * 2.0 - 1.0;
            let dir = h.up * (1.0 - 0.35 * t * t) + h.left * (0.78 * t) + h.fwd * 0.18;
            let d = dir.normalize_or(h.up);
            (h.f.at(h.s.head, d * (HEAD_R + 0.5)), d.dot(h.viewer), i)
        })
        .collect();
    let vine: Vec<V2> = spots.iter().map(|s| s.0).collect();
    if let Some(path) = line(&vine) {
        stroke(pm, &path, darken(LEAF, 0.7), 1.0, 2.6 * k);
        stroke(pm, &path, LEAF, 1.0, 1.6 * k);
    }
    // Hoa phía xa vẽ trước, nhỏ và nhạt hơn một chút.
    let mut order = spots.clone();
    order.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (p, vis, i) in order {
        let size = (1.6 + 0.5 * vis.max(0.0)) * k;
        let c = if i % 2 == 0 { color } else { WHITE };
        for j in 0..5 {
            let a = j as f32 * std::f32::consts::TAU / 5.0 + i as f32;
            let q = p + V2::new(a.cos(), a.sin()) * (size * 1.1);
            if let Some(petal) = ellipse(q, size, size, 0.0) {
                fill(pm, &petal, c, 1.0);
                stroke(pm, &petal, darken(c, 0.6), 0.7, 0.6 * k.sqrt());
            }
        }
        if let Some(mid) = ellipse(p, size * 0.7, size * 0.7, 0.0) {
            fill(pm, &mid, [250, 206, 86], 1.0);
        }
    }
}

/// Nơ tai: nơ to buộc trên tai gần người xem, hai dải ruy băng buông xuống.
fn ear_bow(pm: &mut Pixmap, h: &Head, color: Rgb) {
    let k = h.f.scale;
    let side = if h.left.dot(h.viewer) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let dir = (h.fwd * 0.05 + h.left * (0.5 * side) + h.up * 0.86).normalize_or(h.up);
    let p = h.f.at(h.s.head, dir * (HEAD_R + 2.0));
    let edge = darken(color, 0.55);
    let light = lighten(color, 0.35);
    for dx in [-1.0f32, 1.0] {
        let tail = line(&[
            p + V2::new(0.6 * dx, 0.5) * k,
            p + V2::new(3.2 * dx, 8.5) * k,
            p + V2::new(1.6 * dx, 7.8) * k,
            p + V2::new(0.9 * dx, 9.0) * k,
            p + V2::new(-0.2 * dx, 1.0) * k,
        ]);
        if let Some(path) = tail {
            fill(pm, &path, color, 1.0);
            stroke(pm, &path, edge, 1.0, 0.8 * k.sqrt());
        }
    }
    for dx in [-1.0f32, 1.0] {
        let mut pb = PathBuilder::new();
        pb.move_to(p.x, p.y);
        let a = p + V2::new(7.0 * dx, -5.5) * k;
        let b = p + V2::new(7.5 * dx, 4.0) * k;
        pb.quad_to(
            a.x,
            a.y - 1.5 * k,
            (a.x + b.x) * 0.5 + 1.5 * dx * k,
            (a.y + b.y) * 0.5,
        );
        pb.quad_to(b.x, b.y + 1.0 * k, p.x, p.y);
        pb.close();
        if let Some(loop_) = pb.finish() {
            fill(pm, &loop_, color, 1.0);
            stroke(pm, &loop_, edge, 1.0, 0.9 * k.sqrt());
        }
        if let Some(fold) = line(&[
            p + V2::new(1.5 * dx, -0.6) * k,
            p + V2::new(4.5 * dx, -2.2) * k,
        ]) {
            stroke(pm, &fold, light, 0.9, 0.9 * k.sqrt());
        }
    }
    if let Some(knot) = ellipse(p, 2.0 * k, 2.2 * k, 0.0) {
        fill(pm, &knot, color, 1.0);
        stroke(pm, &knot, edge, 1.0, 0.9 * k.sqrt());
    }
}
