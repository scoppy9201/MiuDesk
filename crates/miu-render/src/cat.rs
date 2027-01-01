//! Hình chú mèo nhìn nghiêng 3/4, mặt hướng sang phải (+x).
//! Gốc toạ độ là điểm giữa hai chân trên mặt đất, trục y hướng xuống.

use std::f32::consts::PI;

use miu_core::Pose;
use miu_core::math::lerp;
use tiny_skia::{
    FillRule, LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

use crate::palette::{Palette, Rgb};

const OUTLINE: f32 = 2.2;

#[derive(Clone, Copy)]
struct P {
    x: f32,
    y: f32,
}

fn p(x: f32, y: f32) -> P {
    P { x, y }
}

fn mix(a: P, b: P, t: f32) -> P {
    p(lerp(a.x, b.x, t), lerp(a.y, b.y, t))
}

fn paint(c: Rgb, a: u8) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color_rgba8(c[0], c[1], c[2], a);
    paint.anti_alias = true;
    paint
}

fn stroke(width: f32) -> Stroke {
    Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    }
}

fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32) -> Option<Path> {
    Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry * 2.0).and_then(PathBuilder::from_oval)
}

fn fill(pm: &mut Pixmap, path: &Path, c: Rgb, a: u8, ts: Transform, mask: Option<&Mask>) {
    pm.fill_path(path, &paint(c, a), FillRule::Winding, ts, mask);
}

fn line(pm: &mut Pixmap, path: &Path, c: Rgb, a: u8, w: f32, ts: Transform) {
    pm.stroke_path(path, &paint(c, a), &stroke(w), ts, None);
}

/// Hình đặc có viền.
fn blob(pm: &mut Pixmap, path: Option<Path>, fill_c: Rgb, outline: Rgb, ts: Transform) {
    if let Some(path) = path {
        fill(pm, &path, fill_c, 255, ts, None);
        line(pm, &path, outline, 255, OUTLINE, ts);
    }
}

/// Nét dày có viền, dùng cho chân và đuôi.
fn limb(pm: &mut Pixmap, path: &Path, width: f32, c: Rgb, outline: Rgb, ts: Transform) {
    line(pm, path, outline, 255, width + OUTLINE * 2.0, ts);
    line(pm, path, c, 255, width, ts);
}

fn mask_of(pm: &Pixmap, path: &Path, ts: Transform) -> Option<Mask> {
    let mut mask = Mask::new(pm.width(), pm.height())?;
    mask.fill_path(path, FillRule::Winding, true, ts);
    Some(mask)
}

struct Body {
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    tilt_deg: f32,
}

impl Body {
    /// Đổi điểm trong hệ toạ độ thân (đã xoay) ra toạ độ mèo.
    fn at(&self, lx: f32, ly: f32) -> P {
        let (s, c) = self.tilt_deg.to_radians().sin_cos();
        p(self.cx + lx * c - ly * s, self.cy + lx * s + ly * c)
    }
}

pub fn draw(pm: &mut Pixmap, pose: &Pose, pal: &Palette, base: Transform, scale: f32) {
    let g = pose.gait;
    let run = pose.run;
    let sit = pose.sit * (1.0 - pose.sleep);
    let sl = pose.sleep;
    let st = pose.startle;
    let ph = pose.gait_phase;
    let breath = pose.breath.sin();
    let puff = 3.0 * st;

    let bob = -((ph * 2.0).sin().abs() * 2.5 * g * (1.0 - run) + ph.sin() * 4.0 * run);
    let body = Body {
        cx: lerp(lerp(0.0, 2.0, sl), -8.0, sit),
        cy: lerp(lerp(-38.0, -22.0, sl), -40.0, sit) + bob - 7.0 * st,
        rx: lerp(38.0 + 5.0 * run, 34.0, sl.max(sit * 0.7)) + puff,
        ry: lerp(19.0 + breath * 0.5, 17.0 + breath * 1.2, sl) + puff * 0.7,
        tilt_deg: -40.0 * sit + run * ph.cos() * 5.0,
    };
    let body_ts = base
        .pre_translate(body.cx, body.cy)
        .pre_rotate(body.tilt_deg);
    let body_path = ellipse(0.0, 0.0, body.rx, body.ry);

    // Bóng đổ.
    if let Some(shadow) = ellipse(body.cx, 0.0, lerp(36.0, 44.0, sl) - 8.0 * run, 4.5) {
        fill(pm, &shadow, [0, 0, 0], 38, base, None);
    }

    // Đuôi: đứng/đi → cong chữ S, chạy → duỗi ngang, ngồi/ngủ → vòng ra trước.
    let wave = pose.tail_phase.sin();
    let root = body.at(-body.rx * 0.9, -body.ry * 0.25);
    let tail = {
        let up = [
            p(-20.0, -6.0),
            p(-30.0 + wave * 5.0, -34.0),
            p(-16.0 + wave * 12.0, -50.0),
        ];
        let dash = [
            p(-20.0, -2.0),
            p(-36.0, -10.0 + wave * 3.0),
            p(-50.0, -14.0 + wave * 5.0),
        ];
        let curl = [p(-16.0, 12.0), p(-4.0, 22.0), p(22.0 + wave * 3.0, 20.0)];
        let wrap = [p(-14.0, 14.0), p(10.0, 24.0), p(48.0 + wave * 2.0, 18.0)];
        let spike = [p(-6.0, -20.0), p(-6.0, -40.0), p(-2.0 + wave * 3.0, -60.0)];
        let mut pts = [root; 3];
        for i in 0..3 {
            let a = mix(up[i], dash[i], run);
            let a = mix(a, curl[i], sit);
            let a = mix(a, wrap[i], sl);
            let a = mix(a, spike[i], st);
            pts[i] = p(root.x + a.x, (root.y + a.y).min(-4.0));
        }
        let mut pb = PathBuilder::new();
        pb.move_to(root.x, root.y);
        pb.cubic_to(pts[0].x, pts[0].y, pts[1].x, pts[1].y, pts[2].x, pts[2].y);
        pb.finish()
    };
    let tail_w = 10.0 + puff * 1.5;
    let tail_in_front = sl > 0.5;
    if let (Some(tail), false) = (&tail, tail_in_front) {
        limb(pm, tail, tail_w, pal.fur, pal.outline, base);
    }

    // Chân: trot khi đi, phi nước đại khi chạy.
    let legs = [
        // (điểm hông trên thân, pha trot, pha phi, phía trước, phía gần)
        (-0.62, PI, PI + 0.4, false, false),
        (0.58, 0.0, 0.4, true, false),
        (-0.62, 0.0, PI, false, true),
        (0.58, PI, 0.0, true, true),
    ];
    let leg_visible = (1.0 - sl * 1.6).clamp(0.0, 1.0);
    let draw_leg = |pm: &mut Pixmap, i: usize| {
        let (hx, trot, gallop, front, near) = legs[i];
        if leg_visible <= 0.0 || (!front && sit > 0.5) {
            return;
        }
        let shift = if near { 0.0 } else { -5.0 };
        let hip = body.at(body.rx * hx + shift, body.ry * 0.35);
        let off = lerp(trot, gallop, run);
        let swing = (ph + off).sin() * (12.0 * g + 10.0 * run);
        let lift = (ph + off).cos().max(0.0) * (7.0 * g + 7.0 * run);
        let splay = if front { 2.0 } else { -2.0 };
        let mut foot = p(hip.x + splay + swing, -3.0 - lift - 6.0 * st);
        if front {
            foot = mix(foot, p(hip.x + 3.0, -3.0), sit);
        }
        foot = mix(foot, hip, 1.0 - leg_visible);
        let (c, w) = if near {
            (pal.fur, 9.0)
        } else {
            (pal.fur_shade, 8.0)
        };
        let mut pb = PathBuilder::new();
        pb.move_to(hip.x, hip.y);
        pb.line_to(foot.x, foot.y);
        if let Some(path) = pb.finish() {
            limb(pm, &path, w, c, pal.outline, base);
        }
        let paw = if near {
            pal.cream
        } else {
            shade(pal.cream, 0.9)
        };
        blob(
            pm,
            ellipse(foot.x + 1.5, foot.y, 5.5, 4.2),
            paw,
            pal.outline,
            base,
        );
    };
    draw_leg(pm, 0);
    draw_leg(pm, 1);

    // Thân, bụng và vằn (cắt theo hình thân).
    if let Some(bp) = &body_path {
        fill(pm, bp, pal.fur, 255, body_ts, None);
        let mask = mask_of(pm, bp, body_ts);
        if let Some(belly) = ellipse(
            body.rx * 0.12,
            body.ry * 0.75,
            body.rx * 0.7,
            body.ry * 0.55,
        ) {
            fill(pm, &belly, pal.cream, 255, body_ts, mask.as_ref());
        }
        for i in 0..3 {
            let x = -body.rx * 0.5 + i as f32 * body.rx * 0.3;
            let mut pb = PathBuilder::new();
            pb.move_to(x, -body.ry - 2.0);
            pb.quad_to(x - 2.0, -body.ry * 0.55, x - 6.0, -body.ry * 0.2);
            if let (Some(path), Some(mask)) = (pb.finish(), &mask) {
                let sp = paint(pal.stripe, 255);
                pm.stroke_path(&path, &sp, &stroke(4.5), body_ts, Some(mask));
            }
        }
        line(pm, bp, pal.outline, 255, OUTLINE, body_ts);
    }

    // Đùi sau khi ngồi.
    if sit > 0.05 {
        let haunch = body.at(-body.rx * 0.45, body.ry * 0.25);
        let a = (sit * 255.0) as u8;
        if let Some(h) = ellipse(haunch.x, haunch.y + 4.0 * sit, 16.0, 14.0) {
            fill(pm, &h, pal.fur, a, base, None);
            line(pm, &h, pal.outline, a, OUTLINE, base);
        }
        if let Some(paw) = ellipse(haunch.x + 14.0, -3.0, 6.5, 4.2) {
            fill(pm, &paw, pal.cream, a, base, None);
            line(pm, &paw, pal.outline, a, OUTLINE, base);
        }
    }

    draw_leg(pm, 2);
    draw_leg(pm, 3);

    if let (Some(tail), true) = (&tail, tail_in_front) {
        limb(pm, tail, tail_w, pal.fur, pal.outline, base);
    }

    // Đầu: dựng thẳng, gắn ở cổ; khi ngủ gục xuống chân trước.
    let neck = body.at(body.rx * 0.78, -body.ry * 0.55);
    let awake_head = p(neck.x + 8.0, neck.y - 14.0 - 3.0 * st);
    let sleep_head = p(body.cx + body.rx * 0.72, -20.0);
    let head = mix(awake_head, sleep_head, sl);
    let idle_tilt = (pose.time * 0.9).sin() * 3.0 * (1.0 - g);
    let tilt = idle_tilt + 12.0 * sl - 4.0 * run;
    let head_ts = base.pre_translate(head.x, head.y).pre_rotate(tilt);
    draw_head(pm, pose, pal, head_ts);

    // Chữ z bay lên khi ngủ; vẽ không lật để khỏi thành chữ s.
    if sl > 0.7 {
        let (tx, ty) = base.map_point_pair(head.x, head.y);
        for i in 0..3 {
            let t = (pose.time * 0.45 + i as f32 / 3.0).fract();
            let size = 4.0 + t * 5.0;
            let a = ((t * PI).sin() * 230.0 * (sl - 0.7) / 0.3) as u8;
            let zx = tx + (14.0 + t * 20.0) * scale;
            let zy = ty + (-26.0 - t * 34.0) * scale;
            let zt = Transform::from_row(scale, 0.0, 0.0, scale, zx, zy);
            let mut pb = PathBuilder::new();
            pb.move_to(0.0, 0.0);
            pb.line_to(size, 0.0);
            pb.line_to(0.0, size);
            pb.line_to(size, size);
            if let Some(z) = pb.finish() {
                line(pm, &z, pal.outline, a, 2.0, zt);
            }
        }
    }
}

trait MapPair {
    fn map_point_pair(&self, x: f32, y: f32) -> (f32, f32);
}

impl MapPair for Transform {
    fn map_point_pair(&self, x: f32, y: f32) -> (f32, f32) {
        (
            self.sx * x + self.kx * y + self.tx,
            self.ky * x + self.sy * y + self.ty,
        )
    }
}

fn shade(c: Rgb, k: f32) -> Rgb {
    c.map(|v| (v as f32 * k) as u8)
}

/// Vẽ đầu mèo quanh gốc toạ độ của `ts`.
pub fn draw_head(pm: &mut Pixmap, pose: &Pose, pal: &Palette, ts: Transform) {
    let st = pose.startle;
    let sl = pose.sleep;
    let twitch = ((pose.time * 0.7).sin().max(0.92) - 0.92) * 40.0;

    // Tai sau rồi tai trước, vẽ trước để đầu che phần chân tai.
    for (cx, c) in [(-9.0, pal.fur_shade), (9.0, pal.fur)] {
        let tip_y = -36.0 - 4.0 * st + 7.0 * sl;
        let tip = p(cx - 1.0 + if cx > 0.0 { twitch } else { 0.0 }, tip_y);
        let ear = |k: f32| {
            let b1 = p(cx - 11.0 * k, -10.0);
            let b2 = p(cx + 10.0 * k, -12.0);
            let t = mix(p(cx, -12.0), tip, k);
            let mut pb = PathBuilder::new();
            pb.move_to(b1.x, b1.y);
            pb.quad_to(cx - 9.0 * k, lerp(-12.0, -30.0, k), t.x, t.y);
            pb.quad_to(cx + 7.0 * k, lerp(-12.0, -28.0, k), b2.x, b2.y);
            pb.close();
            pb.finish()
        };
        blob(pm, ear(1.0), c, pal.outline, ts);
        if let Some(inner) = ear(0.6) {
            fill(pm, &inner, pal.inner_ear, 255, ts, None);
        }
    }

    let head = ellipse(0.0, 0.0, 24.0 + st * 1.5, 21.0 + st * 1.5);
    if let Some(hp) = &head {
        fill(pm, hp, pal.fur, 255, ts, None);
        let mask = mask_of(pm, hp, ts);
        // Vằn trán.
        for (x, len) in [(-5.0, 7.0), (1.0, 9.0), (7.0, 7.0)] {
            let mut pb = PathBuilder::new();
            pb.move_to(x, -22.0);
            pb.line_to(x + 0.5, -22.0 + len);
            if let (Some(path), Some(mask)) = (pb.finish(), &mask) {
                pm.stroke_path(&path, &paint(pal.stripe, 255), &stroke(3.0), ts, Some(mask));
            }
        }
        if let Some(muzzle) = ellipse(12.0, 8.0, 11.0, 7.5) {
            fill(pm, &muzzle, pal.cream, 255, ts, mask.as_ref());
        }
        line(pm, hp, pal.outline, 255, OUTLINE, ts);
    }

    // Má hồng.
    if let Some(b) = ellipse(3.0, 7.0, 4.5, 2.6) {
        fill(pm, &b, pal.blush, 110, ts, None);
    }

    // Mắt: mắt xa nhỏ hơn chút để có chiều sâu.
    let open = (1.0 - pose.blink).clamp(0.0, 1.0);
    let look = (
        pose.look.x.clamp(-1.0, 1.0) * pose.facing.signum(),
        pose.look.y.clamp(-1.0, 1.0),
    );
    for (ex, ey, k) in [(0.0, -3.0, 0.88), (14.0, -2.0, 1.0)] {
        let big = 1.0 + 0.25 * st;
        let (rx, ry) = (4.4 * k * big, 5.6 * k * big);
        if open < 0.25 {
            let mut pb = PathBuilder::new();
            pb.move_to(ex - rx, ey);
            pb.quad_to(ex, ey + 3.5, ex + rx, ey);
            if let Some(path) = pb.finish() {
                line(pm, &path, pal.outline, 255, 1.8, ts);
            }
            continue;
        }
        let ry = ry * open;
        blob(pm, ellipse(ex, ey, rx, ry), pal.eye, pal.outline, ts);
        let (px, py) = (ex + look.0 * 1.4, ey + look.1 * 1.4 * open);
        let pupil_w = rx * lerp(0.6, 0.38, st);
        if let Some(pp) = ellipse(px, py, pupil_w, ry * 0.8) {
            fill(pm, &pp, pal.pupil, 255, ts, None);
        }
        if let Some(hl) = PathBuilder::from_circle(px + rx * 0.3, py - ry * 0.35, 1.6 * k) {
            fill(pm, &hl, [255, 255, 255], 255, ts, None);
        }
    }

    // Mũi và miệng.
    let mut pb = PathBuilder::new();
    pb.move_to(19.0, 2.0);
    pb.line_to(25.0, 2.0);
    pb.quad_to(23.0, 5.5, 22.0, 5.5);
    pb.quad_to(21.0, 5.5, 19.0, 2.0);
    pb.close();
    if let Some(nose) = pb.finish() {
        fill(pm, &nose, pal.nose, 255, ts, None);
        line(pm, &nose, pal.outline, 255, 1.2, ts);
    }
    if st > 0.4 {
        if let Some(m) = ellipse(22.0, 10.0, 2.6, 3.0 * st) {
            fill(pm, &m, pal.outline, 255, ts, None);
        }
    } else {
        let mut pb = PathBuilder::new();
        pb.move_to(22.0, 5.5);
        pb.line_to(22.0, 7.5);
        pb.move_to(18.5, 8.0);
        pb.quad_to(20.3, 10.5, 22.0, 7.5);
        pb.quad_to(23.7, 10.5, 25.5, 8.0);
        if let Some(mouth) = pb.finish() {
            line(pm, &mouth, pal.outline, 255, 1.4, ts);
        }
    }

    // Ria.
    let mut pb = PathBuilder::new();
    for (y0, y1) in [(6.0, 3.0), (8.5, 9.5)] {
        pb.move_to(26.0, y0);
        pb.line_to(38.0, y1);
    }
    if let Some(w) = pb.finish() {
        line(pm, &w, pal.outline, 150, 1.0, ts);
    }
}
