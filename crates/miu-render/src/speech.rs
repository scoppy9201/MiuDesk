//! Bong bóng lời nói vẽ đè lên khung hình của nhân vật: nền giấy bo tròn, viền mực,
//! đuôi chỉ xuống đầu nhân vật và chữ căn giữa. Font do nơi gọi nạp (trên Windows là
//! font hệ thống), nên không phải đóng gói font kèm ứng dụng.

use ab_glyph::{Font, FontVec, PxScale, ScaleFont, point};
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform};

/// Một câu đang được nói và thời gian còn lại.
pub struct Speech {
    font: FontVec,
    text: String,
    left: f32,
}

/// Bong bóng hiện trong bao lâu, giây.
pub const SAY_SECONDS: f32 = 2.2;

impl Speech {
    /// `None` khi dữ liệu không phải font hợp lệ.
    pub fn new(font_bytes: Vec<u8>) -> Option<Self> {
        Some(Self {
            font: FontVec::try_from_vec(font_bytes).ok()?,
            text: String::new(),
            left: 0.0,
        })
    }

    /// Bắt đầu nói; câu trống thì thôi.
    pub fn say(&mut self, text: &str) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        self.text = text.to_string();
        self.left = SAY_SECONDS;
    }

    pub fn tick(&mut self, dt: f32) {
        self.left = (self.left - dt).max(0.0);
    }

    pub fn active(&self) -> bool {
        self.left > 0.0 && !self.text.is_empty()
    }

    /// Vẽ bong bóng, đuôi chỉ về `tip` (pixel). Hiện dần lúc đầu, mờ dần lúc cuối.
    pub fn draw(&self, pm: &mut Pixmap, tip: (f32, f32), scale: f32) {
        if !self.active() {
            return;
        }
        let shown = SAY_SECONDS - self.left;
        let alpha = (shown / 0.15).min(self.left / 0.35).clamp(0.0, 1.0);
        let pop = 0.85 + 0.15 * (shown / 0.15).min(1.0);
        draw_bubble(pm, &self.font, &self.text, tip, scale * pop, alpha);
    }
}

fn draw_bubble(pm: &mut Pixmap, font: &FontVec, text: &str, tip: (f32, f32), s: f32, alpha: f32) {
    let px = 13.0 * s;
    let sf = font.as_scaled(PxScale::from(px));
    let glyphs: Vec<_> = text.chars().map(|c| sf.glyph_id(c)).collect();
    let mut width = 0.0;
    for (i, g) in glyphs.iter().enumerate() {
        if i > 0 {
            width += sf.kern(glyphs[i - 1], *g);
        }
        width += sf.h_advance(*g);
    }
    let (pad_x, pad_y) = (8.0 * s, 5.0 * s);
    let h = sf.ascent() - sf.descent() + pad_y * 2.0;
    let w = width + pad_x * 2.0;
    let (pw, ph) = (pm.width() as f32, pm.height() as f32);
    let tail = 7.0 * s;
    let x = (tip.0 - w * 0.3).clamp(2.0, (pw - w - 2.0).max(2.0));
    let y = (tip.1 - tail - h).clamp(2.0, (ph - h - 2.0).max(2.0));

    let r = (h * 0.5).min(10.0 * s);
    let mut pb = PathBuilder::new();
    let (x1, y1) = (x + w, y + h);
    let tx = tip.0.clamp(x + r + 4.0 * s, x1 - r - 4.0 * s);
    pb.move_to(x + r, y);
    pb.line_to(x1 - r, y);
    pb.quad_to(x1, y, x1, y + r);
    pb.line_to(x1, y1 - r);
    pb.quad_to(x1, y1, x1 - r, y1);
    pb.line_to(tx + 3.0 * s, y1);
    pb.line_to(tx - 2.0 * s, y1 + tail);
    pb.line_to(tx - 4.0 * s, y1);
    pb.line_to(x + r, y1);
    pb.quad_to(x, y1, x, y1 - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();
    let Some(path) = pb.finish() else { return };

    let mut paint = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    let a = (alpha * 255.0) as u8;
    paint.set_color_rgba8(255, 253, 248, a);
    pm.fill_path(
        &path,
        &paint,
        FillRule::Winding,
        Transform::identity(),
        None,
    );
    paint.set_color_rgba8(58, 44, 36, a);
    let stroke = Stroke {
        width: 1.6 * s,
        ..Stroke::default()
    };
    pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);

    // Chữ: tô từng nét vào ảnh bằng độ phủ của glyph.
    let ink = [58.0, 44.0, 36.0];
    let base = y + pad_y + sf.ascent();
    let mut pen = x + pad_x;
    let (iw, ih) = (pm.width() as i32, pm.height() as i32);
    let data = pm.data_mut();
    for (i, g) in glyphs.iter().enumerate() {
        if i > 0 {
            pen += sf.kern(glyphs[i - 1], *g);
        }
        let glyph = g.with_scale_and_position(PxScale::from(px), point(pen, base));
        pen += sf.h_advance(*g);
        let Some(outline) = font.outline_glyph(glyph) else {
            continue;
        };
        let bb = outline.px_bounds();
        outline.draw(|gx, gy, cov| {
            let (xx, yy) = (bb.min.x as i32 + gx as i32, bb.min.y as i32 + gy as i32);
            if xx < 0 || yy < 0 || xx >= iw || yy >= ih {
                return;
            }
            let k = (cov.clamp(0.0, 1.0) * alpha).clamp(0.0, 1.0);
            let idx = ((yy * iw + xx) * 4) as usize;
            let px = &mut data[idx..idx + 4];
            // Ảnh đã nhân trước alpha: chồng màu mực lên.
            for c in 0..3 {
                px[c] = (ink[c] * k + px[c] as f32 * (1.0 - k)).round() as u8;
            }
            px[3] = (255.0 * k + px[3] as f32 * (1.0 - k)).round() as u8;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn any_font() -> Option<Vec<u8>> {
        [
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "C:/Windows/Fonts/segoeui.ttf",
        ]
        .iter()
        .find_map(|p| std::fs::read(p).ok())
    }

    #[test]
    fn bubble_fades_out_and_ignores_empty_text() {
        let Some(font) = any_font() else { return };
        let mut sp = Speech::new(font).expect("font hợp lệ");
        sp.say("   ");
        assert!(!sp.active());
        sp.say("Meo!");
        assert!(sp.active());
        let mut pm = Pixmap::new(240, 200).unwrap();
        sp.tick(0.5);
        sp.draw(&mut pm, (120.0, 80.0), 1.0);
        assert!(pm.data().chunks(4).any(|p| p[3] > 0), "có vẽ bong bóng");
        sp.tick(SAY_SECONDS);
        assert!(!sp.active());
    }

    #[test]
    fn rejects_garbage_font() {
        assert!(Speech::new(vec![1, 2, 3]).is_none());
    }
}
