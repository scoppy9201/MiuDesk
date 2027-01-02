//! Kiểu nhân vật tự tạo: người dùng chọn loài, màu lông, kiểu lông, mắt, phụ kiện và dáng
//! người; `Appearance::from_style` dựng ra bộ màu đầy đủ (bóng, vằn, bụng, viền) từ đó.
//!
//! Mọi màu trong kiểu là màu gốc. Màu phụ đổi nghĩa theo kiểu lông: màu vằn của mướp, màu
//! yếm và bàn chân của tuxedo, màu mảng của tam thể, màu tai, mặt và đuôi của mèo Xiêm.

use crate::appearance::{Accessory, Appearance, Patch, Pattern, Species};
use crate::palette::{Palette, Rgb};

/// Khoảng hợp lệ của bốn thanh dáng người.
pub const SHAPE_RANGE: (f32, f32) = (0.8, 1.25);

/// Màu lông gợi ý, tên dùng trong phần mô tả.
pub const FUR_SWATCHES: [(&str, Rgb); 12] = [
    ("cam", [246, 166, 86]),
    ("kem", [247, 214, 160]),
    ("vàng mơ", [240, 196, 112]),
    ("nâu đỏ", [196, 112, 70]),
    ("nâu", [170, 120, 84]),
    ("sô-cô-la", [110, 74, 56]),
    ("xám", [176, 182, 196]),
    ("xanh tro", [140, 156, 182]),
    ("bạc", [214, 216, 222]),
    ("mun", [64, 62, 74]),
    ("trắng", [248, 246, 242]),
    ("hồng phấn", [240, 190, 196]),
];

pub const EYE_SWATCHES: [(&str, Rgb); 8] = [
    ("xanh lá", [112, 186, 96]),
    ("hổ phách", [236, 176, 60]),
    ("xanh dương", [96, 160, 230]),
    ("màu đồng", [214, 128, 60]),
    ("ngọc lục bảo", [64, 170, 150]),
    ("vàng", [240, 200, 70]),
    ("nâu", [128, 82, 52]),
    ("tím", [150, 116, 210]),
];

/// Màu phụ kiện và màu phụ.
pub const TRIM_SWATCHES: [(&str, Rgb); 10] = [
    ("đỏ", [226, 72, 80]),
    ("hồng", [240, 130, 170]),
    ("cam", [240, 150, 70]),
    ("vàng", [240, 190, 60]),
    ("xanh lá", [90, 170, 100]),
    ("xanh", [80, 140, 220]),
    ("tím", [150, 110, 210]),
    ("nâu", [112, 82, 66]),
    ("đen", [46, 44, 54]),
    ("trắng", [252, 250, 246]),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub species: Species,
    pub pattern: Pattern,
    pub fur: Rgb,
    /// Màu phụ, nghĩa tuỳ kiểu lông (xem đầu tệp).
    pub trim: Rgb,
    pub eye: Rgb,
    /// Màu mắt trái khi hai mắt khác màu.
    pub odd_eye: Option<Rgb>,
    pub accessory: Accessory,
    pub accessory_color: Rgb,
    pub chubby: f32,
    pub ear_size: f32,
    pub eye_size: f32,
    pub tail_length: f32,
    /// Độ dày viền sticker, 0..2.
    pub edge: f32,
    pub edge_color: Rgb,
    /// Câu nhân vật nói khi được vuốt ve; trống là không nói.
    pub says: String,
}

/// Câu nói dài nhất, ký tự.
pub const SAYS_MAX: usize = 24;
/// Khoảng độ dày viền sticker.
pub const EDGE_RANGE: (f32, f32) = (0.0, 2.0);

impl Default for Style {
    fn default() -> Self {
        Style::from_appearance(&Appearance::default())
    }
}

impl Style {
    /// Lấy kiểu từ một nhân vật có sẵn, để chỉnh tiếp từ đó.
    pub fn from_appearance(a: &Appearance) -> Self {
        let trim = match a.pattern {
            Pattern::Tabby | Pattern::Solid => a.palette.stripe,
            Pattern::Tuxedo => a.paw_color,
            Pattern::Calico => a.patches.first().map_or(GINGER, |p| p.color),
            Pattern::Points => a.tail_color,
        };
        Self {
            species: a.species,
            pattern: a.pattern,
            fur: a.palette.fur,
            trim,
            eye: a.palette.eye,
            odd_eye: a.odd_eye,
            accessory: a.accessory,
            accessory_color: a.accessory_color,
            chubby: a.chubby,
            ear_size: a.ear_size,
            eye_size: a.eye_size,
            tail_length: a.tail_length,
            edge: a.edge,
            edge_color: a.edge_color,
            says: String::new(),
        }
    }

    /// Màu phụ mặc định hợp với kiểu lông và màu lông, dùng khi người dùng đổi kiểu lông.
    pub fn default_trim(pattern: Pattern, fur: Rgb) -> Rgb {
        match pattern {
            Pattern::Tabby | Pattern::Solid => stripe_of(fur),
            Pattern::Tuxedo => WHITE,
            Pattern::Calico => GINGER,
            Pattern::Points => POINT_BROWN,
        }
    }

    /// Đưa dáng người về khoảng hợp lệ.
    pub fn clamped(mut self) -> Self {
        let (lo, hi) = SHAPE_RANGE;
        for v in [
            &mut self.chubby,
            &mut self.ear_size,
            &mut self.eye_size,
            &mut self.tail_length,
        ] {
            *v = if v.is_finite() { v.clamp(lo, hi) } else { 1.0 };
        }
        let (lo, hi) = EDGE_RANGE;
        self.edge = if self.edge.is_finite() {
            self.edge.clamp(lo, hi)
        } else {
            1.0
        };
        let says = self.says.trim();
        self.says = says.chars().take(SAYS_MAX).collect();
        self
    }
}

const WHITE: Rgb = [252, 250, 246];
const GINGER: Rgb = [240, 150, 70];
const INK: Rgb = [46, 44, 54];
const POINT_BROWN: Rgb = [112, 82, 66];

fn scale(c: Rgb, k: f32) -> Rgb {
    c.map(|v| (v as f32 * k).round().clamp(0.0, 255.0) as u8)
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let mut out = [0; 3];
    for i in 0..3 {
        out[i] = (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    }
    out
}

/// Độ sáng cảm nhận, 0..1.
fn luma(c: Rgb) -> f32 {
    (0.299 * c[0] as f32 + 0.587 * c[1] as f32 + 0.114 * c[2] as f32) / 255.0
}

/// Vằn: tối hơn lông và đậm màu hơn (lông xám thì vẫn xám).
fn stripe_of(fur: Rgb) -> Rgb {
    let d = scale(fur, 0.84);
    let m = (d[0] as f32 + d[1] as f32 + d[2] as f32) / 3.0;
    d.map(|v| (m + (v as f32 - m) * 1.45).round().clamp(0.0, 255.0) as u8)
}

/// Bụng và mõm: lông sáng thì gần trắng kem, lông sẫm thì chỉ sáng hơn một chút.
fn cream_of(fur: Rgb) -> Rgb {
    if luma(fur) < 0.35 {
        mix(fur, [255, 255, 255], 0.2)
    } else {
        mix(fur, [255, 250, 242], 0.78)
    }
}

/// Tên của màu gần nhất trong danh sách.
fn nearest(list: &[(&'static str, Rgb)], c: Rgb) -> &'static str {
    let dist = |a: Rgb| -> i32 { (0..3).map(|i| (a[i] as i32 - c[i] as i32).pow(2)).sum() };
    list.iter()
        .min_by_key(|(_, a)| dist(*a))
        .map_or("", |(n, _)| n)
}

impl Appearance {
    /// Dựng nhân vật từ một kiểu tự tạo.
    pub fn from_style(style: &Style) -> Self {
        let s = style.clone().clamped();
        let fur = s.fur;
        let mut palette = Palette {
            fur,
            fur_shade: scale(fur, 0.88),
            stripe: stripe_of(fur),
            cream: cream_of(fur),
            outline: scale(fur, 0.36),
            eye: s.eye,
            ..Palette::default()
        };
        let (tail, paw, ear) = match s.pattern {
            Pattern::Points => (s.trim, s.trim, s.trim),
            Pattern::Tuxedo => {
                palette.cream = s.trim;
                (fur, s.trim, fur)
            }
            Pattern::Tabby => {
                palette.stripe = s.trim;
                (fur, palette.cream, fur)
            }
            _ => (fur, palette.cream, fur),
        };
        let mut look = Appearance::preset(
            s.species,
            s.pattern,
            palette,
            nearest(&FUR_SWATCHES, fur),
            nearest(&EYE_SWATCHES, s.eye),
            (
                s.accessory,
                nearest(&TRIM_SWATCHES, s.accessory_color),
                s.accessory_color,
            ),
            (tail, paw, ear),
            (s.chubby, s.ear_size, s.eye_size, s.tail_length),
        );
        if s.pattern == Pattern::Calico {
            // Bốn mảng cố định, xen kẽ màu phụ và đen, để kiểu lưu lại luôn ra cùng một con.
            const SPOTS: [(f32, f32, f32); 4] = [
                (-0.55, -0.6, 0.5),
                (0.45, -0.2, 0.45),
                (-0.1, 0.1, 0.4),
                (0.6, -0.85, 0.38),
            ];
            look.patches = SPOTS
                .iter()
                .enumerate()
                .map(|(i, &(x, y, size))| Patch {
                    x,
                    y,
                    size,
                    color: if i % 2 == 0 { s.trim } else { INK },
                })
                .collect();
        }
        if let Some(odd) = s.odd_eye {
            look = look.with_odd_eye(odd, nearest(&EYE_SWATCHES, odd));
        }
        look.edge = s.edge;
        look.edge_color = s.edge_color;
        look
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preset_survives_a_round_trip_through_a_style() {
        for (name, look) in Appearance::characters() {
            let again = Appearance::from_style(&Style::from_appearance(&look));
            assert_eq!(again.species, look.species, "{name}");
            assert_eq!(again.pattern, look.pattern, "{name}");
            assert_eq!(again.palette.fur, look.palette.fur, "{name}");
            assert_eq!(again.palette.eye, look.palette.eye, "{name}");
            assert_eq!(again.accessory, look.accessory, "{name}");
            assert_eq!(again.odd_eye, look.odd_eye, "{name}");
        }
    }

    #[test]
    fn derived_colours_are_darker_and_lighter_than_the_fur() {
        for (_, fur) in FUR_SWATCHES {
            let look = Appearance::from_style(&Style {
                fur,
                pattern: Pattern::Solid,
                ..Style::default()
            });
            let p = look.palette;
            assert!(luma(p.fur_shade) < luma(fur), "{fur:?}");
            assert!(luma(p.outline) < luma(p.fur_shade), "{fur:?}");
            assert!(luma(p.cream) >= luma(fur), "{fur:?}");
        }
    }

    #[test]
    fn trim_means_something_different_for_each_pattern() {
        let red = [226, 72, 80];
        let with = |pattern| {
            Appearance::from_style(&Style {
                pattern,
                trim: red,
                ..Style::default()
            })
        };
        assert_eq!(with(Pattern::Tabby).palette.stripe, red);
        assert_eq!(with(Pattern::Tuxedo).paw_color, red);
        assert_eq!(with(Pattern::Points).tail_color, red);
        assert!(with(Pattern::Calico).patches.iter().any(|p| p.color == red));
    }

    #[test]
    fn description_names_the_nearest_colours() {
        let look = Appearance::from_style(&Style {
            fur: [60, 60, 72],
            eye: [98, 158, 228],
            odd_eye: Some([238, 178, 62]),
            pattern: Pattern::Solid,
            accessory: Accessory::Bow,
            accessory_color: [238, 132, 168],
            ..Style::default()
        });
        assert_eq!(
            look.describe(),
            "Lông mun trơn · mắt xanh dương và hổ phách · thắt nơ hồng"
        );
    }

    #[test]
    fn broken_shape_values_are_brought_back_into_range() {
        let s = Style {
            chubby: f32::NAN,
            ear_size: 9.0,
            ..Style::default()
        }
        .clamped();
        assert_eq!(s.chubby, 1.0);
        assert_eq!(s.ear_size, SHAPE_RANGE.1);
    }
}
