//! Ảnh chân dung nhân vật cho cửa sổ cài đặt: vẽ bằng `miu-render`, cắt sát hình.
//!
//! Phần này không phụ thuộc GPUI nên kiểm thử được riêng.

use miu_core::Pose;
use miu_render::{Appearance, CatRenderer, Palette};

/// Ảnh RGBA alpha thường (không nhân trước), cắt sát phần có màu.
#[derive(Clone, Debug, PartialEq)]
pub struct Portrait {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Đổi một điểm ảnh alpha nhân trước sang alpha thường.
fn push_straight(out: &mut Vec<u8>, px: &[u8]) {
    let a = px[3];
    let un = |c: u8| {
        if a == 0 {
            0
        } else {
            ((c as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8
        }
    };
    out.extend_from_slice(&[un(px[0]), un(px[1]), un(px[2]), a]);
}

impl Portrait {
    /// Lấy nguyên khung ảnh RGBA alpha nhân trước (như `tiny_skia::Pixmap`).
    pub fn from_premultiplied(width: u32, height: u32, data: &[u8]) -> Self {
        let mut rgba = Vec::with_capacity(data.len());
        for px in data.chunks_exact(4) {
            push_straight(&mut rgba, px);
        }
        Self {
            width,
            height,
            rgba,
        }
    }
}

/// Ngồi, quay mặt ba phần tư về phía người xem.
fn sitting() -> Pose {
    Pose {
        sit: 1.0,
        heading: -0.82,
        ..Pose::default()
    }
}

/// Vẽ nhân vật ứng với `name` ở tỉ lệ `scale`, chừa `pad` pixel quanh hình.
pub fn portrait(name: &str, scale: f32, pad: u32) -> Portrait {
    let mut r = CatRenderer::new(scale, Palette::default());
    r.set_appearance(Appearance::from_name(name));
    let pm = r.render(&sitting());
    let (w, h) = (pm.width(), pm.height());
    let data = pm.data();
    // Khung bao quanh các điểm ảnh có màu.
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if data[((y * w + x) * 4 + 3) as usize] > 8 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    if x0 >= x1 {
        return Portrait {
            width: 1,
            height: 1,
            rgba: vec![0; 4],
        };
    }
    let (x0, y0) = (x0.saturating_sub(pad), y0.saturating_sub(pad));
    let (x1, y1) = ((x1 + pad).min(w), (y1 + pad).min(h));
    let (cw, ch) = (x1 - x0, y1 - y0);
    let mut rgba = Vec::with_capacity((cw * ch * 4) as usize);
    for y in y0..y1 {
        for x in x0..x1 {
            let i = ((y * w + x) * 4) as usize;
            push_straight(&mut rgba, &data[i..i + 4]);
        }
    }
    Portrait {
        width: cw,
        height: ch,
        rgba,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portrait_is_tight_and_opaque_in_the_middle() {
        let p = portrait("Miu", 1.0, 2);
        assert_eq!(p.rgba.len(), (p.width * p.height * 4) as usize);
        assert!(p.width > 20 && p.height > 20, "{}x{}", p.width, p.height);
        // Cắt sát: hình chiếm phần lớn khung, không còn khoảng trống lớn của khung vẽ gốc.
        let (cw, ch) = CatRenderer::new(1.0, Palette::default()).size();
        assert!(p.width < cw && p.height < ch);
        let opaque = p.rgba.chunks_exact(4).filter(|px| px[3] > 200).count();
        assert!(
            opaque * 4 > (p.width * p.height) as usize,
            "quá ít điểm có màu"
        );
    }

    #[test]
    fn different_characters_look_different() {
        assert_ne!(portrait("Miu", 1.0, 0), portrait("Trúc", 1.0, 0));
    }
}
