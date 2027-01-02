//! Món ăn vặt ngậm ở miệng: cà rốt, cá khô, xương, hũ mật ong, cành tre, quả mọng.
//!
//! Mỗi món là vài hình vector đơn giản vẽ bằng tiny-skia, đặt theo miệng nhân vật,
//! và vơi dần theo `Pose::bite`.

use super::face::{curve, darken, ellipse, fill, line, stroke};
use super::geom::V2;
use crate::Rgb;
use miu_core::{Food, Pose};
use tiny_skia::Pixmap;

/// Chỗ đặt món ăn, tính sẵn từ đầu nhân vật.
pub(super) struct Mouth {
    /// Điểm ngay dưới chóp mũi, chỗ răng cắn.
    pub tip: V2,
    /// Trục dọc của đầu trên màn hình, hướng lên.
    pub up: V2,
    /// Hướng mặt trên màn hình: sang phải hay trái.
    pub forward: V2,
    /// Tỉ lệ vẽ.
    pub k: f32,
    /// Độ đậm, 0..1.
    pub a: f32,
}

impl Mouth {
    /// Trục chéo xuống phía trước, theo độ nghiêng `lean` (0 là thẳng xuống).
    fn axis(&self, lean: f32) -> (V2, V2) {
        let dir = (self.forward * lean - self.up * 0.9).normalize_or(V2::new(0.0, 1.0));
        (dir, V2::new(-dir.y, dir.x))
    }

    /// Nét viền mảnh theo tỉ lệ.
    fn thin(&self, w: f32) -> f32 {
        w * self.k.sqrt()
    }
}

/// Vẽ món `pose.food` ở miệng.
pub(super) fn draw(pm: &mut Pixmap, m: &Mouth, pose: &Pose) {
    match pose.food {
        Food::Carrot => carrot(pm, m, pose.bite),
        Food::Fish => fish(pm, m, pose.bite),
        Food::Bone => bone(pm, m, pose.bite),
        Food::Honey => honey(pm, m, pose),
        Food::Bamboo => bamboo(pm, m, pose.bite),
        Food::Berry => berries(pm, m, pose.bite),
    }
}

const CARROT: Rgb = [242, 132, 44];
const CARROT_DARK: Rgb = [200, 94, 30];
const LEAF: Rgb = [96, 168, 72];

/// Củ cà rốt: chóp nhọn chạm miệng, bị gặm ngắn dần, đuôi lá xanh.
fn carrot(pm: &mut Pixmap, m: &Mouth, bite: f32) {
    let (k, a) = (m.k, m.a);
    let tip = m.tip - m.up * (2.6 * k);
    let (dir, across) = m.axis(0.35);
    let len = 19.0 * k * (1.0 - 0.8 * bite);
    let base = tip + dir * len;
    // Đầu bị cắn thì cụt, không còn nhọn.
    let bitten = (bite * 6.0).min(1.0);
    let w_tip = (0.5 + 1.3 * bitten) * k;
    let w_base = 3.6 * k;
    let Some(body) = line(&[
        tip + across * w_tip,
        base + across * w_base,
        base + dir * (1.2 * k),
        base - across * w_base,
        tip - across * w_tip,
    ]) else {
        return;
    };
    // Lá vẽ trước để thân đè lên gốc lá.
    for (i, spread) in [-0.55f32, 0.0, 0.55].into_iter().enumerate() {
        let out = (dir + across * spread).normalize_or(dir);
        let reach = if i == 1 { 7.0 } else { 5.5 } * k;
        if let Some(leaf) = curve(
            base,
            base + out * (reach * 0.6) + across * (spread * 2.0 * k),
            base + out * reach,
        ) {
            stroke(pm, &leaf, LEAF, a, m.thin(1.8));
        }
    }
    fill(pm, &body, CARROT, a);
    // Vài khía ngang cho ra vỏ cà rốt.
    for t in [0.35f32, 0.6, 0.82] {
        let c = tip.lerp(base, t);
        let w = (w_tip + (w_base - w_tip) * t) * 0.6;
        if let Some(mark) = line(&[c + across * w, c + across * (w * 0.2) + dir * (0.6 * k)]) {
            stroke(pm, &mark, CARROT_DARK, a * 0.8, m.thin(0.8));
        }
    }
    stroke(pm, &body, darken(CARROT_DARK, 0.8), a, m.thin(1.0));
}

const FISH: Rgb = [150, 166, 188];
const FISH_BELLY: Rgb = [222, 228, 236];
const FISH_DARK: Rgb = [88, 100, 122];

/// Con cá khô ngậm ngang miệng: đầu cá trong miệng bị gặm dần, đuôi vểnh ra ngoài.
fn fish(pm: &mut Pixmap, m: &Mouth, bite: f32) {
    let (k, a) = (m.k, m.a);
    let (dir, across) = m.axis(1.6);
    let len = 17.0 * k * (1.0 - 0.7 * bite);
    let head = m.tip - m.up * (2.2 * k) - dir * (2.0 * k) * (1.0 - bite);
    let tail = head + dir * len;
    let mid = head.lerp(tail, 0.45);
    let w = 3.6 * k * (1.0 - 0.25 * bite);
    let bitten = bite > 0.08;
    // Đầu còn nguyên thì nhọn tròn, bị cắn thì cụt thành mép răng cưa.
    let nose = if bitten {
        head + across * (w * 0.5)
    } else {
        head - dir * (1.5 * k)
    };
    let mut outline = vec![nose, mid + across * w, tail + across * (w * 0.25)];
    outline.extend([tail - across * (w * 0.25), mid - across * (w * 0.9)]);
    if bitten {
        // Vết răng: ba khía lõm ở đầu bị cắn.
        for i in 0..3 {
            let t = (i as f32 + 0.5) / 3.0;
            let side = across * (w * (0.5 - t) * 1.2);
            outline.push(head - side + dir * (if i % 2 == 0 { 0.9 } else { 0.2 } * k));
        }
    }
    // Đuôi hình chữ V xoè.
    if let Some(fin) = line(&[
        tail,
        tail + dir * (4.6 * k) + across * (3.6 * k),
        tail + dir * (3.2 * k),
        tail + dir * (4.6 * k) - across * (3.6 * k),
    ]) {
        fill(pm, &fin, FISH, a);
        stroke(pm, &fin, FISH_DARK, a, m.thin(0.9));
    }
    let Some(body) = line(&outline) else { return };
    fill(pm, &body, FISH, a);
    // Bụng bạc phía dưới.
    if let Some(belly) = line(&[head.lerp(mid, 0.4), mid - across * (w * 0.8), tail]) {
        fill(pm, &belly, FISH_BELLY, a * 0.9);
    }
    // Vài nét vảy chéo.
    for t in [0.35f32, 0.55, 0.75] {
        let c = head.lerp(tail, t);
        if let Some(scale) = curve(
            c + across * (w * 0.6),
            c + dir * (1.0 * k),
            c - across * (w * 0.3),
        ) {
            stroke(pm, &scale, FISH_DARK, a * 0.5, m.thin(0.6));
        }
    }
    stroke(pm, &body, FISH_DARK, a, m.thin(1.0));
    if !bitten
        && let Some(eye) = ellipse(
            head + dir * (1.4 * k) + across * (w * 0.3),
            0.8 * k,
            0.8 * k,
            0.0,
        )
    {
        fill(pm, &eye, [40, 40, 50], a);
    }
}

const BONE: Rgb = [246, 238, 218];
const BONE_DARK: Rgb = [176, 160, 130];

/// Khúc xương ngậm ngang: thân giữa miệng, hai đầu núm tròn, vết gặm nhiều dần.
fn bone(pm: &mut Pixmap, m: &Mouth, bite: f32) {
    let (k, a) = (m.k, m.a);
    let center = m.tip - m.up * (3.2 * k);
    // Ngậm chéo nhẹ, phần phía trước chúi xuống.
    let along = (m.forward - m.up * 0.35).normalize_or(V2::new(1.0, 0.0));
    let across = V2::new(-along.y, along.x);
    let half = 9.0 * k;
    let thick = 1.9 * k;
    let ends = [center + along * half, center - along * half];
    let Some(shaft) = line(&[
        ends[0] + across * thick,
        ends[1] + across * thick,
        ends[1] - across * thick,
        ends[0] - across * thick,
    ]) else {
        return;
    };
    let mut knobs = Vec::new();
    for e in ends {
        for s in [1.0, -1.0] {
            knobs.extend(ellipse(e + across * (2.0 * k * s), 2.6 * k, 2.6 * k, 0.0));
        }
    }
    let ink = BONE_DARK;
    for knob in &knobs {
        stroke(pm, knob, ink, a, m.thin(2.0));
    }
    stroke(pm, &shaft, ink, a, m.thin(2.0));
    for knob in &knobs {
        fill(pm, knob, BONE, a);
    }
    fill(pm, &shaft, BONE, a);
    // Vết gặm: thêm khía theo từng miếng, dồn về đầu phía trước.
    let marks = (bite * 7.0).round() as usize;
    for i in 0..marks {
        let t = 0.15 + 0.11 * i as f32;
        let c = center.lerp(ends[0], t * 1.2 - 0.3);
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        if let Some(mark) = line(&[c + across * (thick * s), c + across * (thick * 0.2 * s)]) {
            stroke(pm, &mark, darken(BONE_DARK, 0.85), a, m.thin(0.8));
        }
    }
}

const HONEY: Rgb = [246, 176, 38];
const HONEY_DARK: Rgb = [196, 120, 20];
const POT: Rgb = [196, 122, 76];
const POT_DARK: Rgb = [132, 76, 44];

/// Hũ mật ong mở nắp ôm dưới cằm: mật sóng sánh, chảy giọt ra miệng hũ, dính lên mõm,
/// lưỡi thè ra liếm. Mật vơi dần theo từng miếng.
fn honey(pm: &mut Pixmap, m: &Mouth, pose: &Pose) {
    let (k, a) = (m.k, m.a);
    let bite = pose.bite;
    let down = m.up * -1.0;
    let side = V2::new(-m.up.y, m.up.x);
    let roll = m.up.x.atan2(-m.up.y);
    let pot_c = m.tip + down * (9.5 * k) + m.forward * (1.5 * k);
    let rim = pot_c - down * (5.2 * k);
    // Thân hũ tròn bầu.
    if let Some(body) = ellipse(pot_c, 6.6 * k, 5.8 * k, roll) {
        fill(pm, &body, POT, a);
        stroke(pm, &body, POT_DARK, a, m.thin(1.1));
    }
    // Băng vải buộc cổ hũ.
    if let Some(band) = line(&[rim + side * (5.2 * k), rim - side * (5.2 * k)]) {
        stroke(pm, &band, [236, 220, 180], a, 2.0 * k);
    }
    // Miệng hũ và mặt mật bên trong.
    if let Some(mouth) = ellipse(rim - down * (0.8 * k), 4.6 * k, 1.5 * k, roll) {
        fill(pm, &mouth, POT_DARK, a);
    }
    let level = 1.0 - 0.6 * bite;
    if let Some(top) = ellipse(
        rim - down * (0.8 * k),
        4.0 * k * level,
        1.1 * k * level,
        roll,
    ) {
        fill(pm, &top, HONEY, a);
    }
    // Giọt mật chảy bên hông hũ, ngắn dần khi mật vơi.
    let drip_from = rim + side * (3.6 * k * m.forward.x.signum());
    let drip_to = drip_from + down * ((3.0 + 2.5 * level) * k);
    if let Some(d) = line(&[drip_from, drip_to]) {
        stroke(pm, &d, HONEY, a, 1.6 * k);
    }
    if let Some(drop) = ellipse(drip_to, 1.2 * k, 1.5 * k, roll) {
        fill(pm, &drop, HONEY, a);
        stroke(pm, &drop, HONEY_DARK, a * 0.7, m.thin(0.5));
    }
    // Mật dính quanh mõm.
    if let Some(smear) = ellipse(m.tip - m.up * (1.9 * k), 2.6 * k, 1.1 * k, roll) {
        fill(pm, &smear, HONEY, a * 0.85);
    }
    // Lưỡi thè ra liếm theo nhịp.
    let lick = ((pose.time * 5.0).sin() * 1.4 - 0.2).clamp(0.0, 1.0);
    if lick > 0.02 {
        let tip = m.tip - m.up * ((2.4 + 2.2 * lick) * k) + m.forward * (0.6 * k);
        if let Some(t) = ellipse(tip, 1.6 * k, (1.2 + 1.2 * lick) * k, roll) {
            fill(pm, &t, [240, 120, 140], a);
            stroke(pm, &t, darken([240, 120, 140], 0.7), a, m.thin(0.6));
        }
    }
}

const BAMBOO: Rgb = [122, 184, 82];
const BAMBOO_DARK: Rgb = [70, 124, 48];
const BAMBOO_LEAF: Rgb = [86, 160, 70];

/// Cành tre ôm dựng chéo: đầu trên trong miệng bị nhai cụt dần, đốt tre và chùm lá ở dưới.
fn bamboo(pm: &mut Pixmap, m: &Mouth, bite: f32) {
    let (k, a) = (m.k, m.a);
    let (dir, across) = m.axis(0.5);
    let top = m.tip - m.up * (1.5 * k) + dir * (4.0 * k * bite);
    let bottom = m.tip + dir * (26.0 * k);
    let w = 2.1 * k;
    // Lá vẽ trước, mọc ra từ một mắt tre gần gốc.
    let node = top.lerp(bottom, 0.72);
    for (spread, reach) in [(1.3f32, 8.0f32), (0.7, 9.5), (-1.1, 7.0)] {
        let out = (dir * 0.5 + across * spread).normalize_or(across);
        let tip = node + out * (reach * k);
        let mid = node.lerp(tip, 0.5);
        let angle = out.y.atan2(out.x);
        if let Some(leaf) = ellipse(mid, reach * 0.5 * k, 1.5 * k, angle) {
            fill(pm, &leaf, BAMBOO_LEAF, a);
            stroke(pm, &leaf, BAMBOO_DARK, a * 0.8, m.thin(0.7));
        }
    }
    let Some(stalk) = line(&[
        top + across * w,
        bottom + across * w,
        bottom - across * w,
        top - across * w,
    ]) else {
        return;
    };
    fill(pm, &stalk, BAMBOO, a);
    // Vệt sáng dọc thân.
    if let Some(shine) = line(&[top + across * (w * 0.4), bottom + across * (w * 0.4)]) {
        stroke(pm, &shine, [190, 226, 150], a * 0.8, 0.6 * k);
    }
    stroke(pm, &stalk, BAMBOO_DARK, a, m.thin(1.0));
    // Đốt tre: vạch ngang nổi.
    for t in [0.32f32, 0.72] {
        let c = m.tip.lerp(bottom, t);
        if (c - top).length() > 1.5 * k
            && let Some(ring) = line(&[c + across * (w * 1.2), c - across * (w * 1.2)])
        {
            stroke(pm, &ring, BAMBOO_DARK, a, m.thin(1.4));
        }
    }
    // Mặt cắt nham nhở ở đầu bị nhai.
    if bite > 0.05
        && let Some(cut) = ellipse(top, w, 0.8 * k, across.y.atan2(across.x))
    {
        fill(pm, &cut, [214, 232, 160], a);
    }
}

const BERRY: Rgb = [168, 36, 86];
const BERRY_DARK: Rgb = [104, 20, 56];

/// Chùm quả mọng treo dưới miệng, ăn dần từng quả; cuống và một lá nhỏ ở trên.
fn berries(pm: &mut Pixmap, m: &Mouth, bite: f32) {
    let (k, a) = (m.k, m.a);
    let (dir, across) = m.axis(0.5);
    let stem = m.tip - m.up * (1.6 * k);
    let hub = stem + dir * (5.0 * k);
    if let Some(s) = line(&[stem, hub]) {
        stroke(pm, &s, [110, 84, 52], a, m.thin(1.2));
    }
    let leaf_c = stem.lerp(hub, 0.4) + across * (2.6 * k);
    if let Some(leaf) = ellipse(leaf_c, 2.8 * k, 1.2 * k, across.y.atan2(across.x) + 0.4) {
        fill(pm, &leaf, LEAF, a);
        stroke(pm, &leaf, darken(LEAF, 0.6), a, m.thin(0.6));
    }
    // Sáu quả, quả gần miệng bị ăn trước.
    const SPOTS: [(f32, f32); 6] = [
        (0.0, 0.0),
        (-2.6, 2.2),
        (2.6, 2.2),
        (0.0, 4.2),
        (-2.4, 6.2),
        (2.2, 6.6),
    ];
    let left = ((1.0 - bite) * SPOTS.len() as f32).ceil() as usize;
    for &(x, y) in SPOTS.iter().skip(SPOTS.len() - left).rev() {
        let c = hub + across * (x * k) + dir * ((y + 1.6) * k);
        if let Some(b) = ellipse(c, 2.2 * k, 2.2 * k, 0.0) {
            fill(pm, &b, BERRY, a);
            stroke(pm, &b, BERRY_DARK, a, m.thin(0.8));
        }
        let glint = c - m.up * (0.8 * k) - m.forward * (0.7 * k);
        if let Some(g) = ellipse(glint, 0.6 * k, 0.6 * k, 0.0) {
            fill(pm, &g, [255, 236, 244], a * 0.9);
        }
    }
}
