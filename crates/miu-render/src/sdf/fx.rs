//! Hiệu ứng kiểu truyện tranh quanh đầu nhân vật: chữ "z" khi ngủ, tim khi được vuốt ve,
//! sao quay vòng khi chóng mặt và bong bóng "!" khi giật mình.
//!
//! Mọi hình đều có viền trắng như nhân vật để đọc rõ trên mọi nền. Độ đậm theo tư thế
//! nên hiệu ứng hiện và tắt dần cùng động tác.

use super::face::{ellipse, fill, line, stroke};
use super::geom::{V2, smoothstep};
use super::shapes::{Frame, HEAD_R};
use crate::Rgb;
use miu_core::{Pose, Skeleton};
use std::f32::consts::{PI, TAU};
use tiny_skia::{Path, PathBuilder, Pixmap};

const PAPER: Rgb = [255, 253, 250];
const INK: Rgb = [58, 52, 72];
const HEART: Rgb = [242, 92, 124];
const STAR: Rgb = [250, 196, 58];
const SNORE: Rgb = [92, 110, 160];

pub fn draw(pm: &mut Pixmap, s: &Skeleton, pose: &Pose, f: &Frame) {
    let head = f.to_screen(s.head);
    let r = HEAD_R * f.scale;
    let side = if pose.facing < 0.0 { -1.0 } else { 1.0 };
    let line_w = (1.5 * f.scale.sqrt()).max(1.0);
    let fx = Fx {
        head,
        r,
        side,
        line_w,
    };
    let sleep = smoothstep(0.5, 1.0, pose.sleep);
    if sleep > 0.01 {
        fx.snore(pm, pose.time, sleep);
    }
    if pose.pet > 0.05 {
        fx.hearts(pm, pose.time, pose.pet);
    }
    if pose.dizzy > 0.05 {
        fx.stars(pm, pose.time, pose.dizzy);
    }
    if pose.startle > 0.3 {
        fx.exclaim(pm, smoothstep(0.3, 0.8, pose.startle));
    }
}

struct Fx {
    head: V2,
    r: f32,
    side: f32,
    line_w: f32,
}

impl Fx {
    /// Tô hình có viền trắng dày bên ngoài, như sticker.
    fn sticker(&self, pm: &mut Pixmap, path: &Path, color: Rgb, alpha: f32) {
        stroke(pm, path, PAPER, alpha, self.line_w * 2.6);
        fill(pm, path, color, alpha);
    }

    /// Ba chữ "z" to dần, bay chéo lên phía trước rồi mờ đi.
    fn snore(&self, pm: &mut Pixmap, time: f32, a: f32) {
        for i in 0..3 {
            let phase = (time * 0.35 + i as f32 / 3.0).fract();
            let size = self.r * (0.2 + 0.22 * phase);
            let c = self.head
                + V2::new(
                    self.side * self.r * (0.5 + 1.1 * phase),
                    -self.r * (1.0 + 1.5 * phase),
                );
            let alpha = a * (PI * phase).sin();
            let Some(z) = line(&[
                c + V2::new(-size, -size),
                c + V2::new(size, -size),
                c + V2::new(-size, size),
                c + V2::new(size, size),
            ]) else {
                continue;
            };
            stroke(pm, &z, PAPER, alpha, self.line_w * 3.2);
            stroke(pm, &z, SNORE, alpha, self.line_w * 1.3);
        }
    }

    /// Hai trái tim lắc lư bay lên hai bên đầu.
    fn hearts(&self, pm: &mut Pixmap, time: f32, a: f32) {
        for i in 0..2 {
            let phase = (time * 0.7 + i as f32 * 0.5).fract();
            let lean = if i == 0 { -1.0 } else { 1.0 };
            let wobble = (time * 5.0 + i as f32 * 2.0).sin() * self.r * 0.08;
            let c = self.head
                + V2::new(
                    lean * self.r * 0.75 + wobble,
                    -self.r * (1.05 + 1.2 * phase),
                );
            let size = self.r * 0.36 * (0.75 + 0.35 * phase);
            let alpha = a * (PI * phase).sin().min(0.8) / 0.8;
            if let Some(h) = heart(c, size) {
                self.sticker(pm, &h, HEART, alpha);
            }
        }
    }

    /// Ba ngôi sao quay vòng trên đỉnh đầu.
    fn stars(&self, pm: &mut Pixmap, time: f32, a: f32) {
        let center = self.head + V2::new(0.0, -self.r * 1.3);
        for i in 0..3 {
            let t = time * 4.0 + i as f32 * TAU / 3.0;
            // Sao ở phía sau vòng thì nhỏ và nhạt hơn, cho cảm giác vòng tròn nằm ngang.
            let depth = 0.5 + 0.5 * t.sin();
            let c = center + V2::new(t.cos() * self.r * 0.95, t.sin() * self.r * 0.28);
            let size = self.r * (0.22 + 0.1 * depth);
            if let Some(p) = star(c, size, time * 3.0) {
                self.sticker(pm, &p, STAR, a * (0.6 + 0.4 * depth));
            }
        }
    }

    /// Bong bóng thoại có dấu chấm than, phía trước trên đầu.
    fn exclaim(&self, pm: &mut Pixmap, a: f32) {
        let c = self.head + V2::new(self.side * self.r * 1.25, -self.r * 1.45);
        let (rx, ry) = (self.r * 0.62, self.r * 0.55);
        let tip = self.head + V2::new(self.side * self.r * 0.7, -self.r * 0.85);
        let base = c + V2::new(-self.side * rx * 0.25, ry * 0.7);
        let Some(bubble) = ellipse(c, rx, ry, 0.0) else {
            return;
        };
        if let Some(tail) = line(&[
            base + V2::new(-rx * 0.2, 0.0),
            tip,
            base + V2::new(rx * 0.25, 0.0),
        ]) {
            stroke(pm, &tail, INK, a, self.line_w * 2.2);
            fill(pm, &tail, PAPER, a);
        }
        stroke(pm, &bubble, INK, a, self.line_w * 2.0);
        fill(pm, &bubble, PAPER, a);
        // Dấu chấm than: thanh vát nhọn phía dưới và một chấm tròn.
        let w = ry * 0.16;
        if let Some(bar) = line(&[
            c + V2::new(-w, -ry * 0.55),
            c + V2::new(w, -ry * 0.55),
            c + V2::new(w * 0.45, ry * 0.2),
            c + V2::new(-w * 0.45, ry * 0.2),
        ]) {
            fill(pm, &bar, INK, a);
            stroke(pm, &bar, INK, a, self.line_w * 0.6);
        }
        if let Some(dot) = ellipse(c + V2::new(0.0, ry * 0.5), w * 0.8, w * 0.8, 0.0) {
            fill(pm, &dot, INK, a);
        }
    }
}

/// Trái tim tâm `c`, nửa bề ngang `s`.
fn heart(c: V2, s: f32) -> Option<Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(c.x, c.y + s);
    pb.cubic_to(
        c.x - s * 1.6,
        c.y - s * 0.1,
        c.x - s * 0.9,
        c.y - s * 1.3,
        c.x,
        c.y - s * 0.45,
    );
    pb.cubic_to(
        c.x + s * 0.9,
        c.y - s * 1.3,
        c.x + s * 1.6,
        c.y - s * 0.1,
        c.x,
        c.y + s,
    );
    pb.close();
    pb.finish()
}

/// Ngôi sao năm cánh tâm `c`, bán kính cánh `s`, xoay góc `turn`.
fn star(c: V2, s: f32, turn: f32) -> Option<Path> {
    let mut pb = PathBuilder::new();
    for i in 0..10 {
        let r = if i % 2 == 0 { s } else { s * 0.48 };
        let t = turn + i as f32 * PI / 5.0 - PI / 2.0;
        let (x, y) = (c.x + t.cos() * r, c.y + t.sin() * r);
        if i == 0 {
            pb.move_to(x, y);
        } else {
            pb.line_to(x, y);
        }
    }
    pb.close();
    pb.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_are_built_for_small_and_large_sizes() {
        for s in [0.5, 4.0, 40.0] {
            assert!(heart(V2::new(50.0, 50.0), s).is_some());
            assert!(star(V2::new(50.0, 50.0), s, 0.3).is_some());
        }
    }
}
