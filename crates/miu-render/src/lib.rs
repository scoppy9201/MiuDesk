//! Vẽ nhân vật MiuDesk bằng hình vector (tiny-skia).
//!
//! Nhân vật được vẽ từ các bộ phận có tham số, không dùng ảnh khung hình,
//! nên mượt ở mọi kích thước và dễ đổi màu, phụ kiện.

mod appearance;
mod cat;
mod palette;

pub use appearance::{Accessory, Appearance, Patch, Pattern};
pub use palette::{Palette, Rgb};
pub use tiny_skia::Pixmap;

use miu_core::Pose;
use tiny_skia::{Color, Transform};

/// Kích thước khung vẽ ở tỉ lệ 1, tính bằng pixel.
pub const LOGICAL_SIZE: (f32, f32) = (240.0, 190.0);
/// Vị trí điểm chạm đất (giữa hai chân) trong khung vẽ ở tỉ lệ 1.
pub const ORIGIN: (f32, f32) = (120.0, 172.0);

pub struct CatRenderer {
    pixmap: Pixmap,
    scale: f32,
    look: Appearance,
}

impl CatRenderer {
    pub fn new(scale: f32, palette: Palette) -> Self {
        let scale = scale.clamp(0.25, 8.0);
        Self {
            pixmap: new_pixmap(scale),
            scale,
            look: Appearance::from_palette(palette),
        }
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    pub fn set_scale(&mut self, scale: f32) {
        let scale = scale.clamp(0.25, 8.0);
        if (scale - self.scale).abs() > f32::EPSILON {
            self.scale = scale;
            self.pixmap = new_pixmap(scale);
        }
    }

    pub fn set_palette(&mut self, palette: Palette) {
        self.look = Appearance::from_palette(palette);
    }

    pub fn set_appearance(&mut self, look: Appearance) {
        self.look = look;
    }

    pub fn appearance(&self) -> &Appearance {
        &self.look
    }

    /// Kích thước ảnh đầu ra, pixel.
    pub fn size(&self) -> (u32, u32) {
        (self.pixmap.width(), self.pixmap.height())
    }

    /// Vị trí điểm chạm đất trong ảnh đầu ra, pixel.
    pub fn origin_px(&self) -> (f32, f32) {
        (ORIGIN.0 * self.scale, ORIGIN.1 * self.scale)
    }

    /// Vẽ một khung hình. Ảnh trả về ở dạng RGBA đã nhân trước alpha.
    pub fn render(&mut self, pose: &Pose) -> &Pixmap {
        self.render_at(pose, 0.0, 0.0)
    }

    /// Vẽ lệch đi một phần pixel (0..1) để chuyển động mượt dù cửa sổ chỉ dời theo pixel nguyên.
    pub fn render_at(&mut self, pose: &Pose, dx: f32, dy: f32) -> &Pixmap {
        self.pixmap.fill(Color::TRANSPARENT);
        let s = self.scale;
        // Quay đầu: co ngang còn khoảng một nửa rồi lật, không bẹp thành vệt mỏng.
        let f = pose.facing.clamp(-1.0, 1.0);
        let fx = f.signum() * (0.55 + 0.45 * f.abs());
        let (ox, oy) = (ORIGIN.0 * s + dx, ORIGIN.1 * s + dy);
        let base = Transform::from_row(s * fx, 0.0, 0.0, s, ox, oy);
        cat::draw(&mut self.pixmap, pose, &self.look, base, s);
        &self.pixmap
    }
}

fn new_pixmap(scale: f32) -> Pixmap {
    let w = (LOGICAL_SIZE.0 * scale).ceil() as u32;
    let h = (LOGICAL_SIZE.1 * scale).ceil() as u32;
    Pixmap::new(w, h).expect("kích thước khung vẽ hợp lệ")
}

/// Ảnh biểu tượng (đầu mèo) ở dạng RGBA thường, không nhân trước alpha.
pub fn icon_rgba(palette: &Palette, size: u32) -> Vec<u8> {
    let mut pm = Pixmap::new(size, size).expect("kích thước biểu tượng hợp lệ");
    let k = size as f32 / 64.0;
    let ts = Transform::from_row(k, 0.0, 0.0, k, 30.0 * k, 38.0 * k);
    cat::draw_head(
        &mut pm,
        &Pose::default(),
        &Appearance::from_palette(*palette),
        ts,
    );
    pm.pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opaque_pixels(pm: &Pixmap) -> usize {
        pm.pixels().iter().filter(|p| p.alpha() > 200).count()
    }

    #[test]
    fn draws_a_visible_cat_in_every_pose() {
        let mut r = CatRenderer::new(1.0, Palette::default());
        let poses = [
            Pose::default(),
            Pose {
                gait: 1.0,
                gait_phase: 1.0,
                ..Pose::default()
            },
            Pose {
                gait: 1.0,
                run: 1.0,
                gait_phase: 2.0,
                ..Pose::default()
            },
            Pose {
                sit: 1.0,
                ..Pose::default()
            },
            Pose {
                sleep: 1.0,
                blink: 1.0,
                ..Pose::default()
            },
            Pose {
                startle: 1.0,
                facing: -1.0,
                ..Pose::default()
            },
            Pose {
                sit: 1.0,
                yawn: 1.0,
                blink: 1.0,
                ..Pose::default()
            },
            Pose {
                sit: 1.0,
                groom: 1.0,
                ..Pose::default()
            },
            Pose {
                crouch: 1.0,
                ..Pose::default()
            },
            Pose {
                hop: 1.0,
                ..Pose::default()
            },
        ];
        for pose in poses {
            let n = opaque_pixels(r.render(&pose));
            assert!(n > 2500, "quá ít điểm ảnh: {n}");
        }
    }

    #[test]
    fn cat_stays_inside_the_canvas_edges() {
        let mut r = CatRenderer::new(1.0, Palette::default());
        for pose in [
            Pose {
                gait: 1.0,
                run: 1.0,
                gait_phase: 0.5,
                ..Pose::default()
            },
            Pose {
                startle: 1.0,
                ..Pose::default()
            },
            Pose {
                sit: 1.0,
                facing: -1.0,
                ..Pose::default()
            },
        ] {
            let pm = r.render(&pose);
            let (w, h) = (pm.width() as usize, pm.height() as usize);
            let px = pm.pixels();
            assert!(px[..w].iter().all(|c| c.alpha() == 0), "chạm mép trên");
            for y in 0..h {
                assert_eq!(px[y * w].alpha(), 0, "chạm mép trái");
                assert_eq!(px[y * w + w - 1].alpha(), 0, "chạm mép phải");
            }
        }
    }

    #[test]
    fn every_pattern_and_accessory_fits_the_canvas() {
        let mut r = CatRenderer::new(1.0, Palette::default());
        let mut seen = std::collections::HashSet::new();
        for i in 0..200 {
            let look = Appearance::from_name(&format!("thử {i}"));
            if !seen.insert((look.pattern, look.accessory)) {
                continue;
            }
            r.set_appearance(look);
            for pose in [
                Pose::default(),
                Pose {
                    sit: 1.0,
                    ..Pose::default()
                },
                Pose {
                    startle: 1.0,
                    ..Pose::default()
                },
            ] {
                let pm = r.render(&pose);
                let w = pm.width() as usize;
                let px = pm.pixels();
                assert!(px[..w].iter().all(|c| c.alpha() == 0), "chạm mép trên");
                assert!(pm.pixels().iter().filter(|p| p.alpha() > 200).count() > 2500);
            }
        }
        assert!(seen.len() >= 15, "chưa thử đủ tổ hợp: {}", seen.len());
    }

    #[test]
    fn scale_changes_output_size() {
        let mut r = CatRenderer::new(1.0, Palette::default());
        r.set_scale(2.0);
        assert_eq!(r.size(), (480, 380));
        assert_eq!(r.origin_px(), (240.0, 344.0));
    }

    #[test]
    fn icon_has_straight_alpha_pixels() {
        let icon = icon_rgba(&Palette::default(), 32);
        assert_eq!(icon.len(), 32 * 32 * 4);
        assert!(icon.chunks(4).any(|p| p[3] == 255));
    }
}
