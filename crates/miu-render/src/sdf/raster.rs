//! Tô từng điểm ảnh của một lớp: khử răng cưa theo khoảng cách, viền, đường gấp,
//! đổ sáng theo hình khối và hoa văn lông.

use super::geom::{V2, cone_normal, round_cone, smin, smoothstep};
use super::shapes::{Layer, Part, Prim};
use crate::{Appearance, Pattern, Rgb, Species};

/// Ô vuông dùng để lọc trước các khối ở gần, pixel.
const TILE: usize = 8;
/// Hướng ánh sáng: từ trên, hơi chếch trái, chiếu vào màn hình.
const LIGHT: [f32; 3] = [-0.36, -0.78, 0.52];

/// Thông tin chung cho việc tô màu một khung hình.
pub struct Surface<'a> {
    pub look: &'a Appearance,
    pub spine: [V2; 4],
    pub scale: f32,
    /// Mặt quay về người xem bao nhiêu, -1..1 (để hiện lòng tai).
    pub facing: f32,
    /// Mức nằm ngửa, 0..1: bụng quay lên trên màn hình.
    pub belly_up: f32,
}

/// Ảnh đích ở dạng RGBA đã nhân trước alpha.
pub struct Canvas<'a> {
    pub data: &'a mut [u8],
    pub width: usize,
    pub height: usize,
}

impl Canvas<'_> {
    /// Chồng một điểm màu (chưa nhân alpha) lên ảnh.
    fn over(&mut self, x: usize, y: usize, rgb: [f32; 3], a: f32) {
        if a <= 0.0 {
            return;
        }
        let i = (y * self.width + x) * 4;
        let px = &mut self.data[i..i + 4];
        let keep = 1.0 - a;
        for c in 0..3 {
            let v = rgb[c] * a + px[c] as f32 * keep;
            px[c] = v.round().clamp(0.0, 255.0) as u8;
        }
        px[3] = (a * 255.0 + px[3] as f32 * keep).round().clamp(0.0, 255.0) as u8;
    }
}

/// Mõm hồng của bê.
const COW_MUZZLE: Rgb = [242, 188, 188];
fn rgb(c: Rgb) -> [f32; 3] {
    [c[0] as f32, c[1] as f32, c[2] as f32]
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn fract(x: f32) -> f32 {
    x - x.floor()
}

/// Vằn: 1 ở giữa vằn, 0 ở ngoài, mép mềm.
fn stripe(phase: f32, width: f32) -> f32 {
    let d = (fract(phase) - 0.5).abs();
    1.0 - smoothstep(width - 0.05, width + 0.05, d)
}

/// Bóng đổ hình elip mềm trên mặt đất.
pub fn shadow(canvas: &mut Canvas, center: V2, rx: f32, ry: f32, alpha: f32) {
    if rx <= 0.5 || ry <= 0.5 || alpha <= 0.0 {
        return;
    }
    let x0 = (center.x - rx).floor().max(0.0) as usize;
    let x1 = ((center.x + rx).ceil() as usize).min(canvas.width);
    let y0 = (center.y - ry).floor().max(0.0) as usize;
    let y1 = ((center.y + ry).ceil() as usize).min(canvas.height);
    let tint = [70.0, 46.0, 34.0];
    for y in y0..y1 {
        for x in x0..x1 {
            let dx = (x as f32 + 0.5 - center.x) / rx;
            let dy = (y as f32 + 0.5 - center.y) / ry;
            let r = (dx * dx + dy * dy).sqrt();
            let a = alpha * (1.0 - smoothstep(0.35, 1.0, r));
            canvas.over(x, y, tint, a);
        }
    }
}

/// Khoảng cách và cách tô tại một điểm.
struct Sample {
    d: f32,
    normal: V2,
    /// Khối gần nhất, để chọn màu.
    best: usize,
    best_t: f32,
    /// Khoảng cách tới từng nhóm (0 là khối chính).
    groups: [f32; 5],
}

/// `None` khi điểm chắc chắn nằm ngoài hình: mỗi lần hoà mềm chỉ kéo khoảng cách xuống
/// tối đa `k/4`, nên khối gần nhất còn cách xa hơn tổng mức đó thì không phủ điểm nào.
fn sample(layer: &Layer, active: &[usize], p: V2) -> Option<Sample> {
    let mut groups = [f32::INFINITY; 5];
    let mut best = (f32::INFINITY, 0, 0.0);
    let mut n = V2::default();
    let mut dists = [0.0_f32; 32];
    let mut ts = [0.0_f32; 32];
    for (slot, &i) in active.iter().enumerate().take(32) {
        let pr = &layer.prims[i];
        let (d, t) = round_cone(p, pr.a, pr.b, pr.ra, pr.rb);
        dists[slot] = d;
        ts[slot] = t;
        let g = pr.group as usize;
        groups[g] = if groups[g].is_infinite() {
            d
        } else {
            smin(groups[g], d, layer.blend).0
        };
        if d < best.0 {
            best = (d, i, t);
        }
    }
    if best.0 - active.len() as f32 * layer.blend * 0.25 > 0.5 {
        return None;
    }
    // Pháp tuyến hoà theo các khối ở gần, để chỗ nối không lộ gờ sáng tối.
    let k = layer.blend.max(1.0);
    for (slot, &i) in active.iter().enumerate().take(32) {
        let w = (k - (dists[slot] - best.0)).max(0.0);
        if w > 0.0 {
            let pr = &layer.prims[i];
            n = n + cone_normal(p, pr.a, pr.b, ts[slot]) * (w * w);
        }
    }
    let mut d = groups[0];
    for &g in &groups[1..] {
        if g.is_finite() {
            d = if d.is_finite() {
                smin(d, g, layer.blend * 0.5).0
            } else {
                g
            };
        }
    }
    Some(Sample {
        d,
        normal: n.normalize_or(V2::new(0.0, -1.0)),
        best: best.1,
        best_t: best.2,
        groups,
    })
}

/// Màu lông gốc tại một điểm, trước khi đổ sáng.
fn base_color(pr: &Prim, t: f32, p: V2, s: &Surface) -> [f32; 3] {
    let look = s.look;
    let pal = &look.palette;
    let fur = rgb(pal.fur);
    let cream = rgb(pal.cream);
    let stripe_c = rgb(pal.stripe);
    match pr.part {
        Part::Body { u0, u1 } => {
            let u = u0 + (u1 - u0) * t;
            let seg = ((u0 * 3.0).round() as usize).min(2);
            let (a, b) = (s.spine[seg], s.spine[seg + 1]);
            let axis = (b - a).normalize_or(V2::new(1.0, 0.0));
            let mut up = V2::new(axis.y, -axis.x);
            if up.y > 0.0 {
                up = up * -1.0;
            }
            let r = pr.ra + (pr.rb - pr.ra) * t;
            let v = (p - a.lerp(b, t)).dot(up) / r.max(1.0);
            // Nằm ngửa thì bụng ở phía trên màn hình.
            let v = v * (1.0 - 2.0 * smoothstep(0.35, 0.75, s.belly_up));
            body_color(u, v, s, fur, cream, stripe_c)
        }
        Part::Head => {
            if look.pattern == Pattern::Calico
                && let Some(patch) = look.patches.get(1)
            {
                let q = (p - pr.a) * (1.0 / pr.ra.max(1.0));
                let d = ((q.x - patch.x * 0.6).powi(2) + (q.y - patch.y * 0.6 + 0.3).powi(2))
                    .sqrt()
                    - patch.size * 0.8;
                return mix(fur, rgb(patch.color), 1.0 - smoothstep(-0.04, 0.04, d));
            }
            fur
        }
        Part::Cheek => fur,
        Part::Snout => match look.pattern {
            Pattern::Points if look.species == Species::Cat => rgb(look.ear_color),
            _ if look.species == Species::Cow => rgb(COW_MUZZLE),
            // Vòi voi cùng màu da, không có mảng mõm sáng.
            _ if look.species == Species::Elephant => fur,
            _ => cream,
        },
        Part::Ear => {
            let ear = rgb(look.ear_color);
            // Tai cụp của cún rủ xuống, không thấy lòng tai.
            if s.facing <= 0.05
                || matches!(
                    look.species,
                    Species::Puppy
                        | Species::Goat
                        | Species::Dragon
                        | Species::Cow
                        | Species::Deer
                        | Species::Bee
                )
            {
                return ear;
            }
            let (d, _) = round_cone(
                p,
                pr.a.lerp(pr.b, 0.15),
                pr.a.lerp(pr.b, 0.8),
                pr.ra * 0.5,
                pr.rb * 0.6,
            );
            let inside = 1.0 - smoothstep(-0.6, 0.6, d);
            mix(
                ear,
                rgb(pal.inner_ear),
                inside * smoothstep(0.05, 0.5, s.facing),
            )
        }
        Part::Thigh => match look.pattern {
            Pattern::Points => mix(fur, rgb(look.paw_color), t * 0.6),
            _ => fur,
        },
        Part::Shin => match look.pattern {
            Pattern::Points => rgb(look.paw_color),
            Pattern::Tuxedo => mix(fur, rgb(look.paw_color), smoothstep(0.45, 0.6, t)),
            Pattern::Tabby => mix(fur, stripe_c, stripe(t * 2.2 + 0.2, 0.14) * 0.8),
            _ => fur,
        },
        Part::Paw => rgb(look.paw_color),
        Part::Tail { k0, k1 } => {
            let k = k0 + (k1 - k0) * t;
            let tail = rgb(look.tail_color);
            if look.species == Species::Fox {
                return mix(tail, cream, smoothstep(0.7, 0.78, k));
            }
            if matches!(look.species, Species::Raccoon | Species::RedPanda) {
                // Đuôi khoanh vằn rõ, chóp sẫm.
                let ring = stripe(k * 4.5, 0.2).max(smoothstep(0.88, 0.92, k));
                return mix(tail, stripe_c, ring);
            }
            match look.pattern {
                Pattern::Tabby => {
                    let ring = stripe(k * 5.5, 0.16).max(smoothstep(0.86, 0.9, k));
                    mix(tail, stripe_c, ring)
                }
                Pattern::Calico => match look.patches.first() {
                    Some(patch) => mix(
                        tail,
                        rgb(patch.color),
                        smoothstep(0.3, 0.36, k) * (1.0 - smoothstep(0.78, 0.84, k)),
                    ),
                    None => tail,
                },
                _ => tail,
            }
        }
    }
}

/// Màu thân theo toạ độ dọc sống lưng `u` (0 hông, 1 cổ) và ngang `v` (1 lưng, -1 bụng).
fn body_color(
    u: f32,
    v: f32,
    s: &Surface,
    fur: [f32; 3],
    cream: [f32; 3],
    sc: [f32; 3],
) -> [f32; 3] {
    let look = s.look;
    match look.pattern {
        Pattern::Tabby => {
            let belly = 1.0 - smoothstep(-0.6, -0.4, v);
            // Vằn đậm, bản rộng, chạy vòng từ sống lưng xuống sườn.
            let dorsal = smoothstep(-0.45, -0.05, v);
            let stripes = stripe(u * 6.0 + v * 0.45, 0.21) * dorsal;
            mix(mix(fur, sc, stripes), cream, belly)
        }
        Pattern::Solid => mix(fur, cream, (1.0 - smoothstep(-0.75, -0.55, v)) * 0.5),
        Pattern::Tuxedo => {
            let belly = 1.0 - smoothstep(-0.3, -0.1, v);
            let bib = smoothstep(0.62, 0.72, u) * (1.0 - smoothstep(0.25, 0.45, v));
            mix(fur, cream, belly.max(bib))
        }
        Pattern::Calico => {
            let (x, y) = (u * 2.0 - 1.0, -v);
            let mut c = fur;
            for (i, patch) in look.patches.iter().enumerate() {
                if i == 1 {
                    continue;
                }
                let d = ((x - patch.x) * 1.2).hypot(y - patch.y) - patch.size
                    + 0.06 * (x * 7.0 + y * 3.0 + i as f32).sin();
                c = mix(c, rgb(patch.color), 1.0 - smoothstep(-0.03, 0.03, d));
            }
            c
        }
        Pattern::Points => fur,
    }
}

fn shade(base: [f32; 3], normal: V2, inside: f32, light: f32) -> [f32; 3] {
    // Bề mặt như một khối phồng: ở mép pháp tuyến nằm ngang, vào trong thì hướng ra màn hình.
    let nz = (inside * (2.0 - inside)).sqrt();
    let side = (1.0 - nz * nz).max(0.0).sqrt();
    let n = [normal.x * side, normal.y * side, nz];
    let l = LIGHT;
    let len = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
    let diffuse = ((n[0] * l[0] + n[1] * l[1] + n[2] * l[2]) / len).max(0.0);
    // Khối mềm như đồ chơi nhựa dẻo: chuyển sắc mượt, mép khuất tối dần (bóng tiếp xúc),
    // thêm vệt sáng bóng phía trên và ánh hắt nhẹ ở mép dưới để khối tách khỏi nền.
    let wrap = ((diffuse + 0.35) / 1.35).clamp(0.0, 1.0);
    let occl = 0.82 + 0.18 * smoothstep(0.0, 0.55, inside);
    let k = (0.70 + 0.36 * wrap) * occl * light;
    let h = [l[0] / len, l[1] / len, l[2] / len + 1.0];
    let hl = (h[0] * h[0] + h[1] * h[1] + h[2] * h[2]).sqrt();
    let spec = ((n[0] * h[0] + n[1] * h[1] + n[2] * h[2]) / hl)
        .max(0.0)
        .powf(28.0)
        * 0.32;
    let rim = smoothstep(0.55, 0.95, side) * smoothstep(0.1, 0.6, normal.y) * 0.10;
    let lift = (spec + rim) * light;
    [
        base[0] * k + (255.0 - base[0] * k) * lift,
        base[1] * k + (255.0 - base[1] * k) * lift,
        base[2] * k + (255.0 - base[2] * k) * lift,
    ]
}

/// Viền sticker: dải trắng dày quanh cả hình bóng nhân vật, ngoài cùng là quầng màu
/// lông nhạt mờ dần. Tính khoảng cách nhỏ nhất qua mọi lớp để chỗ các lớp chồng nhau
/// không bị đậm lên.
pub fn sticker(canvas: &mut Canvas, layers: &[Layer], surf: &Surface) {
    let edge = surf.look.edge;
    if edge <= 0.01 {
        return;
    }
    let grow = 5.0 * surf.scale * edge;
    let soft = 3.0 * surf.scale * edge.sqrt();
    let pad = grow + soft;
    let mut area: Option<(usize, usize, usize, usize)> = None;
    for layer in layers {
        if let Some((a, b, c, d)) = bounds_padded(layer, canvas.width, canvas.height, pad) {
            area = Some(match area {
                None => (a, b, c, d),
                Some((x0, y0, x1, y1)) => (x0.min(a), y0.min(b), x1.max(c), y1.max(d)),
            });
        }
    }
    let Some((x0, y0, x1, y1)) = area else {
        return;
    };
    let paper = rgb(surf.look.edge_color);
    // Quầng ngoài theo màu viền pha nhạt: lông trắng vẫn có mép ấm tách khỏi nền sáng.
    let fur = rgb(surf.look.palette.fur);
    let ink = rgb(surf.look.palette.outline);
    let glow = mix(mix(paper, fur, 0.3), ink, 0.35);
    let reach = (TILE as f32) * std::f32::consts::FRAC_1_SQRT_2 + pad + 2.0;
    let mut active: Vec<Vec<usize>> = layers.iter().map(|_| Vec::new()).collect();
    let mut ty = y0;
    while ty < y1 {
        let mut tx = x0;
        while tx < x1 {
            let c = V2::new(tx as f32 + TILE as f32 * 0.5, ty as f32 + TILE as f32 * 0.5);
            let mut any = false;
            // Khoảng cách tới khối gần nhất ở tâm ô: ô nằm sâu trong thân thì lớp lông
            // sẽ phủ kín, khỏi tô viền ở đó.
            let mut inner = f32::INFINITY;
            for (layer, list) in layers.iter().zip(active.iter_mut()) {
                list.clear();
                for (i, pr) in layer.prims.iter().enumerate() {
                    let d = round_cone(c, pr.a, pr.b, pr.ra, pr.rb).0;
                    inner = inner.min(d);
                    if d < reach + layer.blend {
                        list.push(i);
                    }
                }
                any |= !list.is_empty();
            }
            let buried = inner < -(TILE as f32 * std::f32::consts::FRAC_1_SQRT_2 + 2.0);
            if any && !buried {
                for y in ty..(ty + TILE).min(y1) {
                    for x in tx..(tx + TILE).min(x1) {
                        let p = V2::new(x as f32 + 0.5, y as f32 + 0.5);
                        // Viền không cần chỗ nối hoà mềm hay pháp tuyến: lấy khối gần nhất là đủ.
                        let mut d = f32::INFINITY;
                        for (layer, list) in layers.iter().zip(&active) {
                            for &i in list {
                                let pr = &layer.prims[i];
                                d = d.min(round_cone(p, pr.a, pr.b, pr.ra, pr.rb).0);
                            }
                        }
                        // Nằm trong một khối: lớp của khối đó sẽ phủ kín điểm này (hoà mềm chỉ làm
                        // khoảng cách nhỏ thêm), nên khỏi tô viền.
                        if d <= -0.5 {
                            continue;
                        }
                        let solid = (0.5 - (d - grow)).clamp(0.0, 1.0);
                        if solid >= 1.0 {
                            canvas.over(x, y, paper, 1.0);
                            continue;
                        }
                        let fade = 1.0 - smoothstep(grow - 0.5, grow + soft, d);
                        let a = solid + (1.0 - solid) * fade * 0.55;
                        let col = mix(glow, paper, solid);
                        canvas.over(x, y, col, a);
                    }
                }
            }
            tx += TILE;
        }
        ty += TILE;
    }
}

fn bounds(layer: &Layer, w: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
    bounds_padded(layer, w, h, 0.0)
}

fn bounds_padded(
    layer: &Layer,
    w: usize,
    h: usize,
    extra: f32,
) -> Option<(usize, usize, usize, usize)> {
    let pad = layer.blend + 2.0 + extra;
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in &layer.prims {
        let r = p.ra.max(p.rb) + pad;
        x0 = x0.min(p.a.x.min(p.b.x) - r);
        y0 = y0.min(p.a.y.min(p.b.y) - r);
        x1 = x1.max(p.a.x.max(p.b.x) + r);
        y1 = y1.max(p.a.y.max(p.b.y) + r);
    }
    if !(x0.is_finite() && y0.is_finite()) {
        return None;
    }
    let x0 = x0.floor().max(0.0) as usize;
    let y0 = y0.floor().max(0.0) as usize;
    let x1 = (x1.ceil().max(0.0) as usize).min(w);
    let y1 = (y1.ceil().max(0.0) as usize).min(h);
    (x0 < x1 && y0 < y1).then_some((x0, y0, x1, y1))
}

pub fn draw_layer(canvas: &mut Canvas, layer: &Layer, surf: &Surface) {
    let Some((x0, y0, x1, y1)) = bounds(layer, canvas.width, canvas.height) else {
        return;
    };
    let outline_w = (1.5 * surf.scale.sqrt()).max(1.2);
    let ink = rgb(surf.look.palette.outline);
    let reach = (TILE as f32) * std::f32::consts::FRAC_1_SQRT_2 + layer.blend + 1.5;
    let mut active = Vec::with_capacity(layer.prims.len());
    let mut ty = y0;
    while ty < y1 {
        let mut tx = x0;
        while tx < x1 {
            let c = V2::new(tx as f32 + TILE as f32 * 0.5, ty as f32 + TILE as f32 * 0.5);
            active.clear();
            for (i, pr) in layer.prims.iter().enumerate() {
                if round_cone(c, pr.a, pr.b, pr.ra, pr.rb).0 < reach {
                    active.push(i);
                }
            }
            if !active.is_empty() {
                for y in ty..(ty + TILE).min(y1) {
                    for x in tx..(tx + TILE).min(x1) {
                        let p = V2::new(x as f32 + 0.5, y as f32 + 0.5);
                        let Some(sm) = sample(layer, &active, p) else {
                            continue;
                        };
                        let coverage = (0.5 - sm.d).clamp(0.0, 1.0);
                        if coverage <= 0.0 {
                            continue;
                        }
                        let pr = &layer.prims[sm.best];
                        let base = base_color(pr, sm.best_t, p, surf);
                        let inside = (-sm.d / layer.thickness).clamp(0.0, 1.0);
                        let mut col = shade(base, sm.normal, inside, layer.light);
                        // Viền là màu lông sẫm đi, pha chút màu viền chung: mềm như tranh chibi.
                        let outline =
                            mix([base[0] * 0.62, base[1] * 0.58, base[2] * 0.56], ink, 0.22);
                        // Đường gấp: mép chân gần vẽ mờ lên thân.
                        for &g in &sm.groups[1..] {
                            if g.is_finite() && sm.groups[0] < -1.0 {
                                let line =
                                    1.0 - smoothstep(0.0, outline_w, (g + outline_w * 0.5).abs());
                                // Chỉ hiện gần mép thân (chỗ chân nhô ra), không vẽ cả vòng đùi lên lưng.
                                let depth = -sm.groups[0];
                                let near_edge = 1.0 - smoothstep(2.0, layer.thickness * 0.5, depth);
                                let a = 0.22 * line * smoothstep(1.0, 2.5, depth) * near_edge;
                                col = mix(col, outline, a);
                            }
                        }
                        let edge = smoothstep(-outline_w - 0.6, -outline_w + 0.6, sm.d);
                        col = mix(col, outline, edge);
                        canvas.over(x, y, col, coverage);
                    }
                }
            }
            tx += TILE;
        }
        ty += TILE;
    }
}
