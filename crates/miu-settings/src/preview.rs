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
        heading: miu_render::PORTRAIT_HEADING,
        ..Pose::default()
    }
}

/// Vẽ nhân vật ứng với `name` ở tỉ lệ `scale`, chừa `pad` pixel quanh hình.
pub fn portrait(name: &str, scale: f32, pad: u32) -> Portrait {
    portrait_of(Appearance::from_name(name), scale, pad)
}

/// Vẽ một ngoại hình bất kỳ, như nhân vật tự tạo.
pub fn portrait_of(look: Appearance, scale: f32, pad: u32) -> Portrait {
    let mut r = CatRenderer::new(scale, Palette::default());
    r.set_appearance(look);
    let pm = r.render(&sitting());
    crop(pm.width(), pm.height(), pm.data(), pad).0
}

/// Cắt ảnh RGBA alpha nhân trước sát phần có màu, chừa `pad` pixel, đổi sang alpha
/// thường. Trả về ảnh và toạ độ góc trên trái của phần cắt trong ảnh gốc.
pub fn crop(w: u32, h: u32, data: &[u8], pad: u32) -> (Portrait, u32, u32) {
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        let row = &data[(y * w * 4) as usize..((y + 1) * w * 4) as usize];
        let mut xs = row
            .chunks_exact(4)
            .enumerate()
            .filter(|(_, px)| px[3] > 8)
            .map(|(x, _)| x as u32);
        if let Some(first) = xs.next() {
            let last = xs.next_back().unwrap_or(first);
            x0 = x0.min(first);
            x1 = x1.max(last + 1);
            y0 = y0.min(y);
            y1 = y + 1;
        }
    }
    if x0 >= x1 {
        let empty = Portrait {
            width: 1,
            height: 1,
            rgba: vec![0; 4],
        };
        return (empty, 0, 0);
    }
    let (x0, y0) = (x0.saturating_sub(pad), y0.saturating_sub(pad));
    let (x1, y1) = ((x1 + pad).min(w), (y1 + pad).min(h));
    let (cw, ch) = (x1 - x0, y1 - y0);
    let mut rgba = Vec::with_capacity((cw * ch * 4) as usize);
    for y in y0..y1 {
        let i = ((y * w + x0) * 4) as usize;
        for px in data[i..i + (cw * 4) as usize].chunks_exact(4) {
            push_straight(&mut rgba, px);
        }
    }
    let image = Portrait {
        width: cw,
        height: ch,
        rgba,
    };
    (image, x0, y0)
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
    fn crop_keeps_the_offset_of_the_shape() {
        let (w, h) = (10, 8);
        let mut data = vec![0u8; (w * h * 4) as usize];
        for (x, y) in [(3, 2), (6, 5)] {
            let i = ((y * w + x) * 4) as usize;
            data[i..i + 4].copy_from_slice(&[100, 50, 25, 200]);
        }
        let (p, x0, y0) = crop(w, h, &data, 0);
        assert_eq!((p.width, p.height, x0, y0), (4, 4, 3, 2));
        assert_eq!(&p.rgba[..4], &[128, 64, 32, 200]);
    }

    #[test]
    fn different_characters_look_different() {
        assert_ne!(portrait("Miu", 1.0, 0), portrait("Trúc", 1.0, 0));
    }
}
