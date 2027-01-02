//! Mắt, mũi, miệng, vằn trán, má hồng và phụ kiện, đặt lên mặt cầu của đầu theo trục đầu.
//!
//! Mỗi chi tiết có một hướng trên mặt cầu. Chi tiết chỉ hiện khi hướng đó quay về
//! phía người xem, và co hẹp dần khi xoay ra mép, nên mặt xoay theo đầu thật sự.
//! Mắt to tròn, con ngươi to và hai đốm sáng cho dáng dễ thương.

use super::geom::{V2, smoothstep};
use super::shapes::{Frame, HEAD_R};
use crate::{Accessory, Appearance, Pattern, Rgb, Species};
use miu_core::{Pose, Skeleton, Vec3};
use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

fn paint(c: Rgb, alpha: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(Color::from_rgba8(
        c[0],
        c[1],
        c[2],
        (alpha.clamp(0.0, 1.0) * 255.0) as u8,
    ));
    p.anti_alias = true;
    p
}

pub(crate) fn fill(pm: &mut Pixmap, path: &Path, c: Rgb, alpha: f32) {
    pm.fill_path(
        path,
        &paint(c, alpha),
        FillRule::Winding,
        Transform::identity(),
        None,
    );
}

pub(crate) fn stroke(pm: &mut Pixmap, path: &Path, c: Rgb, alpha: f32, width: f32) {
    let st = Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pm.stroke_path(path, &paint(c, alpha), &st, Transform::identity(), None);
}

/// Hình elip xoay một góc, tâm `c`, hai bán trục `rx`, `ry`.
pub(crate) fn ellipse(c: V2, rx: f32, ry: f32, angle: f32) -> Option<Path> {
    let rect = Rect::from_xywh(-rx, -ry, rx * 2.0, ry * 2.0)?;
    let path = PathBuilder::from_oval(rect)?;
    path.transform(Transform::from_rotate(angle.to_degrees()).post_translate(c.x, c.y))
}

pub(crate) fn line(points: &[V2]) -> Option<Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(points[0].x, points[0].y);
    for p in &points[1..] {
        pb.line_to(p.x, p.y);
    }
    pb.finish()
}

/// Đường cong bậc hai từ `a` qua điểm điều khiển `c` tới `b`.
pub(super) fn curve(a: V2, c: V2, b: V2) -> Option<Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(a.x, a.y);
    pb.quad_to(c.x, c.y, b.x, b.y);
    pb.finish()
}

pub(super) fn darken(c: Rgb, k: f32) -> Rgb {
    [
        (c[0] as f32 * k) as u8,
        (c[1] as f32 * k) as u8,
        (c[2] as f32 * k) as u8,
    ]
}

/// Một điểm trên mặt cầu của đầu.
pub(super) struct Spot {
    pub(super) pos: V2,
    /// Mức quay về người xem, 1 là nhìn thẳng, ≤0 là khuất.
    pub(super) vis: f32,
}

pub(super) struct Head<'a> {
    pub(super) s: &'a Skeleton,
    pub(super) f: &'a Frame,
    pub(super) fwd: Vec3,
    pub(super) left: Vec3,
    pub(super) up: Vec3,
    pub(super) viewer: Vec3,
}

impl Head<'_> {
    pub(super) fn spot(&self, fwd: f32, left: f32, up: f32, lift: f32) -> Spot {
        let dir = (self.fwd * fwd + self.left * left + self.up * up).normalize_or(self.fwd);
        Spot {
            pos: self.f.at(self.s.head, dir * (HEAD_R + lift)),
            vis: dir.dot(self.viewer),
        }
    }

    /// Trục dọc và trục ngang của đầu trên màn hình (độ dài 1).
    pub(super) fn screen_axes(&self) -> (V2, V2) {
        let o = self.f.at(self.s.head, Vec3::ZERO);
        let up = (self.f.at(self.s.head, self.up) - o).normalize_or(V2::new(0.0, -1.0));
        (up, V2::new(-up.y, up.x))
    }

    /// Góc nghiêng của trục dọc đầu trên màn hình, radian (0 là thẳng đứng).
    fn roll(&self) -> f32 {
        let (up, _) = self.screen_axes();
        up.x.atan2(-up.y)
    }
}

pub fn draw(pm: &mut Pixmap, s: &Skeleton, pose: &Pose, look: &Appearance, f: &Frame) {
    let (fwd, left, up) = s.head_basis();
    let h = Head {
        s,
        f,
        fwd,
        left,
        up,
        viewer: f.cam.toward_viewer(),
    };
    let k = f.scale;
    let roll = h.roll();
    let pal = &look.palette;

    if look.pattern == Pattern::Tabby {
        // Ba vằn ngắn trên trán.
        for side in [-1.0, 0.0, 1.0] {
            let a = h.spot(0.62, side * 0.2, 0.62, -0.4);
            let b = h.spot(0.3, side * 0.26, 0.95, -0.4);
            let vis = a.vis.min(b.vis);
            if vis > 0.05
                && let Some(path) = line(&[a.pos, b.pos])
            {
                stroke(pm, &path, pal.stripe, smoothstep(0.05, 0.4, vis), 2.6 * k);
            }
        }
        // Hai vằn cong ở mỗi bên má, từ mang tai vào phía mắt.
        for side in [-1.0, 1.0] {
            for row in [0.0, 1.0] {
                let z = -0.02 - row * 0.2;
                let a = h.spot(0.2, side * 0.95, z, -0.3);
                let b = h.spot(0.55, side * 0.78, z + 0.05, -0.3);
                let vis = a.vis.min(b.vis);
                if vis > 0.05
                    && let Some(path) = line(&[a.pos, b.pos])
                {
                    stroke(
                        pm,
                        &path,
                        pal.stripe,
                        smoothstep(0.05, 0.4, vis) * 0.9,
                        2.0 * k,
                    );
                }
            }
        }
    }

    // Má hồng.
    for side in [1.0, -1.0] {
        let c = h.spot(0.72, side * 0.6, -0.36, -0.6);
        if c.vis > 0.1
            && let Some(path) = ellipse(
                c.pos,
                (2.8 + 0.6 * pose.happy) * k * c.vis.sqrt(),
                (1.7 + 0.3 * pose.happy) * k,
                roll,
            )
        {
            let a = 0.35 + 0.25 * pose.happy;
            fill(pm, &path, pal.blush, a * smoothstep(0.1, 0.5, c.vis));
        }
    }

    if look.species == Species::Panda {
        // Quầng mắt gấu trúc: hình giọt nghiêng ra ngoài, nằm dưới mắt.
        for side in [1.0, -1.0] {
            let c = h.spot(0.8, side * 0.46, -0.02, -0.3);
            if c.vis > 0.05
                && let Some(path) = ellipse(
                    c.pos,
                    HEAD_R * 0.3 * k * (0.4 + 0.6 * c.vis),
                    HEAD_R * 0.36 * k,
                    roll + side * 0.5,
                )
            {
                fill(pm, &path, look.ear_color, smoothstep(0.05, 0.3, c.vis));
            }
        }
    }
    super::species::draw_face_marks(pm, &h, look, roll);
    if look.accessory == Accessory::Mask {
        super::wear::mask_band(pm, &h, look, roll);
    }
    draw_eyes(pm, &h, pose, look, roll);
    draw_mouth(pm, &h, pose, look);
    super::species::draw_head_extras(pm, &h, look);
    if !super::wear::draw(pm, &h, look, roll) {
        draw_accessory(pm, &h, look);
    }
    if pose.eat > 0.05 {
        draw_food(pm, &h, pose, look);
    }
}

/// Chóp mũi, nơi miệng bắt đầu.
fn nose_spot(h: &Head, look: &Appearance) -> Spot {
    match look.species {
        Species::Fox => h.spot(0.97, 0.0, -0.24, 4.2),
        Species::Bear | Species::Panda | Species::Puppy | Species::Dragon => {
            h.spot(0.95, 0.0, -0.22, 2.6)
        }
        Species::Raccoon | Species::Mouse => h.spot(0.97, 0.0, -0.24, 2.4),
        Species::Hedgehog => h.spot(0.98, 0.0, -0.3, 2.8),
        Species::Otter => h.spot(0.97, 0.0, -0.2, 2.2),
        Species::Wolf => h.spot(0.97, 0.0, -0.24, 3.8),
        // Voi: miệng nhỏ nép dưới gốc vòi, không vẽ mũi to.
        Species::Elephant => h.spot(0.86, 0.0, -0.5, 1.2),
        Species::Goat => h.spot(0.93, 0.0, -0.34, 2.4),
        Species::Cow => h.spot(0.95, 0.0, -0.4, 3.0),
        Species::Pig => h.spot(0.98, 0.0, -0.2, 4.0),
        Species::Deer => h.spot(0.96, 0.0, -0.3, 3.4),
        Species::Koala => h.spot(0.97, 0.0, -0.1, 1.4),
        _ => h.spot(0.93, 0.0, -0.3, 0.2),
    }
}

/// Món ăn vặt ngậm ở miệng, vẽ theo `pose.food` (xem `food`).
fn draw_food(pm: &mut Pixmap, h: &Head, pose: &Pose, look: &Appearance) {
    let nose = nose_spot(h, look);
    if nose.vis <= 0.0 {
        return;
    }
    let (up, _) = h.screen_axes();
    let mouth = super::food::Mouth {
        tip: nose.pos,
        up,
        forward: V2::new(pose.facing.signum(), 0.0),
        k: h.f.scale,
        a: smoothstep(0.05, 0.5, pose.eat) * smoothstep(0.0, 0.3, nose.vis),
    };
    super::food::draw(pm, &mouth, pose);
}

fn draw_eyes(pm: &mut Pixmap, h: &Head, pose: &Pose, look: &Appearance, roll: f32) {
    let k = h.f.scale;
    let pal = &look.palette;
    let asleep = pose.sleep > 0.5;
    let closed = if asleep {
        1.0
    } else {
        pose.blink.clamp(0.0, 1.0)
    };
    let wide = 1.0 + 0.15 * pose.startle + 0.14 * pose.curious;
    // Vui: mắt cong ^ ^ thay cho mắt mở (trừ lúc chóng mặt).
    let beam = pose.happy > 0.5 && pose.dizzy < 0.5;
    let lid = pose.sleepy * (1.0 - pose.curious);
    let ink = pal.pupil;
    let (_, side_v) = h.screen_axes();
    for side in [1.0, -1.0] {
        let e = h.spot(0.82, side * 0.44, 0.04, -0.2);
        if e.vis <= 0.05 {
            continue;
        }
        let fade = smoothstep(0.05, 0.3, e.vis);
        let r = HEAD_R * 0.3 * look.eye_size * k;
        let rx = r * (0.4 + 0.6 * e.vis) * wide;
        let ry = r * 1.1 * wide;
        if closed > 0.8 || beam {
            // Mắt nhắm: vòng cung cong lên như đang cười; vui thì cong nhọn, nét đậm.
            let down = V2::new(-side_v.y, side_v.x);
            let (bend, w) = if beam { (0.95, 1.9) } else { (0.55, 1.4) };
            if let Some(path) = curve(
                e.pos - side_v * rx + down * (ry * 0.2 * f32::from(beam)),
                e.pos - down * (ry * bend),
                e.pos + side_v * rx + down * (ry * 0.2 * f32::from(beam)),
            ) {
                stroke(pm, &path, ink, fade, w * k.sqrt());
            }
            continue;
        }
        // Buồn ngủ: mí trên sụp xuống, mắt dẹt lại và hạ thấp.
        let closed = closed.max(0.5 * lid);
        let center = e.pos + V2::new(0.0, ry * 0.15 * lid);
        let ry = ry * (1.0 - closed * 0.9);
        let e = Spot {
            pos: center,
            vis: e.vis,
        };
        let Some(ball) = ellipse(e.pos, rx, ry.max(0.6), roll) else {
            continue;
        };
        // Tròng màu, nửa dưới sẫm hơn một chút.
        let iris = match look.odd_eye {
            Some(odd) if side < 0.0 => odd,
            _ => pal.eye,
        };
        fill(pm, &ball, iris, fade);
        if let Some(lower) = ellipse(e.pos + V2::new(0.0, ry * 0.35), rx * 0.9, ry * 0.6, roll) {
            fill(pm, &lower, darken(iris, 0.78), fade * 0.5);
        }
        if pose.dizzy > 0.5 {
            // Chóng mặt: mắt xoáy ốc quay tròn thay cho con ngươi.
            if let Some(path) = spiral(e.pos, rx.min(ry) * 0.85, pose.time * 8.0 * side) {
                stroke(pm, &path, ink, fade, 0.9 * k.sqrt());
            }
            stroke(pm, &ball, ink, fade, 1.1 * k.sqrt());
            continue;
        }
        // Con ngươi to, tròn; co lại một chút khi giật mình.
        let look_dir = V2::new(pose.look.x, pose.look.y) * (rx * 0.35);
        let shrink = (1.0 - 0.3 * pose.startle) * (1.0 + 0.12 * pose.curious);
        let pupil = e.pos + look_dir;
        if let Some(p) = ellipse(pupil, rx * 0.66 * shrink, ry * 0.74 * shrink, roll) {
            fill(pm, &p, ink, fade);
        }
        // Hai đốm sáng: to ở trên, nhỏ ở dưới.
        let glint = pupil + V2::new(-rx * 0.32, -ry * 0.36);
        let shine = r * (0.34 + 0.08 * pose.curious);
        if let Some(p) = ellipse(glint, shine, shine, 0.0) {
            fill(pm, &p, [255, 255, 255], fade);
        }
        let small = pupil + V2::new(rx * 0.3, ry * 0.32);
        if let Some(p) = ellipse(small, r * 0.15, r * 0.15, 0.0) {
            fill(pm, &p, [255, 255, 255], fade * 0.85);
        }
        stroke(pm, &ball, ink, fade, 1.1 * k.sqrt());
        if lid > 0.1 {
            // Đường mí thẳng chắn ngang mép trên.
            let top = e.pos + V2::new(side_v.y, -side_v.x) * (ry * 0.8);
            if let Some(path) = line(&[top - side_v * (rx * 0.9), top + side_v * (rx * 0.9)]) {
                stroke(
                    pm,
                    &path,
                    ink,
                    fade * smoothstep(0.1, 0.5, lid),
                    1.5 * k.sqrt(),
                );
            }
        }
    }
}

fn draw_mouth(pm: &mut Pixmap, h: &Head, pose: &Pose, look: &Appearance) {
    let k = h.f.scale;
    let pal = &look.palette;
    // Mũi nằm ở chóp mõm: mõm cáo dài, mõm gấu và cún to.
    let nose = nose_spot(h, look);
    let big = !matches!(
        look.species,
        Species::Cat | Species::Bunny | Species::Tiger | Species::Hamster | Species::Mouse
    );
    let rodent = matches!(
        look.species,
        Species::Bunny | Species::Hamster | Species::Mouse
    );
    let nose_color = if big { pal.pupil } else { pal.nose };
    if nose.vis <= -0.1 {
        return;
    }
    let a = smoothstep(-0.1, 0.25, nose.vis);
    let (up2, side) = h.screen_axes();
    let across = 0.35 + 0.65 * nose.vis.max(0.0);
    if look.species == Species::Koala {
        draw_koala_nose(pm, h, look, nose.pos, a, across);
        return;
    }
    if matches!(look.species, Species::Cow | Species::Pig) {
        draw_snout_pad(pm, h, look, nose.pos, a, across);
        let mouth = nose.pos - up2 * (6.0 * k);
        let half = 2.0 * k * across;
        let ink = darken(pal.outline, 0.9);
        if let Some(path) = curve(
            mouth + side * half,
            mouth - up2 * (0.9 * k),
            mouth - side * half,
        ) {
            stroke(pm, &path, ink, a * 0.85, 0.9 * k.sqrt());
        }
        return;
    }
    // Mũi tam giác bo tròn.
    let mut w = if big { 2.5 } else { 1.7 } * k * across.max(0.5);
    if rodent {
        // Thỏ khẽ nhúc nhích mũi từng đợt ngắn.
        let burst = smoothstep(0.55, 0.8, (pose.time * 1.1).sin());
        w *= 1.0 + 0.22 * burst * (pose.time * 24.0).sin().abs();
    }
    if let Some(path) = line(&[
        nose.pos + up2 * (0.7 * k) + side * w,
        nose.pos + up2 * (0.7 * k) - side * w,
        nose.pos - up2 * (0.9 * k),
    ]) {
        fill(pm, &path, nose_color, a);
        stroke(pm, &path, nose_color, a, 0.9 * k.sqrt());
    }
    let ink = darken(pal.outline, 0.9);
    let mouth = nose.pos - up2 * (1.8 * k);
    if pose.yawn > 0.05 {
        let open = pose.yawn;
        let center = mouth - up2 * (1.6 * open * k);
        let roll = up2.x.atan2(-up2.y);
        if let Some(path) = ellipse(center, 2.4 * k * across, 2.6 * open * k + 0.5, roll) {
            fill(pm, &path, [160, 70, 80], a);
            stroke(pm, &path, ink, a, 1.0 * k.sqrt());
        }
        return;
    }
    if pose.pant > 0.05 {
        // Thở hổn hển: há miệng, lưỡi hồng thè ra, nhấp nhô theo nhịp thở.
        let open = pose.pant;
        let roll = up2.x.atan2(-up2.y);
        let center = mouth - up2 * (1.2 * open * k);
        if let Some(path) = ellipse(center, 2.2 * k * across, 1.9 * open * k + 0.4, roll) {
            fill(pm, &path, [120, 50, 60], a);
            stroke(pm, &path, ink, a, 0.9 * k.sqrt());
        }
        let bob = pose.breath.sin() * 0.5 * k;
        let tip = center - up2 * ((3.4 + bob) * open * k);
        if let Some(path) = ellipse(tip, 2.2 * k * across.max(0.6), 3.0 * open * k + 0.3, roll) {
            fill(pm, &path, [240, 120, 140], a);
            stroke(pm, &path, darken([240, 120, 140], 0.7), a, 0.6 * k.sqrt());
        }
        return;
    }
    if rodent && nose.vis > 0.3 {
        // Hai răng cửa bé xíu lấp ló dưới miệng.
        let tooth = 0.75 * k * across;
        for s in [1.0, -1.0] {
            let top = mouth + side * (tooth * 0.55 * s) + up2 * (0.2 * k);
            if let Some(path) = line(&[
                top + side * (tooth * 0.5),
                top - side * (tooth * 0.5),
                top - side * (tooth * 0.5) - up2 * (1.5 * k),
                top + side * (tooth * 0.5) - up2 * (1.5 * k),
            ]) {
                fill(pm, &path, [255, 255, 255], a);
                stroke(pm, &path, ink, a * 0.6, 0.55 * k.sqrt());
            }
        }
    }
    // Miệng chữ ω nhỏ.
    let half = 1.9 * k * across;
    for s in [1.0, -1.0] {
        if let Some(path) = curve(
            nose.pos - up2 * (0.9 * k),
            mouth + side * (half * 0.5 * s) - up2 * (0.6 * k),
            mouth + side * (half * s) + up2 * (0.3 * k),
        ) {
            stroke(pm, &path, ink, a * 0.85, 0.9 * k.sqrt());
        }
    }
}

/// Mũi koala: bầu dục đen to dựng đứng, có đốm sáng, miệng nhỏ bên dưới.
fn draw_koala_nose(pm: &mut Pixmap, h: &Head, look: &Appearance, at: V2, a: f32, across: f32) {
    let k = h.f.scale;
    let (up2, side) = h.screen_axes();
    let roll = up2.x.atan2(-up2.y);
    if let Some(n) = ellipse(at, 3.4 * k * across.max(0.5), 4.6 * k, roll) {
        fill(pm, &n, [58, 54, 62], a);
    }
    let shine = at + up2 * (2.0 * k) - side * (0.9 * k);
    if let Some(g) = ellipse(shine, 0.9 * k, 1.2 * k, roll) {
        fill(pm, &g, [150, 146, 160], a * 0.8);
    }
    let mouth = at - up2 * (6.2 * k);
    if let Some(path) = curve(
        mouth + side * (1.6 * k),
        mouth - up2 * (0.8 * k),
        mouth - side * (1.6 * k),
    ) {
        stroke(
            pm,
            &path,
            darken(look.palette.outline, 0.9),
            a * 0.85,
            0.9 * k.sqrt(),
        );
    }
}

/// Mõm dẹt có hai lỗ mũi của bê và heo: một bầu dục hồng đậm ở chóp mõm.
fn draw_snout_pad(pm: &mut Pixmap, h: &Head, look: &Appearance, at: V2, a: f32, across: f32) {
    let k = h.f.scale;
    let (up2, side) = h.screen_axes();
    let roll = up2.x.atan2(-up2.y);
    let (rx, ry, color) = match look.species {
        Species::Pig => (6.0, 4.6, darken(look.palette.fur, 0.86)),
        _ => (7.0, 4.4, [236, 168, 170]),
    };
    let Some(pad) = ellipse(at, rx * k * across.max(0.45), ry * k, roll) else {
        return;
    };
    fill(pm, &pad, color, a);
    stroke(pm, &pad, darken(color, 0.7), a, 0.8 * k.sqrt());
    let hole = darken(color, 0.45);
    for s in [1.0, -1.0] {
        let c = at + side * (rx * 0.42 * s * k * across.max(0.45));
        if let Some(n) = ellipse(c, 0.85 * k * across.max(0.5), 1.35 * k, roll) {
            fill(pm, &n, hole, a);
        }
    }
}

/// Đường xoáy ốc hai vòng, bán kính ngoài `r`, xoay theo góc `turn`.
fn spiral(c: V2, r: f32, turn: f32) -> Option<Path> {
    let mut pb = PathBuilder::new();
    let steps = 28;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = turn + t * std::f32::consts::TAU * 2.0;
        let p = c + V2::new(a.cos(), a.sin()) * (r * t);
        if i == 0 {
            pb.move_to(p.x, p.y);
        } else {
            pb.line_to(p.x, p.y);
        }
    }
    pb.finish()
}

fn draw_accessory(pm: &mut Pixmap, h: &Head, look: &Appearance) {
    let k = h.f.scale;
    let c = look.accessory_color;
    let edge = darken(c, 0.55);
    let (fwd, left, up) = (h.fwd, h.left, h.up);
    let at = |d: Vec3| h.f.at(h.s.head, d);
    match look.accessory {
        Accessory::None => {}
        // Đồ đội đầu và kính: xem `wear`.
        Accessory::SantaHat
        | Accessory::Glasses
        | Accessory::FlowerCrown
        | Accessory::EarBow
        | Accessory::Mask => {}
        // Áo choàng vẽ sau lưng: xem `species::draw_back`.
        Accessory::Cape => {}
        // Vòng cổ, chuông, khăn vẽ quanh cổ trước lớp đầu: xem `draw_neckwear`.
        Accessory::Bell | Accessory::Scarf => {}
        Accessory::Bow | Accessory::Flower => {
            // Cài ở gốc tai bên gần người xem.
            let side = if left.dot(h.viewer) >= 0.0 { 1.0 } else { -1.0 };
            let dir = (fwd * -0.1 + left * (0.55 * side) + up * 0.8).normalize_or(up);
            let p = at(dir * HEAD_R);
            if look.accessory == Accessory::Bow {
                for dx in [-1.0, 1.0] {
                    if let Some(path) = line(&[
                        p,
                        p + V2::new(4.2 * dx, -2.6) * k,
                        p + V2::new(4.2 * dx, 2.6) * k,
                    ]) {
                        fill(pm, &path, c, 1.0);
                        stroke(pm, &path, edge, 1.0, 0.9 * k.sqrt());
                    }
                }
                if let Some(knot) = ellipse(p, 1.4 * k, 1.4 * k, 0.0) {
                    fill(pm, &knot, c, 1.0);
                    stroke(pm, &knot, edge, 1.0, 0.8 * k.sqrt());
                }
            } else {
                for i in 0..5 {
                    let a = i as f32 * std::f32::consts::TAU / 5.0;
                    let q = p + V2::new(a.cos(), a.sin()) * (2.3 * k);
                    if let Some(petal) = ellipse(q, 1.9 * k, 1.9 * k, 0.0) {
                        fill(pm, &petal, c, 1.0);
                        stroke(pm, &petal, edge, 0.8, 0.7 * k.sqrt());
                    }
                }
                if let Some(mid) = ellipse(p, 1.3 * k, 1.3 * k, 0.0) {
                    fill(pm, &mid, [250, 210, 90], 1.0);
                }
            }
        }
    }
}

/// Vòng cổ có chuông hoặc khăn quàng, quấn quanh cổ trong không gian 3D.
///
/// Gọi trước khi vẽ lớp đầu: cái đầu to tự che nửa trên, chỉ phần dưới cằm lộ ra như
/// thật. Chỉ vẽ nửa vòng quay về phía người xem.
pub fn draw_neckwear(pm: &mut Pixmap, s: &Skeleton, look: &Appearance, f: &Frame) {
    let scarf = match look.accessory {
        Accessory::Bell => false,
        Accessory::Scarf => true,
        _ => return,
    };
    let k = f.scale;
    let c = look.accessory_color;
    let edge = darken(c, 0.55);
    let viewer = f.cam.toward_viewer();
    // Vòng nằm ở gốc cổ, hơi lệch về phía ngực cho khỏi bị đầu che hết.
    let center = s.neck.lerp(s.chest, 0.3);
    let axis = (s.head - s.chest).normalize_or(Vec3::new(0.0, 0.0, 1.0));
    let (fwd, _, _) = s.head_basis();
    let u = (fwd - axis * fwd.dot(axis)).normalize_or(Vec3::new(1.0, 0.0, 0.0));
    let w = axis.cross(u);
    let radius = 10.5 * look.chubby.max(0.9);
    let ring = |a: f32| u * a.cos() + w * a.sin();
    let at = |d: Vec3| f.at(center, d);

    // Nửa vòng phía trước: gom các đoạn liền nhau có mặt quay ra người xem.
    let width = if scarf { 5.5 } else { 2.8 } * k;
    let steps = 36;
    let mut run: Vec<V2> = Vec::new();
    let mut flush = |run: &mut Vec<V2>| {
        if run.len() >= 2
            && let Some(path) = line(run)
        {
            stroke(pm, &path, edge, 1.0, width + 1.3 * k.sqrt());
            stroke(pm, &path, c, 1.0, width);
        }
        run.clear();
    };
    for i in 0..=steps {
        let a = i as f32 / steps as f32 * std::f32::consts::TAU;
        let d = ring(a);
        if d.dot(viewer) > -0.1 {
            run.push(at(d * radius));
        } else {
            flush(&mut run);
        }
    }
    flush(&mut run);

    // Chuông hoặc hai vạt khăn treo ở trước cổ.
    if u.dot(viewer) < -0.25 {
        return;
    }
    let front = u * radius;
    let down = Vec3::new(0.0, 0.0, -1.0);
    if scarf {
        for (side, len) in [(-1.0, 9.0), (1.0, 7.0)] {
            let a = at(front + w * (1.5 * side));
            let b = at(front + w * (2.5 * side) + down * len + u * 1.5);
            if let Some(path) = line(&[a, b]) {
                stroke(pm, &path, edge, 1.0, 5.0 * k);
                stroke(pm, &path, c, 1.0, 3.6 * k);
            }
        }
    } else {
        let p = at(front + down * 2.6 + u * 0.8);
        if let Some(bell) = ellipse(p, 2.8 * k, 2.8 * k, 0.0) {
            fill(pm, &bell, [248, 204, 84], 1.0);
            stroke(pm, &bell, [150, 110, 40], 1.0, 0.9 * k.sqrt());
        }
        if let Some(g) = ellipse(p + V2::new(-0.9 * k, -0.9 * k), 0.8 * k, 0.8 * k, 0.0) {
            fill(pm, &g, [255, 248, 220], 1.0);
        }
        if let Some(slot) = line(&[
            p + V2::new(-1.2 * k, 1.0 * k),
            p + V2::new(1.2 * k, 1.0 * k),
        ]) {
            stroke(pm, &slot, [150, 110, 40], 1.0, 0.7 * k.sqrt());
        }
    }
}
