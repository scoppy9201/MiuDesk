//! Vẽ đồ chơi: cuộn len, chuột đồ chơi, lông vũ. Hình vector nhỏ, viền sẫm như nhân vật.

use super::geom::V2;
use super::raster::{self, Canvas};
use miu_core::{Toy, ToyKind};
use tiny_skia::{
    Color, FillRule, LineCap, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

type Rgb = [u8; 3];

const YARN: Rgb = [232, 96, 116];
const YARN_DARK: Rgb = [170, 52, 74];
const MOUSE: Rgb = [170, 172, 184];
const MOUSE_DARK: Rgb = [96, 98, 112];
const PINK: Rgb = [246, 168, 178];
const QUILL: Rgb = [236, 226, 204];
const VANE: Rgb = [78, 178, 168];
const VANE_TIP: Rgb = [244, 150, 70];
const INK: Rgb = [52, 46, 56];
const FISH: Rgb = [104, 176, 230];
const FISH_DARK: Rgb = [46, 98, 152];
const FISH_BELLY: Rgb = [236, 244, 250];

fn paint(c: Rgb) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(Color::from_rgba8(c[0], c[1], c[2], 255));
    p.anti_alias = true;
    p
}

fn fill(pm: &mut Pixmap, path: &Path, c: Rgb, t: Transform) {
    pm.fill_path(path, &paint(c), FillRule::Winding, t, None);
}

fn stroke(pm: &mut Pixmap, path: &Path, c: Rgb, width: f32, t: Transform) {
    let st = Stroke {
        width,
        line_cap: LineCap::Round,
        ..Stroke::default()
    };
    pm.stroke_path(path, &paint(c), &st, t, None);
}

fn oval(cx: f32, cy: f32, rx: f32, ry: f32) -> Option<Path> {
    PathBuilder::from_oval(Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry * 2.0)?)
}

/// Điểm chạm đất của đồ chơi trên ảnh. `origin` là điểm đứng của nhân vật.
fn ground(toy: &Toy, origin: V2) -> V2 {
    V2::new(origin.x + toy.x, origin.y)
}

/// Bóng đồ chơi trên mặt đất, nhạt dần khi bay cao. Vẽ trước nhân vật.
pub fn shadow(canvas: &mut Canvas, toy: &Toy, origin: V2, k: f32) {
    let fade = (1.0 - toy.height / (40.0 * k)).clamp(0.25, 1.0);
    raster::shadow(
        canvas,
        ground(toy, origin),
        8.0 * k * fade,
        2.2 * k * fade,
        0.2 * fade,
    );
}

/// Vẽ đồ chơi. `k` là số pixel cho một đơn vị bộ xương.
pub fn draw(pm: &mut Pixmap, toy: &Toy, origin: V2, k: f32) {
    let g = ground(toy, origin);
    let line = (1.0 * k.sqrt()).max(0.8);
    match toy.kind {
        ToyKind::Yarn => {
            let r = 7.0 * k;
            let t = Transform::from_rotate(toy.spin.to_degrees())
                .post_translate(g.x, g.y - r - toy.height);
            // Sợi len lòi ra, kéo lê phía sau.
            let mut pb = PathBuilder::new();
            pb.move_to(0.0, r * 0.9);
            pb.quad_to(r * 1.2, r * 1.4, r * 2.2, r * 0.9);
            if let Some(p) = pb.finish() {
                stroke(pm, &p, YARN_DARK, line * 1.1, t);
            }
            let Some(ball) = oval(0.0, 0.0, r, r) else {
                return;
            };
            fill(pm, &ball, YARN, t);
            // Các vòng len quấn chéo.
            for i in 0..3 {
                let a = i as f32 * 1.05;
                let mut pb = PathBuilder::new();
                let (c, s) = (a.cos(), a.sin());
                pb.move_to(-r * 0.9 * c, -r * 0.9 * s);
                pb.quad_to(r * 0.35 * s, -r * 0.35 * c, r * 0.9 * c, r * 0.9 * s);
                if let Some(p) = pb.finish() {
                    stroke(pm, &p, YARN_DARK, line * 0.8, t);
                }
            }
            stroke(pm, &ball, YARN_DARK, line, t);
        }
        ToyKind::Mouse => {
            // Quay đầu theo hướng đang trượt.
            let dir = if toy.vx < 0.0 { -1.0 } else { 1.0 };
            let (rx, ry) = (8.5 * k, 5.4 * k);
            let t = Transform::from_scale(dir, 1.0).post_translate(g.x, g.y - ry - toy.height);
            let mut pb = PathBuilder::new();
            pb.move_to(-rx * 0.9, ry * 0.4);
            pb.cubic_to(
                -rx * 1.8,
                ry * 0.2,
                -rx * 1.6,
                -ry * 1.4,
                -rx * 2.3,
                -ry * 0.8,
            );
            if let Some(tail) = pb.finish() {
                stroke(pm, &tail, MOUSE_DARK, line * 1.1, t);
            }
            let Some(body) = oval(0.0, 0.0, rx, ry) else {
                return;
            };
            fill(pm, &body, MOUSE, t);
            stroke(pm, &body, MOUSE_DARK, line, t);
            if let Some(ear) = oval(rx * 0.25, -ry * 0.9, ry * 0.5, ry * 0.5) {
                fill(pm, &ear, PINK, t);
                stroke(pm, &ear, MOUSE_DARK, line * 0.8, t);
            }
            if let Some(eye) = oval(rx * 0.6, -ry * 0.2, line * 0.9, line * 0.9) {
                fill(pm, &eye, INK, t);
            }
            if let Some(nose) = oval(rx * 0.98, ry * 0.05, line, line) {
                fill(pm, &nose, PINK, t);
            }
        }
        ToyKind::Fish => {
            // Quay đầu theo hướng văng; quẫy là lắc nghiêng quanh bụng.
            let dir = if toy.vx < 0.0 { -1.0 } else { 1.0 };
            let (rx, ry) = (9.0 * k, 5.2 * k);
            let flop = toy.spin.sin() * 0.35;
            let t = Transform::from_rotate(flop.to_degrees())
                .pre_scale(dir, 1.0)
                .post_translate(g.x, g.y - ry - toy.height);
            let mut pb = PathBuilder::new();
            pb.move_to(-rx * 0.8, 0.0);
            pb.line_to(-rx * 1.55, -ry * 0.9);
            pb.quad_to(-rx * 1.3, 0.0, -rx * 1.55, ry * 0.9);
            pb.close();
            if let Some(tail) = pb.finish() {
                fill(pm, &tail, FISH, t);
                stroke(pm, &tail, FISH_DARK, line, t);
            }
            let Some(body) = oval(0.0, 0.0, rx, ry) else {
                return;
            };
            fill(pm, &body, FISH, t);
            if let Some(belly) = oval(rx * 0.1, ry * 0.45, rx * 0.7, ry * 0.42) {
                fill(pm, &belly, FISH_BELLY, t);
            }
            stroke(pm, &body, FISH_DARK, line, t);
            // Vây lưng và đường chỉ may của thú bông.
            let mut fin = PathBuilder::new();
            fin.move_to(-rx * 0.3, -ry * 0.92);
            fin.quad_to(0.0, -ry * 1.6, rx * 0.3, -ry * 0.9);
            if let Some(fin) = fin.finish() {
                stroke(pm, &fin, FISH_DARK, line, t);
            }
            let mut seam = PathBuilder::new();
            seam.move_to(rx * 0.45, -ry * 0.7);
            seam.quad_to(rx * 0.3, 0.0, rx * 0.45, ry * 0.7);
            if let Some(seam) = seam.finish() {
                stroke(pm, &seam, FISH_DARK, line * 0.7, t);
            }
            if let Some(eye) = oval(rx * 0.66, -ry * 0.18, line * 1.1, line * 1.1) {
                fill(pm, &eye, INK, t);
            }
        }
        ToyKind::Feather => {
            let len = 18.0 * k;
            // Nằm nghiêng trên đất, bay lên thì lắc lư qua lại.
            let sway = if toy.height > 0.5 {
                toy.spin.sin() * 0.7
            } else {
                0.0
            };
            let angle = -1.2 + sway;
            let t = Transform::from_rotate(angle.to_degrees())
                .post_translate(g.x, g.y - 2.0 * k - toy.height);
            let mut pb = PathBuilder::new();
            pb.move_to(-len * 0.5, 0.0);
            pb.quad_to(0.0, -len * 0.38, len * 0.5, 0.0);
            pb.quad_to(0.0, len * 0.22, -len * 0.5, 0.0);
            pb.close();
            if let Some(vane) = pb.finish() {
                fill(pm, &vane, VANE, t);
                stroke(pm, &vane, INK, line * 0.8, t);
            }
            if let Some(tip) = oval(len * 0.36, -len * 0.04, len * 0.14, len * 0.09) {
                fill(pm, &tip, VANE_TIP, t);
            }
            let mut pb = PathBuilder::new();
            pb.move_to(-len * 0.75, len * 0.04);
            pb.line_to(len * 0.48, -len * 0.02);
            if let Some(quill) = pb.finish() {
                stroke(pm, &quill, QUILL, line * 1.2, t);
            }
        }
    }
}

/// Ảnh vuông `size` pixel của một món đồ chơi nằm yên, dùng làm biểu tượng.
pub fn icon(kind: ToyKind, size: u32) -> Option<Pixmap> {
    let mut pm = Pixmap::new(size, size)?;
    let s = size as f32;
    // Mỗi món một cỡ và chỗ đặt riêng để trông to ngang nhau và nằm giữa ảnh.
    let (k, ox, oy) = match kind {
        ToyKind::Yarn => (s / 28.0, s * 0.36, s * 0.78),
        ToyKind::Mouse => (s / 34.0, s * 0.62, s * 0.64),
        ToyKind::Fish => (s / 34.0, s * 0.56, s * 0.66),
        ToyKind::Feather => (s / 34.0, s * 0.5, s * 0.56),
    };
    draw(&mut pm, &Toy::new(kind, 0.0), V2::new(ox, oy), k);
    Some(pm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_fit_inside_and_are_not_empty() {
        for kind in ToyKind::ALL {
            let pm = icon(kind, 64).expect("ảnh");
            let (w, data) = (pm.width() as usize, pm.data());
            let mut filled = 0;
            for (i, px) in data.chunks_exact(4).enumerate() {
                if px[3] > 0 {
                    filled += 1;
                    let (x, y) = (i % w, i / w);
                    // Không chạm mép: hình nằm gọn trong ảnh.
                    assert!(
                        x > 0 && y > 0 && x < w - 1 && y < w - 1,
                        "{kind:?} chạm mép"
                    );
                }
            }
            assert!(filled > 250, "{kind:?} quá nhỏ: {filled}");
        }
    }
}
