//! Vẽ nhân vật MiuDesk bằng hình vector (tiny-skia).
//!
//! Nhân vật được vẽ từ các bộ phận có tham số, không dùng ảnh khung hình,
//! nên mượt ở mọi kích thước và dễ đổi màu, phụ kiện.

mod appearance;
mod look;
mod palette;
mod roster;
mod sdf;
#[cfg(feature = "speech")]
pub mod speech;
mod style;

pub use appearance::{Accessory, Appearance, Patch, Pattern, Species};
pub use look::{appearance, to_saved, to_style};
pub use palette::{Palette, Rgb};
pub use roster::{Character, Group};
pub use style::{
    EDGE_RANGE, EYE_SWATCHES, FUR_SWATCHES, SAYS_MAX, SHAPE_RANGE, Style, TRIM_SWATCHES,
};
pub use tiny_skia::Pixmap;

/// Ảnh biểu tượng của một món đồ chơi, RGBA alpha nhân trước.
pub fn toy_icon(kind: miu_core::ToyKind, size: u32) -> Option<Pixmap> {
    sdf::toy::icon(kind, size)
}

use miu_core::rig::{PIXELS_PER_UNIT, target_skeleton};
use miu_core::{Camera, Pose, Skeleton};
use tiny_skia::Color;

/// Kích thước khung vẽ ở tỉ lệ 1, tính bằng pixel.
/// Góc quay cho ảnh chân dung (thẻ nhân vật, ảnh giới thiệu): ba phần tư về phía người
/// xem, thấy rõ hai mắt mà đuôi vẫn dựng phía sau.
/// Màu giấy mặc định của viền sticker.
pub const EDGE_PAPER: Rgb = [255, 253, 250];

pub const PORTRAIT_HEADING: f32 = -1.2;

pub const LOGICAL_SIZE: (f32, f32) = (240.0, 200.0);
/// Vị trí điểm chạm đất (giữa hai chân) trong khung vẽ ở tỉ lệ 1.
pub const ORIGIN: (f32, f32) = (120.0, 154.0);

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

    /// Trong khung vừa vẽ, quanh điểm (x, y) bán kính `radius` pixel có điểm ảnh nào đủ đậm
    /// không. Dùng để biết con trỏ có đang nằm đúng trên hình mèo.
    pub fn is_opaque_near(&self, x: f32, y: f32, radius: f32) -> bool {
        let (w, h) = (self.pixmap.width() as i32, self.pixmap.height() as i32);
        let (cx, cy) = (x.floor() as i32, y.floor() as i32);
        let r = radius.max(0.0).ceil() as i32;
        let px = self.pixmap.pixels();
        for dy in -r..=r {
            for dx in -r..=r {
                let (qx, qy) = (cx + dx, cy + dy);
                if qx < 0 || qy < 0 || qx >= w || qy >= h || dx * dx + dy * dy > r * r {
                    continue;
                }
                if px[(qy * w + qx) as usize].alpha() > 60 {
                    return true;
                }
            }
        }
        false
    }

    /// Vẽ một tư thế tĩnh (không có lò xo), dùng cho ảnh minh hoạ và xem trước.
    /// Ảnh trả về ở dạng RGBA đã nhân trước alpha.
    pub fn render(&mut self, pose: &Pose) -> &Pixmap {
        self.render_rig(&target_skeleton(pose), pose, 0.0, 0.0)
    }

    /// Vẽ mèo theo bộ xương 3D bằng bộ vẽ trường khoảng cách.
    /// `pose` chỉ dùng cho mắt, miệng (chớp mắt, ngáp, hướng nhìn).
    /// `dx`, `dy` dời hình đi một phần pixel để chuyển động mượt dù cửa sổ chỉ dời theo pixel nguyên.
    pub fn render_rig(&mut self, skel: &Skeleton, pose: &Pose, dx: f32, dy: f32) -> &Pixmap {
        self.pixmap.fill(Color::TRANSPARENT);
        let s = self.scale;
        let origin = (ORIGIN.0 * s + dx, ORIGIN.1 * s + dy);
        sdf::draw(
            &mut self.pixmap,
            skel,
            pose,
            &self.look,
            origin,
            s * PIXELS_PER_UNIT,
        );
        &self.pixmap
    }

    /// Đỉnh đầu nhân vật trên khung hình, pixel: chỗ đuôi bong bóng lời nói chỉ vào.
    pub fn head_top_px(&self, skel: &Skeleton, dx: f32, dy: f32) -> (f32, f32) {
        let k = self.scale * PIXELS_PER_UNIT;
        let (hx, hy) = Camera::default().project(skel.head);
        (
            ORIGIN.0 * self.scale + dx + hx * k,
            ORIGIN.1 * self.scale + dy + (hy - 22.0) * k,
        )
    }

    /// Vẽ bong bóng lời nói đè lên khung vừa vẽ bằng `render_rig`.
    #[cfg(feature = "speech")]
    pub fn draw_speech(
        &mut self,
        sp: &speech::Speech,
        skel: &Skeleton,
        dx: f32,
        dy: f32,
    ) -> &Pixmap {
        let tip = self.head_top_px(skel, dx, dy);
        sp.draw(&mut self.pixmap, tip, self.scale);
        &self.pixmap
    }
}

fn new_pixmap(scale: f32) -> Pixmap {
    let w = (LOGICAL_SIZE.0 * scale).ceil() as u32;
    let h = (LOGICAL_SIZE.1 * scale).ceil() as u32;
    Pixmap::new(w, h).expect("kích thước khung vẽ hợp lệ")
}

/// Ảnh biểu tượng (đầu mèo nhìn thẳng) ở dạng RGBA thường, không nhân trước alpha.
pub fn icon_rgba(palette: &Palette, size: u32) -> Vec<u8> {
    let mut pm = Pixmap::new(size, size).expect("kích thước biểu tượng hợp lệ");
    let pose = Pose {
        sit: 1.0,
        heading: -std::f32::consts::FRAC_PI_2,
        ..Pose::default()
    };
    let skel = target_skeleton(&pose);
    // Đầu kể cả tai cao khoảng 34 đơn vị, chừa thêm lề: cho vừa khung, tâm đầu hơi thấp để chừa chỗ cho tai.
    let k = size as f32 / 38.0;
    let (hx, hy) = Camera::default().project(skel.head);
    let origin = (size as f32 * 0.5 - hx * k, size as f32 * 0.6 - hy * k);
    sdf::draw(
        &mut pm,
        &skel,
        &pose,
        &Appearance::from_palette(*palette),
        origin,
        k,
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
            assert!(
                px[(h - 1) * w..].iter().all(|c| c.alpha() == 0),
                "chạm mép dưới"
            );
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
        assert_eq!(r.size(), (480, 400));
        assert_eq!(r.origin_px(), (240.0, 308.0));
    }

    #[test]
    fn icon_has_straight_alpha_pixels() {
        let icon = icon_rgba(&Palette::default(), 32);
        assert_eq!(icon.len(), 32 * 32 * 4);
        assert!(icon.chunks(4).any(|p| p[3] == 255));
    }

    /// Chạy mèo qua nhiều trạng thái thật rồi trả về các cặp (bộ xương, tư thế).
    fn rig_frames() -> Vec<(Skeleton, Pose)> {
        use miu_core::{Button, Input, Pet, PetConfig, Vec2};
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let mut out = Vec::new();
        let dt = 1.0 / 60.0;
        for i in 0..2400 {
            let t = i as f32 * dt;
            // Đi, chạy, đổi hướng, đứng yên lâu để ngồi và ngủ, rồi bị gọi dậy.
            let cursor = match i {
                0..=299 => Vec2::new(200.0 + 150.0 * t, 0.0),
                300..=599 => Vec2::new(-900.0, 60.0),
                600..=1799 => pet.position() + Vec2::new(30.0, -30.0),
                _ => pet.position() + Vec2::new(60.0 * (t * 3.0).sin(), -20.0),
            };
            let input = match i {
                1900 => Input::tap(cursor, Button::Middle),
                2000..=2060 => Input {
                    scroll: 1.0,
                    ..Input::at(pet.position() + Vec2::new(0.0, -45.0))
                },
                2100 => Input::tap(pet.position() + Vec2::new(0.0, -45.0), Button::Left),
                2200 => Input::tap(pet.position() + Vec2::new(0.0, -45.0), Button::Right),
                2300 => Input {
                    press: Some(Button::Left),
                    held: true,
                    ..Input::at(pet.position() + Vec2::new(0.0, -45.0))
                },
                2301..=2380 => Input {
                    held: true,
                    ..Input::at(Vec2::new(((i % 10) as f32 - 5.0) * 30.0, -60.0))
                },
                _ => Input::at(cursor),
            };
            pet.update(dt, input);
            if i % 40 == 0 {
                out.push((*pet.rig().skeleton(), *pet.pose()));
            }
        }
        out
    }

    #[test]
    fn rig_renderer_draws_a_visible_cat_inside_the_canvas() {
        let mut r = CatRenderer::new(1.0, Palette::default());
        for (skel, pose) in rig_frames() {
            let pm = r.render_rig(&skel, &pose, 0.0, 0.0);
            let n = opaque_pixels(pm);
            assert!(n > 1500, "quá ít điểm ảnh: {n}");
            let (w, h) = (pm.width() as usize, pm.height() as usize);
            let px = pm.pixels();
            assert!(px[..w].iter().all(|c| c.alpha() == 0), "chạm mép trên");
            assert!(
                px[(h - 1) * w..].iter().all(|c| c.alpha() == 0),
                "chạm mép dưới"
            );
            for y in 0..h {
                assert_eq!(px[y * w].alpha(), 0, "chạm mép trái");
                assert_eq!(px[y * w + w - 1].alpha(), 0, "chạm mép phải");
            }
        }
    }

    #[test]
    fn rig_renderer_keeps_premultiplied_alpha_valid() {
        let mut r = CatRenderer::new(1.5, Palette::default());
        for i in 0..40 {
            r.set_appearance(Appearance::from_name(&format!("mèo {i}")));
            let (skel, pose) = (
                miu_core::rig::target_skeleton(&Pose::default()),
                Pose::default(),
            );
            let pm = r.render_rig(&skel, &pose, 0.3, 0.7);
            for p in pm.pixels() {
                let a = p.alpha();
                assert!(p.red() <= a && p.green() <= a && p.blue() <= a);
            }
        }
    }

    #[test]
    fn rig_renderer_size_scales_with_the_cat() {
        let skel = miu_core::rig::target_skeleton(&Pose::default());
        let mut small = CatRenderer::new(1.0, Palette::default());
        let mut big = CatRenderer::new(2.0, Palette::default());
        let a = opaque_pixels(small.render_rig(&skel, &Pose::default(), 0.0, 0.0)) as f32;
        let b = opaque_pixels(big.render_rig(&skel, &Pose::default(), 0.0, 0.0)) as f32;
        let ratio = b / a;
        assert!((3.5..4.5).contains(&ratio), "tỉ lệ diện tích {ratio}");
    }

    #[test]
    fn rig_renderer_face_turns_away_with_the_head() {
        // Quay lưng lại thì không còn thấy màu mắt.
        let mut r = CatRenderer::new(2.0, Palette::default());
        let eye = Palette::default().eye;
        let count_eye = |pm: &Pixmap| {
            pm.pixels()
                .iter()
                .filter(|p| {
                    let c = p.demultiply();
                    p.alpha() == 255
                        && (c.red() as i32 - eye[0] as i32).abs() < 6
                        && (c.green() as i32 - eye[1] as i32).abs() < 6
                        && (c.blue() as i32 - eye[2] as i32).abs() < 6
                })
                .count()
        };
        let toward = Pose {
            heading: -std::f32::consts::FRAC_PI_2,
            ..Pose::default()
        };
        let away = Pose {
            heading: std::f32::consts::FRAC_PI_2,
            ..Pose::default()
        };
        let skel = miu_core::rig::target_skeleton(&toward);
        let seen = count_eye(r.render_rig(&skel, &toward, 0.0, 0.0));
        let skel = miu_core::rig::target_skeleton(&away);
        let hidden = count_eye(r.render_rig(&skel, &away, 0.0, 0.0));
        assert!(seen > 20, "không thấy mắt: {seen}");
        assert_eq!(hidden, 0);
    }

    #[test]
    fn opaque_test_finds_the_body_and_ignores_empty_space() {
        let mut r = CatRenderer::new(1.0, Palette::default());
        r.render(&Pose::default());
        let (ox, oy) = r.origin_px();
        // Giữa thân mèo (trên điểm đứng khoảng 30 đơn vị) có màu, góc khung thì trống.
        assert!(r.is_opaque_near(ox, oy - 30.0 * PIXELS_PER_UNIT, 0.0));
        assert!(!r.is_opaque_near(3.0, 3.0, 2.0));
        // Ngoài khung thì không lỗi, chỉ trả về false.
        assert!(!r.is_opaque_near(-50.0, 9999.0, 3.0));
        // Sát mép thân: bán kính lớn hơn thì bắt được.
        let mut x = ox;
        while r.is_opaque_near(x, oy - 30.0 * PIXELS_PER_UNIT, 0.0) {
            x += 1.0;
        }
        assert!(!r.is_opaque_near(x + 2.0, oy - 30.0 * PIXELS_PER_UNIT, 0.0));
        assert!(r.is_opaque_near(x + 2.0, oy - 30.0 * PIXELS_PER_UNIT, 3.0));
    }
}
