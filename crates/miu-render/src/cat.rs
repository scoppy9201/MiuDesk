//! Hình chú mèo nhìn nghiêng 3/4, mặt hướng sang phải (+x).
//! Gốc toạ độ là điểm giữa hai chân trên mặt đất, trục y hướng xuống.

use std::f32::consts::PI;

use miu_core::Pose;
use miu_core::math::lerp;
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap,
    Point, RadialGradient, Rect, Shader, SpreadMode, Stroke, Transform,
};

use crate::appearance::{Accessory, Appearance, Pattern};
use crate::palette::Rgb;

const OUTLINE: f32 = 2.0;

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

pub fn draw(pm: &mut Pixmap, pose: &Pose, cat: &Appearance, ground: Transform, scale: f32) {
    let pal = &cat.palette;
    // Khi nhảy vồ cả thân nhấc lên, bóng vẫn nằm dưới đất.
    let hop = pose.hop;
    let base = ground.pre_translate(0.0, -26.0 * hop);
    let cr = pose.crouch;
    let gr = pose.groom;
    let g = pose.gait;
    let run = pose.run;
    let sit = pose.sit * (1.0 - pose.sleep);
    let sl = pose.sleep;
    let st = pose.startle;
    let ph = pose.gait_phase;
    let breath = pose.breath.sin();
    let puff = 3.0 * st;

    // Nhún lên xuống mỗi bước; khi chạy thì cả thân dập dềnh theo nhịp phi.
    let bob =
        -((ph * 2.0).sin().abs() * 2.0 * g * (1.0 - run) + (ph.sin() * 0.5 + 0.5) * 5.0 * run);
    let stretch = run * (ph.cos() * 0.08);
    let body = Body {
        // Phục người: hạ thấp, chúi đầu, ngoáy mông.
        cx: lerp(lerp(-2.0, 0.0, sl), -8.0, sit) + (pose.time * 22.0).sin() * 1.8 * cr,
        cy: lerp(lerp(-34.0, -19.0, sl), -34.0, sit) + bob - 7.0 * st + 9.0 * cr,
        rx: (0.5 + 0.5 * cat.chubby)
            * (lerp(31.0 + 4.0 * run, 30.0, sl.max(sit * 0.6)) + puff)
            * (1.0 + stretch + 0.12 * hop),
        ry: cat.chubby
            * (lerp(18.0 + breath * 0.5, 16.5 + breath * 1.1, sl) + puff * 0.7)
            * (1.0 - stretch * 0.6),
        tilt_deg: -42.0 * sit + run * ph.cos() * 6.0 + pose.lean * (1.0 - sit) + 9.0 * cr
            - 10.0 * hop,
    };
    let body_ts = base
        .pre_translate(body.cx, body.cy)
        .pre_rotate(body.tilt_deg);
    let body_path = ellipse(0.0, 0.0, body.rx, body.ry);

    // Bóng đổ mềm.
    if let Some(shadow) = ellipse(
        body.cx,
        -1.0,
        (lerp(32.0, 40.0, sl) - 6.0 * run - bob * 0.6) * (1.0 - 0.35 * hop),
        4.0,
    ) {
        fill(pm, &shadow, [40, 20, 10], 34, ground, None);
    }

    // Đuôi: đứng/đi → cong chữ S, chạy → duỗi ngang, ngồi/ngủ → vòng ra trước.
    let wave = pose.tail_phase.sin();
    let swing = pose.tail_swing;
    let root = body.at(-body.rx * 0.88, -body.ry * 0.2);
    let tail_pts = {
        let up = [
            p(-18.0, -4.0),
            p(-30.0 + wave * 5.0, -30.0),
            p(-14.0 + wave * 12.0, -48.0),
        ];
        let dash = [
            p(-18.0, -2.0),
            p(-34.0, -10.0 + wave * 3.0),
            p(-48.0, -16.0 + wave * 5.0),
        ];
        let curl = [p(-14.0, 12.0), p(-2.0, 22.0), p(22.0 + wave * 3.0, 20.0)];
        let wrap = [p(-12.0, 12.0), p(10.0, 20.0), p(44.0 + wave * 2.0, 14.0)];
        let spike = [p(-6.0, -18.0), p(-6.0, -38.0), p(-2.0 + wave * 3.0, -56.0)];
        let mut pts = [root; 3];
        for i in 0..3 {
            let a = mix(up[i], dash[i], run);
            let a = mix(a, curl[i], sit);
            let a = mix(a, wrap[i], sl);
            let a = mix(a, spike[i], st);
            let low = [
                p(-18.0, 2.0),
                p(-34.0, -2.0 + wave * 6.0),
                p(-48.0, -4.0 + wave * 10.0),
            ];
            let a = mix(a, low[i], cr);
            let a = p(a.x * cat.tail_length, a.y * cat.tail_length);
            let k = (i + 1) as f32 / 3.0 * (1.0 - sl) * (1.0 - sit);
            pts[i] = p(
                root.x + a.x + swing * 16.0 * k,
                (root.y + a.y + swing.abs() * 6.0 * k).min(-4.0),
            );
        }
        pts
    };
    let tail_w = 9.5 + puff * 1.5;
    let tail_in_front = sl > 0.5;
    if !tail_in_front {
        draw_tail(pm, root, &tail_pts, tail_w, cat, base);
    }

    // Chân: trot khi đi, phi nước đại khi chạy.
    let legs = [
        // (điểm hông trên thân, pha trot, pha phi, phía trước, phía gần)
        (-0.58, PI, PI + 0.4, false, false),
        (0.55, 0.0, 0.4, true, false),
        (-0.58, 0.0, PI, false, true),
        (0.55, PI, 0.0, true, true),
    ];
    let leg_visible = (1.0 - sl * 1.6).clamp(0.0, 1.0);
    // Đầu to kiểu chibi, gắn ở cổ; đầu trễ nhịp nhẹ so với thân; khi ngủ gục xuống.
    let neck = body.at(body.rx * 0.72, -body.ry * 0.55);
    let head_bob = bob * 0.6;
    let awake_head = p(
        neck.x + 9.0,
        neck.y - 16.0 - 3.0 * st - head_bob * 0.3 + 5.0 * cr + 4.0 * gr,
    );
    let sleep_head = p(body.cx + body.rx * 0.8, -21.0);
    let head = mix(awake_head, sleep_head, sl);
    let idle_tilt = (pose.time * 0.9).sin() * 3.0 * (1.0 - g) * (1.0 - gr);
    let head_tilt =
        idle_tilt + 12.0 * sl - 4.0 * run + pose.lean * 0.5 - 12.0 * pose.yawn + 16.0 * gr;
    // Chân trước phía gần đưa lên miệng khi liếm.
    let lick = (pose.time * 9.0).sin();
    let paw_at_mouth = p(head.x + 12.0 + lick * 1.5, head.y + 20.0 + lick * 2.0);

    let draw_leg = |pm: &mut Pixmap, i: usize| {
        let (hx, trot, gallop, front, near) = legs[i];
        if leg_visible <= 0.0 || (!front && sit > 0.5) {
            return;
        }
        let shift = if near { 0.0 } else { -6.0 };
        let hip = body.at(body.rx * hx + shift, body.ry * 0.3);
        let off = lerp(trot, gallop, run);
        let swing = (ph + off).sin() * (10.0 * g + 10.0 * run);
        let lift = (ph + off).cos().max(0.0) * (6.0 * g + 7.0 * run);
        let splay = if front { 1.5 } else { -1.5 };
        let mut foot = p(hip.x + splay + swing, -4.0 - lift - 6.0 * st);
        if front {
            foot = mix(foot, p(hip.x + 3.0, -4.0), sit);
        }
        if front && near {
            foot = mix(foot, paw_at_mouth, gr);
        }
        foot = mix(foot, hip, 1.0 - leg_visible);
        let (c, w) = if near {
            (pal.fur, 10.5)
        } else {
            (pal.fur_shade, 9.5)
        };
        let mut pb = PathBuilder::new();
        pb.move_to(hip.x, hip.y);
        pb.line_to(foot.x, foot.y);
        if let Some(path) = pb.finish() {
            limb(pm, &path, w, c, pal.outline, base);
        }
        // Đùi sau to hơn cho dáng tròn trịa; chỉ viền nửa dưới phía sau để liền với thân.
        if !front {
            let (tx, ty, rx, ry) = (hip.x + 1.0, hip.y + 1.0, 11.5, 12.5);
            if let Some(thigh) = ellipse(tx, ty, rx, ry) {
                fill(pm, &thigh, c, 255, base, None);
            }
            let mut pb = PathBuilder::new();
            for i in 0..=12 {
                let a = (70.0 + i as f32 * 10.0f32).to_radians();
                let (x, y) = (tx + rx * a.cos(), ty + ry * a.sin());
                if i == 0 {
                    pb.move_to(x, y)
                } else {
                    pb.line_to(x, y)
                }
            }
            if let Some(arc) = pb.finish() {
                line(pm, &arc, pal.outline, 255, OUTLINE, base);
            }
        }
        let paw = if near {
            cat.paw_color
        } else {
            shade(cat.paw_color, 0.88)
        };
        blob(
            pm,
            ellipse(foot.x + 1.5, foot.y + 0.5, 6.2, 4.6),
            paw,
            pal.outline,
            base,
        );
    };
    draw_leg(pm, 0);
    draw_leg(pm, 1);

    // Thân: tô chuyển màu, bụng và vằn cắt theo hình thân.
    if let Some(bp) = &body_path {
        let light = lighten(pal.fur, 0.18);
        let grad = RadialGradient::new(
            Point::from_xy(-body.rx * 0.2, -body.ry * 0.9),
            Point::from_xy(-body.rx * 0.2, -body.ry * 0.9),
            body.rx * 1.6,
            vec![
                GradientStop::new(0.0, color(light)),
                GradientStop::new(0.55, color(pal.fur)),
                GradientStop::new(1.0, color(pal.fur_shade)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        );
        fill_shader(pm, bp, grad, pal.fur, body_ts, None);
        let mask = mask_of(pm, bp, body_ts);
        let belly_k = if cat.pattern == Pattern::Tuxedo {
            1.35
        } else {
            1.0
        };
        let (brx, bry) = (body.rx * 0.72 * belly_k, body.ry * 0.55 * belly_k);
        if let Some(belly) = ellipse(body.rx * 0.1, body.ry * 0.8, brx, bry) {
            fill(pm, &belly, pal.cream, 255, body_ts, mask.as_ref());
        }
        // Mảng màu tam thể.
        for patch in &cat.patches {
            let (px, py) = (patch.x * body.rx, patch.y * body.ry);
            let (rx, ry) = (patch.size * body.rx * 0.6, patch.size * body.ry * 0.9);
            if let Some(e) = ellipse(px, py, rx, ry) {
                fill(pm, &e, patch.color, 255, body_ts, mask.as_ref());
            }
        }
        // Mèo Xiêm: phần hông sau sẫm dần.
        if cat.pattern == Pattern::Points {
            let shade_path = ellipse(-body.rx * 0.95, 0.0, body.rx * 0.5, body.ry * 1.3);
            if let Some(e) = shade_path {
                fill(pm, &e, cat.tail_color, 90, body_ts, mask.as_ref());
            }
        }
        let stripes = if cat.pattern == Pattern::Tabby { 3 } else { 0 };
        for i in 0..stripes {
            let x = -body.rx * 0.5 + i as f32 * body.rx * 0.32;
            let mut pb = PathBuilder::new();
            pb.move_to(x, -body.ry - 2.0);
            pb.quad_to(x - 2.0, -body.ry * 0.6, x - 5.0, -body.ry * 0.3);
            if let (Some(path), Some(mask)) = (pb.finish(), &mask) {
                let sp = paint(pal.stripe, 220);
                pm.stroke_path(&path, &sp, &stroke(4.0), body_ts, Some(mask));
            }
        }
        line(pm, bp, pal.outline, 255, OUTLINE, body_ts);
    }

    // Đùi sau khi ngồi.
    if sit > 0.05 {
        let haunch = body.at(-body.rx * 0.42, body.ry * 0.3);
        let a = (sit * 255.0) as u8;
        if let Some(h) = ellipse(haunch.x, haunch.y + 4.0 * sit, 15.0, 13.5) {
            fill(pm, &h, pal.fur, a, base, None);
            line(pm, &h, pal.outline, a, OUTLINE, base);
        }
        if let Some(paw) = ellipse(haunch.x + 13.0, -4.0, 7.0, 4.6) {
            fill(pm, &paw, cat.paw_color, a, base, None);
            line(pm, &paw, pal.outline, a, OUTLINE, base);
        }
    }

    draw_leg(pm, 2);
    draw_leg(pm, 3);

    if tail_in_front {
        draw_tail(pm, root, &tail_pts, tail_w, cat, base);
    }

    let head_ts = base.pre_translate(head.x, head.y).pre_rotate(head_tilt);
    draw_head(pm, pose, cat, head_ts);

    // Chữ z bay lên khi ngủ; vẽ không lật để khỏi thành chữ s.
    if sl > 0.7 {
        let (tx, ty) = base.map_point_pair(head.x, head.y);
        for i in 0..3 {
            let t = (pose.time * 0.45 + i as f32 / 3.0).fract();
            let size = 4.0 + t * 5.0;
            let a = ((t * PI).sin() * 230.0 * (sl - 0.7) / 0.3) as u8;
            let zx = tx + (16.0 + t * 20.0) * scale;
            let zy = ty + (-30.0 - t * 34.0) * scale;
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

/// Đuôi thon dần về ngọn, có khoanh vằn.
#[allow(clippy::needless_range_loop)] // cần chỉ số để lấy pháp tuyến hai bên
fn draw_tail(
    pm: &mut Pixmap,
    root: P,
    pts: &[P; 3],
    width: f32,
    cat: &Appearance,
    base: Transform,
) {
    let pal = &cat.palette;
    const N: usize = 20;
    let at = |t: f32| {
        let u = 1.0 - t;
        let (a, b, c, d) = (root, pts[0], pts[1], pts[2]);
        p(
            u * u * u * a.x + 3.0 * u * u * t * b.x + 3.0 * u * t * t * c.x + t * t * t * d.x,
            u * u * u * a.y + 3.0 * u * u * t * b.y + 3.0 * u * t * t * c.y + t * t * t * d.y,
        )
    };
    let samples: Vec<P> = (0..=N).map(|i| at(i as f32 / N as f32)).collect();
    let half = |i: usize| width * 0.5 * (1.0 - 0.3 * i as f32 / N as f32);
    let normal = |i: usize| {
        let (a, b) = (samples[i.saturating_sub(1)], samples[(i + 1).min(N)]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len = dx.hypot(dy).max(1e-3);
        p(-dy / len, dx / len)
    };
    let mut pb = PathBuilder::new();
    for i in 0..=N {
        let (s, n, h) = (samples[i], normal(i), half(i));
        if i == 0 {
            pb.move_to(s.x + n.x * h, s.y + n.y * h);
        } else {
            pb.line_to(s.x + n.x * h, s.y + n.y * h);
        }
    }
    // Chóp tròn.
    let (tip, n, h) = (samples[N], normal(N), half(N));
    pb.quad_to(
        tip.x + n.y * h * 2.0,
        tip.y - n.x * h * 2.0,
        tip.x - n.x * h,
        tip.y - n.y * h,
    );
    for i in (0..=N).rev() {
        let (s, n, h) = (samples[i], normal(i), half(i));
        pb.line_to(s.x - n.x * h, s.y - n.y * h);
    }
    pb.close();
    if let Some(path) = pb.finish() {
        fill(pm, &path, cat.tail_color, 255, base, None);
        let mask = mask_of(pm, &path, base);
        // Khoanh vằn trên đuôi.
        let bands: &[f32] = if cat.pattern == Pattern::Tabby {
            &[0.45, 0.65, 0.85]
        } else {
            &[]
        };
        for &k in bands {
            let i = (k * N as f32) as usize;
            let (s, n, h) = (samples[i], normal(i), half(i) + 2.0);
            let mut sb = PathBuilder::new();
            sb.move_to(s.x + n.x * h, s.y + n.y * h);
            sb.line_to(s.x - n.x * h, s.y - n.y * h);
            if let (Some(band), Some(mask)) = (sb.finish(), &mask) {
                pm.stroke_path(
                    &band,
                    &paint(pal.stripe, 230),
                    &stroke(3.5),
                    base,
                    Some(mask),
                );
            }
        }
        line(pm, &path, pal.outline, 255, OUTLINE, base);
    }
}

fn color(c: Rgb) -> Color {
    Color::from_rgba8(c[0], c[1], c[2], 255)
}

fn lighten(c: Rgb, k: f32) -> Rgb {
    c.map(|v| (v as f32 + (255.0 - v as f32) * k) as u8)
}

fn fill_shader(
    pm: &mut Pixmap,
    path: &Path,
    shader: Option<Shader<'static>>,
    fallback: Rgb,
    ts: Transform,
    mask: Option<&Mask>,
) {
    match shader {
        Some(shader) => {
            let paint = Paint {
                shader,
                anti_alias: true,
                ..Paint::default()
            };
            pm.fill_path(path, &paint, FillRule::Winding, ts, mask);
        }
        None => fill(pm, path, fallback, 255, ts, mask),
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
pub fn draw_head(pm: &mut Pixmap, pose: &Pose, cat: &Appearance, ts: Transform) {
    let pal = &cat.palette;
    let st = pose.startle;
    let sl = pose.sleep;
    let twitch = ((pose.time * 0.7).sin().max(0.92) - 0.92) * 40.0;
    let (hrx, hry) = (27.0 + st * 1.5, 23.0 + st * 1.5);

    // Tai sau rồi tai trước, vẽ trước để đầu che phần chân tai.
    for (cx, c) in [(-11.0, shade(cat.ear_color, 0.88)), (10.0, cat.ear_color)] {
        let tip_y = -14.0 - 26.0 * cat.ear_size - 4.0 * st + 8.0 * sl;
        let tip = p(cx - 1.0 + if cx > 0.0 { twitch } else { 0.0 }, tip_y);
        let ear = |k: f32| {
            let b1 = p(cx - 12.0 * k, -11.0);
            let b2 = p(cx + 11.0 * k, -13.0);
            let t = mix(p(cx, -14.0), tip, k);
            let mut pb = PathBuilder::new();
            pb.move_to(b1.x, b1.y);
            pb.quad_to(cx - 10.0 * k, lerp(-14.0, -32.0, k), t.x, t.y);
            pb.quad_to(cx + 8.0 * k, lerp(-14.0, -30.0, k), b2.x, b2.y);
            pb.close();
            pb.finish()
        };
        blob(pm, ear(1.0), c, pal.outline, ts);
        if let Some(inner) = ear(0.58) {
            fill(pm, &inner, pal.inner_ear, 255, ts, None);
        }
    }

    // Má bông ở hai bên.
    let mut pb = PathBuilder::new();
    pb.move_to(-hrx + 3.0, 2.0);
    pb.line_to(-hrx - 4.0, 7.0);
    pb.line_to(-hrx + 1.0, 9.0);
    pb.line_to(-hrx - 2.0, 13.0);
    pb.line_to(-hrx + 6.0, 13.0);
    pb.close();
    blob(pm, pb.finish(), pal.fur, pal.outline, ts);

    let head = ellipse(0.0, 0.0, hrx, hry);
    if let Some(hp) = &head {
        let grad = RadialGradient::new(
            Point::from_xy(-6.0, -14.0),
            Point::from_xy(-6.0, -14.0),
            hrx * 1.7,
            vec![
                GradientStop::new(0.0, color(lighten(pal.fur, 0.22))),
                GradientStop::new(0.5, color(pal.fur)),
                GradientStop::new(1.0, color(pal.fur_shade)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        );
        fill_shader(pm, hp, grad, pal.fur, ts, None);
        let mask = mask_of(pm, hp, ts);
        // Vằn trán.
        let marks: &[(f32, f32)] = if cat.pattern == Pattern::Tabby {
            &[(-6.0, 8.0), (1.0, 10.0), (8.0, 8.0)]
        } else {
            &[]
        };
        for &(x, len) in marks {
            let mut pb = PathBuilder::new();
            pb.move_to(x, -24.0);
            pb.line_to(x + 0.5, -24.0 + len);
            if let (Some(path), Some(mask)) = (pb.finish(), &mask) {
                pm.stroke_path(&path, &paint(pal.stripe, 230), &stroke(3.2), ts, Some(mask));
            }
        }
        if let Some(patch) = cat.patches.get(1) {
            if let Some(e) = ellipse(-12.0, -12.0, 14.0, 12.0) {
                fill(pm, &e, patch.color, 255, ts, mask.as_ref());
            }
        }
        let muzzle = match cat.pattern {
            Pattern::Tuxedo => ellipse(11.0, 10.0, 15.0, 11.0),
            _ => ellipse(13.0, 10.0, 12.5, 8.5),
        };
        if cat.pattern == Pattern::Points {
            // Mặt nạ sẫm quanh mắt và mũi.
            if let Some(e) = ellipse(13.0, 4.0, 17.0, 14.0) {
                fill(pm, &e, cat.tail_color, 170, ts, mask.as_ref());
            }
        } else if let Some(m) = muzzle {
            fill(pm, &m, pal.cream, 255, ts, mask.as_ref());
        }
        line(pm, hp, pal.outline, 255, OUTLINE, ts);
    }

    // Má hồng.
    for (bx, by, r) in [(0.0, 9.0, 4.5), (22.0, 8.0, 3.0)] {
        if let Some(b) = ellipse(bx, by, r, r * 0.55) {
            fill(pm, &b, pal.blush, 120, ts, None);
        }
    }

    // Mắt to: mắt xa nhỏ hơn chút để có chiều sâu.
    let open = (1.0 - pose.blink).clamp(0.0, 1.0);
    let look = (
        pose.look.x.clamp(-1.0, 1.0) * pose.facing.signum(),
        pose.look.y.clamp(-1.0, 1.0),
    );
    for (ex, ey, k) in [(1.0, -2.0, 0.86), (16.0, -1.0, 1.0)] {
        let big = 1.0 + 0.2 * st;
        let (rx, ry) = (5.4 * k * big * cat.eye_size, 6.8 * k * big * cat.eye_size);
        if open < 0.25 {
            let mut pb = PathBuilder::new();
            pb.move_to(ex - rx, ey + 1.0);
            pb.quad_to(ex, ey + 4.5, ex + rx, ey + 1.0);
            if let Some(path) = pb.finish() {
                line(pm, &path, pal.outline, 255, 2.0, ts);
            }
            continue;
        }
        let ry = ry * open;
        if let Some(eye) = ellipse(ex, ey, rx, ry) {
            let grad = tiny_skia::LinearGradient::new(
                Point::from_xy(ex, ey - ry),
                Point::from_xy(ex, ey + ry),
                vec![
                    GradientStop::new(0.0, color(shade(pal.eye, 0.7))),
                    GradientStop::new(1.0, color(lighten(pal.eye, 0.35))),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            );
            fill_shader(pm, &eye, grad, pal.eye, ts, None);
            let (px, py) = (ex + look.0 * 1.5, ey + look.1 * 1.5 * open);
            let pupil_w = rx * lerp(0.62, 0.36, st);
            if let Some(pp) = ellipse(px, py, pupil_w, ry * 0.82) {
                let m = mask_of(pm, &eye, ts);
                fill(pm, &pp, pal.pupil, 255, ts, m.as_ref());
            }
            line(pm, &eye, pal.outline, 255, OUTLINE, ts);
            for (hx, hy, r) in [(0.35, -0.4, 2.1), (-0.3, 0.35, 1.0)] {
                if let Some(hl) = PathBuilder::from_circle(px + rx * hx, py + ry * hy, r * k) {
                    fill(pm, &hl, [255, 255, 255], 255, ts, None);
                }
            }
        }
    }

    // Mũi và miệng.
    let mut pb = PathBuilder::new();
    pb.move_to(22.5, 4.5);
    pb.line_to(28.5, 4.5);
    pb.quad_to(26.5, 8.0, 25.5, 8.0);
    pb.quad_to(24.5, 8.0, 22.5, 4.5);
    pb.close();
    if let Some(nose) = pb.finish() {
        fill(pm, &nose, pal.nose, 255, ts, None);
        line(pm, &nose, pal.outline, 255, 1.2, ts);
    }
    if pose.yawn > 0.25 {
        // Ngáp: miệng há to, thấy lưỡi hồng.
        let y = pose.yawn;
        if let Some(m) = ellipse(18.0, 12.5 + 3.0 * y, 2.5 + 3.0 * y, 2.0 + 6.0 * y) {
            fill(pm, &m, [120, 40, 48], 255, ts, None);
            line(pm, &m, pal.outline, 255, 1.4, ts);
            let mask = mask_of(pm, &m, ts);
            if let Some(tongue) = ellipse(18.0, 14.5 + 7.0 * y, 3.0 + 2.0 * y, 2.5 + 2.0 * y) {
                fill(pm, &tongue, pal.nose, 255, ts, mask.as_ref());
            }
        }
    } else if st > 0.4 {
        if let Some(m) = ellipse(25.5, 12.5, 2.8, 3.2 * st) {
            fill(pm, &m, pal.outline, 255, ts, None);
        }
    } else {
        let mut pb = PathBuilder::new();
        pb.move_to(25.5, 8.0);
        pb.line_to(25.5, 10.0);
        pb.move_to(22.0, 10.5);
        pb.quad_to(23.8, 13.0, 25.5, 10.0);
        pb.quad_to(27.2, 13.0, 29.0, 10.5);
        if let Some(mouth) = pb.finish() {
            line(pm, &mouth, pal.outline, 255, 1.4, ts);
        }
    }

    // Lưỡi thè ra khi liếm chân.
    if pose.groom > 0.5 && (pose.time * 9.0).sin() > 0.1 {
        if let Some(t) = ellipse(27.0, 13.5, 2.6, 2.2) {
            fill(pm, &t, pal.nose, 255, ts, None);
        }
    }

    // Ria.
    let mut pb = PathBuilder::new();
    for (y0, y1) in [(8.0, 5.0), (10.5, 11.5)] {
        pb.move_to(30.0, y0);
        pb.line_to(42.0, y1);
    }
    if let Some(w) = pb.finish() {
        line(pm, &w, pal.outline, 140, 1.0, ts);
    }

    draw_accessory(pm, cat, ts);
}

fn draw_accessory(pm: &mut Pixmap, cat: &Appearance, ts: Transform) {
    let (pal, c) = (&cat.palette, cat.accessory_color);
    match cat.accessory {
        Accessory::None => {}
        Accessory::Bell | Accessory::Scarf => {
            let scarf = cat.accessory == Accessory::Scarf;
            let mut pb = PathBuilder::new();
            pb.move_to(-17.0, 17.0);
            pb.quad_to(0.0, 28.0, 19.0, 17.0);
            if let Some(band) = pb.finish() {
                limb(pm, &band, if scarf { 7.5 } else { 4.5 }, c, pal.outline, ts);
            }
            if scarf {
                let mut pb = PathBuilder::new();
                pb.move_to(-8.0, 23.0);
                pb.line_to(-13.0, 35.0);
                if let Some(flap) = pb.finish() {
                    limb(pm, &flap, 7.0, shade(c, 0.88), pal.outline, ts);
                }
            } else {
                blob(
                    pm,
                    PathBuilder::from_circle(2.0, 26.0, 4.0),
                    [246, 196, 70],
                    pal.outline,
                    ts,
                );
                let mut pb = PathBuilder::new();
                pb.move_to(0.5, 27.5);
                pb.line_to(3.5, 27.5);
                if let Some(slit) = pb.finish() {
                    line(pm, &slit, pal.outline, 255, 1.2, ts);
                }
            }
        }
        Accessory::Bow => {
            let (x, y) = (17.0, -17.0);
            for dir in [-1.0f32, 1.0] {
                let mut pb = PathBuilder::new();
                pb.move_to(x, y);
                pb.line_to(x + 8.0 * dir, y - 6.0);
                pb.quad_to(x + 10.0 * dir, y, x + 8.0 * dir, y + 6.0);
                pb.close();
                blob(pm, pb.finish(), c, pal.outline, ts);
            }
            blob(
                pm,
                PathBuilder::from_circle(x, y, 2.8),
                shade(c, 0.85),
                pal.outline,
                ts,
            );
        }
        Accessory::Flower => {
            let (x, y) = (16.0, -18.0);
            for i in 0..5 {
                let a = i as f32 / 5.0 * std::f32::consts::TAU;
                let petal = PathBuilder::from_circle(x + a.cos() * 3.8, y + a.sin() * 3.8, 3.4);
                blob(pm, petal, c, pal.outline, ts);
            }
            if let Some(center) = PathBuilder::from_circle(x, y, 2.4) {
                fill(pm, &center, [250, 214, 90], 255, ts, None);
            }
        }
    }
}
