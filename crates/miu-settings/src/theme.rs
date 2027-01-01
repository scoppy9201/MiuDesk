//! Hai giao diện của cửa sổ cài đặt: Gừng (cam, kem) và Trà xanh.

use gpui::{App, Hsla, rgb};

/// Bảng màu một giao diện.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Nền cửa sổ.
    pub page: u32,
    /// Nền khung sân khấu và dải nhân vật.
    pub panel: u32,
    /// Nền thẻ, ô chọn.
    pub card: u32,
    pub text: u32,
    pub muted: u32,
    /// Màu chủ đạo: ô đang chọn, thanh trượt.
    pub accent: u32,
    /// Chữ trên nền màu chủ đạo.
    pub on_accent: u32,
    /// Nền nhạt khi rê chuột.
    pub soft: u32,
    /// Bóng sàn dưới nhân vật.
    pub floor: u32,
}

pub const GINGER: Palette = Palette {
    page: 0xf4e4d6,
    panel: 0xefd6c2,
    card: 0xfffaf5,
    text: 0x2b211b,
    muted: 0x7a6556,
    accent: 0xcf6a1d,
    on_accent: 0xffffff,
    soft: 0xf8ece1,
    floor: 0xe3c2a8,
};

pub const MATCHA: Palette = Palette {
    page: 0xe3ead9,
    panel: 0xd6e0c8,
    card: 0xfbfcf7,
    text: 0x1f2a1c,
    muted: 0x5f6e57,
    accent: 0x4f7f3a,
    on_accent: 0xffffff,
    soft: 0xeef3e6,
    floor: 0xc3d1ad,
};

/// Bảng màu theo mã lưu trong cấu hình.
pub fn palette(id: &str) -> &'static Palette {
    match id {
        "matcha" => &MATCHA,
        _ => &GINGER,
    }
}

pub fn hsla(c: u32) -> Hsla {
    rgb(c).into()
}

/// Cho thanh trượt, công tắc, ô nhập dùng màu của giao diện.
pub fn apply(p: &Palette, cx: &mut App) {
    let theme = gpui_component::Theme::global_mut(cx);
    let accent = hsla(p.accent);
    theme.primary = accent;
    theme.primary_hover = accent.opacity(0.9);
    theme.primary_active = accent;
    theme.tokens.slider_bar = accent.into();
    // Công tắc lấy màu bật từ token riêng, không theo `primary`.
    theme.tokens.primary = accent.into();
    theme.tokens.switch = hsla(p.floor).into();
    theme.ring = accent;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Độ sáng tương đối theo WCAG.
    fn luminance(c: u32) -> f32 {
        let ch = |v: u32| {
            let v = v as f32 / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * ch(c >> 16 & 255) + 0.7152 * ch(c >> 8 & 255) + 0.0722 * ch(c & 255)
    }

    fn contrast(a: u32, b: u32) -> f32 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn text_is_readable_in_both_themes() {
        for p in [GINGER, MATCHA] {
            assert!(contrast(p.text, p.page) > 7.0);
            assert!(contrast(p.text, p.card) > 7.0);
            assert!(contrast(p.muted, p.card) > 4.5, "{p:?}");
            assert!(contrast(p.on_accent, p.accent) > 3.0, "{p:?}");
        }
    }

    #[test]
    fn unknown_id_uses_ginger() {
        assert_eq!(palette("x").accent, GINGER.accent);
        assert_eq!(palette("matcha").accent, MATCHA.accent);
    }
}
