//! Giao diện cửa sổ cài đặt: nền xám trung tính, màu nhấn Gừng hoặc Trà xanh.

use gpui::{App, Hsla, rgb};

/// Bảng màu một giao diện: nền xám trung tính như ZEXA, chỉ màu nhấn là khác nhau.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Nền vùng nội dung.
    pub page: u32,
    /// Nền thanh danh mục bên trái.
    pub panel: u32,
    /// Nền nhóm dòng cài đặt, sân khấu.
    pub card: u32,
    pub text: u32,
    pub muted: u32,
    /// Màu nhấn: mục đang chọn, thanh trượt, công tắc bật.
    pub accent: u32,
    /// Chữ trên nền màu nhấn.
    pub on_accent: u32,
    /// Nền khi rê chuột, mục danh mục đang chọn.
    pub soft: u32,
    /// Đường viền và đường kẻ giữa các dòng.
    pub line: u32,
    /// Rãnh công tắc đang tắt.
    pub track: u32,
}

const NEUTRAL: Palette = Palette {
    page: 0xf5f5f6,
    panel: 0xededef,
    card: 0xffffff,
    text: 0x1d1d1f,
    muted: 0x66666d,
    accent: 0,
    on_accent: 0xffffff,
    soft: 0xe4e4e7,
    line: 0xe2e2e5,
    track: 0xcacace,
};

pub const GINGER: Palette = Palette {
    accent: 0xbf5b14,
    ..NEUTRAL
};

pub const MATCHA: Palette = Palette {
    accent: 0x4a7a35,
    ..NEUTRAL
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
    theme.tokens.switch = hsla(p.track).into();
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
