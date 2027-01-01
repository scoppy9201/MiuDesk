//! Mắt, mũi, miệng, ria, vằn trán và phụ kiện, đặt lên mặt cầu của đầu theo trục đầu.
//!
//! Mỗi chi tiết có một hướng trên mặt cầu. Chi tiết chỉ hiện khi hướng đó quay về
//! phía người xem, và co hẹp dần khi xoay ra mép, nên mặt xoay theo đầu thật sự.

use super::geom::{V2, smoothstep};
use super::shapes::{Frame, HEAD_R};
use crate::{Accessory, Appearance, Pattern, Rgb};
use miu_core::{Pose, Skeleton, Vec3};
use tiny_skia::{
    Color, FillRule, LineCap, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform,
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

fn fill(pm: &mut Pixmap, path: &Path, c: Rgb, alpha: f32) {
    pm.fill_path(
        path,
        &paint(c, alpha),
        FillRule::Winding,
        Transform::identity(),
        None,
    );
}

fn stroke(pm: &mut Pixmap, path: &Path, c: Rgb, alpha: f32, width: f32) {
    let st = Stroke {
        width,
        line_cap: LineCap::Round,
        ..Stroke::default()
    };
    pm.stroke_path(path, &paint(c, alpha), &st, Transform::identity(), None);
}

/// Hình elip xoay một góc, tâm `c`, hai bán trục `rx`, `ry`.
fn ellipse(c: V2, rx: f32, ry: f32, angle: f32) -> Option<Path> {
    let rect = Rect::from_xywh(-rx, -ry, rx * 2.0, ry * 2.0)?;
    let path = PathBuilder::from_oval(rect)?;
    path.transform(Transform::from_rotate(angle.to_degrees()).post_translate(c.x, c.y))
}

fn line(points: &[V2]) -> Option<Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(points[0].x, points[0].y);
    for p in &points[1..] {
        pb.line_to(p.x, p.y);
    }
    pb.finish()
}

/// Một điểm trên mặt cầu của đầu.
struct Spot {
    pos: V2,
    /// Mức quay về người xem, 1 là nhìn thẳng, ≤0 là khuất.
    vis: f32,
}

struct Head<'a> {
    s: &'a Skeleton,
    f: &'a Frame,
    fwd: Vec3,
    left: Vec3,
    up: Vec3,
    viewer: Vec3,
}

impl Head<'_> {
    fn spot(&self, fwd: f32, left: f32, up: f32, lift: f32) -> Spot {
        let dir = (self.fwd * fwd + self.left * left + self.up * up).normalize_or(self.fwd);
        let p = self.s.head + dir * (HEAD_R + lift);
        Spot {
            pos: self.f.to_screen(p),
            vis: dir.dot(self.viewer),
        }
    }

    /// Góc nghiêng của trục dọc đầu trên màn hình, radian (0 là thẳng đứng).
    fn roll(&self) -> f32 {
        let a = self.f.to_screen(self.s.head);
        let b = self.f.to_screen(self.s.head + self.up);
        let d = b - a;
        d.x.atan2(-d.y)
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
    let facing = fwd.dot(h.viewer);

    if look.pattern == Pattern::Tabby {
        // Vằn chữ M trên trán.
        for side in [-1.0, 0.0, 1.0] {
            let a = h.spot(0.55, side * 0.26, 0.55, -0.6);
            let b = h.spot(0.2, side * 0.32, 0.95, -0.6);
            let vis = a.vis.min(b.vis);
            if vis > 0.05
                && let Some(path) = line(&[a.pos, b.pos])
            {
                stroke(pm, &path, pal.stripe, smoothstep(0.05, 0.4, vis), 1.6 * k);
            }
        }
    }

    // Má hồng.
    for side in [1.0, -1.0] {
        let c = h.spot(0.75, side * 0.55, -0.25, -1.2);
        if c.vis > 0.1
            && let Some(path) = ellipse(c.pos, 2.6 * k * c.vis.sqrt(), 1.6 * k, roll)
        {
            fill(pm, &path, pal.blush, 0.32 * smoothstep(0.1, 0.5, c.vis));
        }
    }

    draw_eyes(pm, &h, pose, look, roll);

    // Mũi, miệng và ria nằm trên mõm, nhô ra trước mặt cầu.
    // Mũi ở chóp mõm, lùi vào trong một chút để không lòi ra ngoài khi nhìn nghiêng.
    let nose = Spot {
        pos: f.to_screen(s.snout + fwd * 2.6 + up * 0.4),
        vis: facing,
    };
    if facing > -0.15 {
        let a = smoothstep(-0.15, 0.2, facing);
        let w = 1.9 * k * (0.5 + 0.5 * facing.abs());
        let up2 = V2::new(roll.sin(), -roll.cos());
        let side = V2::new(-up2.y, up2.x);
        let tip = nose.pos - up2 * (1.2 * k);
        if let Some(path) = line(&[
            nose.pos + up2 * (0.6 * k) + side * w,
            nose.pos + up2 * (0.6 * k) - side * w,
            tip,
        ]) {
            fill(pm, &path, pal.nose, a);
        }
        let mouth = tip - up2 * (1.6 * k);
        // Bề ngang miệng hẹp lại khi nhìn nghiêng, để miệng nằm gọn trong mõm.
        let across = 0.4 + 0.6 * facing.max(0.0);
        if pose.yawn > 0.05 {
            let open = pose.yawn;
            let center = f.to_screen(s.snout + fwd * 0.6 - up * (2.2 + 1.4 * open));
            if let Some(path) = ellipse(center, 2.4 * k * across, 2.6 * open * k + 0.5, roll) {
                fill(pm, &path, [150, 60, 70], a);
                stroke(pm, &path, pal.outline, a, 1.0 * k.sqrt());
            }
        } else if let Some(path) = line(&[
            mouth - side * (2.2 * k * across) + up2 * (0.6 * k),
            mouth,
            mouth + side * (2.2 * k * across) + up2 * (0.6 * k),
        ]) {
            stroke(pm, &path, pal.outline, a * 0.9, 0.9 * k.sqrt());
        }
        if let Some(path) = line(&[tip, mouth]) {
            stroke(pm, &path, pal.outline, a * 0.9, 0.9 * k.sqrt());
        }
        // Ria: ba sợi mỗi bên, dài ra khi mép mặt hướng về người xem.
        for s in [1.0, -1.0] {
            let root = h.spot(0.92, s * 0.32, -0.32, 2.5);
            let out = (left * s * 0.9 + fwd * 0.25).dot(h.viewer);
            let reach = 9.0 * k * (0.55 + 0.45 * (1.0 - out.abs()));
            let dir_screen = (h.f.to_screen(s_point(h.s, left * s + fwd * 0.2))
                - h.f.to_screen(h.s.head))
            .normalize_or(V2::new(s, 0.0));
            for (i, tilt) in [-0.22_f32, 0.0, 0.22].iter().enumerate() {
                let (sn, cs) = tilt.sin_cos();
                let d = V2::new(
                    dir_screen.x * cs - dir_screen.y * sn,
                    dir_screen.x * sn + dir_screen.y * cs,
                );
                let start = root.pos + d * (1.5 * k);
                let end = start + d * (reach - i as f32 * 0.8 * k);
                if let Some(path) = line(&[start, end]) {
                    stroke(pm, &path, pal.outline, 0.5 * a, 0.6 * k.sqrt());
                }
            }
        }
    }

    draw_accessory(pm, s, look, f, facing);
}

fn s_point(s: &Skeleton, dir: Vec3) -> Vec3 {
    s.head + dir * HEAD_R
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
    let wide = 1.0 + 0.2 * pose.startle;
    for side in [1.0, -1.0] {
        let e = h.spot(0.78, side * 0.42, 0.16, -0.4);
        if e.vis <= 0.05 {
            continue;
        }
        let fade = smoothstep(0.05, 0.3, e.vis);
        let rx = 3.0 * look.eye_size * k * (0.35 + 0.65 * e.vis);
        let ry = 3.4 * look.eye_size * k * wide;
        if closed > 0.85 {
            // Mắt nhắm: một vòng cung cong xuống.
            let side_v = V2::new(roll.cos(), roll.sin());
            let down = V2::new(-roll.sin(), roll.cos());
            if let Some(path) = line(&[
                e.pos - side_v * rx,
                e.pos + down * (ry * 0.35),
                e.pos + side_v * rx,
            ]) {
                stroke(pm, &path, pal.outline, fade, 1.2 * k.sqrt());
            }
            continue;
        }
        let ry = ry * (1.0 - closed);
        let Some(ball) = ellipse(e.pos, rx, ry.max(0.5), roll) else {
            continue;
        };
        fill(pm, &ball, pal.eye, fade);
        if pose.dizzy > 0.5 {
            // Chóng mặt: mắt xoáy ốc quay tròn thay cho con ngươi.
            if let Some(path) = spiral(e.pos, rx.min(ry) * 0.9, pose.time * 8.0 * side) {
                stroke(pm, &path, pal.pupil, fade, 0.8 * k.sqrt());
            }
            stroke(pm, &ball, pal.outline, fade, 1.0 * k.sqrt());
            continue;
        }
        // Con ngươi dọc, nở tròn khi giật mình hoặc đang rình.
        let round = pose.startle.max(pose.crouch);
        let look_dir = V2::new(pose.look.x, pose.look.y) * (0.6 * k);
        let pupil_w = rx * (0.38 + 0.35 * round);
        let pupil_h = ry * (0.82 - 0.1 * round);
        if let Some(p) = ellipse(e.pos + look_dir, pupil_w, pupil_h.max(0.4), roll) {
            fill(pm, &p, pal.pupil, fade);
        }
        let glint = e.pos + look_dir + V2::new(-rx * 0.35, -ry * 0.4);
        if let Some(p) = ellipse(glint, 0.8 * k, 0.8 * k, 0.0) {
            fill(pm, &p, [255, 255, 255], fade * 0.9);
        }
        stroke(pm, &ball, pal.outline, fade, 1.0 * k.sqrt());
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

fn draw_accessory(pm: &mut Pixmap, s: &Skeleton, look: &Appearance, f: &Frame, facing: f32) {
    let k = f.scale;
    let c = look.accessory_color;
    let outline = look.palette.outline;
    let (fwd, left, up) = s.head_basis();
    // Vòng cổ: nằm giữa cổ và đầu.
    let collar = s.neck.lerp(s.head, 0.3);
    let across = |w: f32| {
        [
            f.to_screen(collar + left * w),
            f.to_screen(collar + fwd * (w * 0.7) - up * 1.5),
            f.to_screen(collar - left * w),
        ]
    };
    match look.accessory {
        Accessory::None => {}
        Accessory::Bell | Accessory::Scarf => {
            let scarf = look.accessory == Accessory::Scarf;
            let pts = across(if scarf { 7.5 } else { 6.5 });
            if let Some(path) = line(&pts) {
                let w = if scarf { 4.6 } else { 2.2 } * k;
                stroke(pm, &path, outline, 1.0, w + 1.6 * k.sqrt());
                stroke(pm, &path, c, 1.0, w);
            }
            if facing > -0.3 {
                let front = f.to_screen(collar + fwd * 5.0 - up * 3.0);
                if scarf {
                    let tail_end = f.to_screen(collar + fwd * 3.0 - up * 11.0 - left * 2.0);
                    if let Some(path) = line(&[front, tail_end]) {
                        stroke(pm, &path, outline, 1.0, 4.6 * k);
                        stroke(pm, &path, c, 1.0, 3.2 * k);
                    }
                } else if let Some(bell) =
                    ellipse(front + V2::new(0.0, 1.8 * k), 2.4 * k, 2.4 * k, 0.0)
                {
                    fill(pm, &bell, [246, 200, 80], 1.0);
                    stroke(pm, &bell, outline, 1.0, 0.9 * k.sqrt());
                }
            }
        }
        Accessory::Bow | Accessory::Flower => {
            // Cài ở gốc tai bên gần người xem.
            let side = if left.dot(f.cam.toward_viewer()) >= 0.0 {
                1.0
            } else {
                -1.0
            };
            let spot =
                s.head + (fwd * -0.3 + left * (0.5 * side) + up * 0.85).normalize_or(up) * HEAD_R;
            let p = f.to_screen(spot);
            if look.accessory == Accessory::Bow {
                for dx in [-1.0, 1.0] {
                    if let Some(path) = line(&[
                        p,
                        p + V2::new(3.6 * dx, -2.2) * k,
                        p + V2::new(3.6 * dx, 2.2) * k,
                    ]) {
                        fill(pm, &path, c, 1.0);
                        stroke(pm, &path, outline, 1.0, 0.9 * k.sqrt());
                    }
                }
                if let Some(knot) = ellipse(p, 1.2 * k, 1.2 * k, 0.0) {
                    fill(pm, &knot, c, 1.0);
                    stroke(pm, &knot, outline, 1.0, 0.8 * k.sqrt());
                }
            } else {
                for i in 0..5 {
                    let a = i as f32 * std::f32::consts::TAU / 5.0;
                    let q = p + V2::new(a.cos(), a.sin()) * (2.0 * k);
                    if let Some(petal) = ellipse(q, 1.7 * k, 1.7 * k, 0.0) {
                        fill(pm, &petal, c, 1.0);
                        stroke(pm, &petal, outline, 0.8, 0.7 * k.sqrt());
                    }
                }
                if let Some(mid) = ellipse(p, 1.2 * k, 1.2 * k, 0.0) {
                    fill(pm, &mid, [250, 210, 90], 1.0);
                }
            }
        }
    }
}
