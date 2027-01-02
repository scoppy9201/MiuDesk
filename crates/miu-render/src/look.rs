//! Đổi qua lại giữa kiểu lưu trong cấu hình (`SavedStyle`) và kiểu để vẽ (`Style`), và chọn
//! ngoại hình cho tên đang dùng. Nằm ở đây để cả con vật lẫn cửa sổ cài đặt dùng chung
//! mà con vật không phải kéo theo bộ giao diện.

use crate::{Accessory, Appearance, Pattern, Species, Style};
use miu_config::{Config, SavedStyle};

/// Ngoại hình ứng với cấu hình: kiểu tự tạo trùng tên, nếu không thì theo tên.
pub fn appearance(cfg: &Config) -> Appearance {
    match cfg.custom() {
        Some(saved) => Appearance::from_style(&to_style(saved)),
        None => Appearance::from_name(&cfg.name),
    }
}

/// Mã lạ (tệp sửa tay, bản mới hơn) thì dùng giá trị mặc định.
pub fn to_style(s: &SavedStyle) -> Style {
    Style {
        species: Species::from_id(&s.species).unwrap_or_default(),
        pattern: Pattern::from_id(&s.pattern).unwrap_or(Pattern::Tabby),
        fur: s.fur,
        trim: s.trim,
        eye: s.eye,
        odd_eye: s.odd_eye,
        accessory: Accessory::from_id(&s.accessory).unwrap_or(Accessory::None),
        accessory_color: s.accessory_color,
        chubby: s.chubby,
        ear_size: s.ear_size,
        eye_size: s.eye_size,
        tail_length: s.tail_length,
        edge: s.edge,
        edge_color: s.edge_color,
        says: s.says.clone(),
    }
    .clamped()
}

pub fn to_saved(name: &str, s: &Style) -> SavedStyle {
    SavedStyle {
        name: name.trim().to_string(),
        species: s.species.id().into(),
        pattern: s.pattern.id().into(),
        fur: s.fur,
        trim: s.trim,
        eye: s.eye,
        odd_eye: s.odd_eye,
        accessory: s.accessory.id().into(),
        accessory_color: s.accessory_color,
        chubby: s.chubby,
        ear_size: s.ear_size,
        eye_size: s.eye_size,
        tail_length: s.tail_length,
        edge: s.edge,
        edge_color: s.edge_color,
        says: s.says.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_sayings_and_wild_edges_are_tamed() {
        let s = SavedStyle {
            edge: f32::NAN,
            says: "  một câu rất rất dài quá hai mươi bốn ký tự  ".into(),
            ..SavedStyle::default()
        };
        let st = to_style(&s);
        assert_eq!(st.edge, 1.0);
        assert_eq!(st.says.chars().count(), miu_render_says_max());
        assert!(!st.says.starts_with(' '));
    }

    fn miu_render_says_max() -> usize {
        crate::SAYS_MAX
    }

    #[test]
    fn a_style_survives_saving_and_loading() {
        let style = Style {
            species: Species::Fox,
            pattern: Pattern::Points,
            odd_eye: Some([1, 2, 3]),
            accessory: Accessory::Scarf,
            chubby: 1.2,
            edge: 1.5,
            edge_color: [10, 20, 30],
            says: "Meo!".into(),
            ..Style::default()
        };
        assert_eq!(to_style(&to_saved(" Lửa ", &style)), style);
        assert_eq!(to_saved(" Lửa ", &style).name, "Lửa");
    }

    #[test]
    fn the_saved_style_wins_over_a_preset_with_the_same_name() {
        let mut cfg = Config {
            name: "Miu".into(),
            ..Config::default()
        };
        let fox = Style {
            species: Species::Fox,
            ..Style::default()
        };
        cfg.put_style(to_saved("miu", &fox));
        assert_eq!(appearance(&cfg).species, Species::Fox);
        cfg.styles.clear();
        assert_eq!(appearance(&cfg).species, Species::Cat);
    }

    #[test]
    fn unknown_ids_fall_back_instead_of_failing() {
        let s = SavedStyle {
            species: "unicorn".into(),
            pattern: "plaid".into(),
            accessory: "crown".into(),
            ..SavedStyle::default()
        };
        let st = to_style(&s);
        assert_eq!(st.species, Species::Cat);
        assert_eq!(st.pattern, Pattern::Tabby);
        assert_eq!(st.accessory, Accessory::None);
    }
}
