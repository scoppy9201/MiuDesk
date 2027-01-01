//! Lúc nào nên ẩn hay làm mờ nhân vật để không cản việc của người dùng.
//!
//! - Đang gõ phím (có thao tác mà chuột đứng yên): mờ dần còn `typing_opacity`.
//! - Có ứng dụng toàn màn hình (phim, game, trình chiếu): ẩn hẳn.
//! - Người dùng bật "tự ẩn" và không đụng tới máy đủ lâu: mờ dần rồi ẩn, động chuột
//!   hay phím là hiện lại.
//!
//! Chỉ dựa vào mốc thời gian của lần thao tác cuối, không đọc phím nào được bấm.

use std::time::Duration;

/// Độ đục mặc định khi đang gõ phím.
pub const TYPING_OPACITY: f32 = 0.3;
/// Chuột phải đứng yên bấy lâu thì thao tác gần đây mới được coi là gõ phím.
const STILL_FOR: f32 = 0.6;
/// Thao tác cuối trong khoảng này thì coi là vẫn đang gõ.
const TYPED_WITHIN: Duration = Duration::from_millis(800);
/// Hằng số thời gian của hiệu ứng mờ, giây.
const FADE: f32 = 0.25;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub visible: bool,
    pub opacity: f32,
}

#[derive(Debug)]
pub struct Presence {
    still: f32,
    opacity: f32,
    /// Không thao tác bấy lâu thì ẩn; `None` là không bao giờ tự ẩn.
    pub hide_after: Option<Duration>,
    /// Độ đục khi đang gõ phím; 1 là không mờ.
    pub typing_opacity: f32,
}

impl Default for Presence {
    fn default() -> Self {
        Self {
            still: 0.0,
            opacity: 1.0,
            hide_after: None,
            typing_opacity: TYPING_OPACITY,
        }
    }
}

impl Presence {
    /// `hovered`: con trỏ đang trên nhân vật hoặc đang xách nó, khi đó luôn hiện rõ.
    pub fn update(
        &mut self,
        dt: f32,
        cursor_moved: bool,
        input_age: Duration,
        fullscreen: bool,
        hovered: bool,
    ) -> Shown {
        self.still = if cursor_moved { 0.0 } else { self.still + dt };
        let typing = self.still > STILL_FOR && input_age < TYPED_WITHIN;
        let away = self.hide_after.is_some_and(|after| input_age >= after);
        let target = if hovered {
            1.0
        } else if away {
            0.0
        } else if typing {
            self.typing_opacity
        } else {
            1.0
        };
        // Ẩn thì mờ chậm cho êm; hiện lại thì nhanh như khi thôi gõ.
        let fade = if target == 0.0 { FADE * 4.0 } else { FADE };
        self.opacity += (target - self.opacity) * (1.0 - (-dt / fade).exp());
        Shown {
            visible: !fullscreen && self.opacity > 0.02,
            opacity: self.opacity,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn run(p: &mut Presence, secs: f32, moved: bool, age_ms: u64) -> Shown {
        let mut out = p.update(DT, moved, Duration::from_millis(age_ms), false, false);
        for _ in 0..(secs / DT) as usize {
            out = p.update(DT, moved, Duration::from_millis(age_ms), false, false);
        }
        out
    }

    #[test]
    fn typing_with_a_still_mouse_fades_then_comes_back() {
        let mut p = Presence::default();
        let typing = run(&mut p, 2.0, false, 50);
        assert!((typing.opacity - TYPING_OPACITY).abs() < 0.02, "{typing:?}");
        // Thôi gõ: mốc thao tác cuối cũ dần, nhân vật hiện rõ lại.
        let idle = run(&mut p, 2.0, false, 5_000);
        assert!(idle.opacity > 0.98, "{idle:?}");
    }

    #[test]
    fn hides_after_the_chosen_idle_time_and_returns_on_input() {
        let mut p = Presence {
            hide_after: Some(Duration::from_secs(60)),
            ..Presence::default()
        };
        assert!(run(&mut p, 1.0, false, 30_000).visible, "chưa tới giờ ẩn");
        let gone = run(&mut p, 5.0, false, 61_000);
        assert!(!gone.visible, "{gone:?}");
        let back = run(&mut p, 1.0, true, 10);
        assert!(back.visible && back.opacity > 0.95, "{back:?}");
    }

    #[test]
    fn never_hides_when_turned_off() {
        let mut p = Presence::default();
        assert!(run(&mut p, 3.0, false, 3_600_000).visible);
    }

    #[test]
    fn typing_opacity_follows_the_setting() {
        let mut p = Presence {
            typing_opacity: 1.0,
            ..Presence::default()
        };
        let out = run(&mut p, 2.0, false, 50);
        assert!(out.opacity > 0.99, "{out:?}");
        p.typing_opacity = 0.6;
        let out = run(&mut p, 2.0, false, 50);
        assert!((out.opacity - 0.6).abs() < 0.02, "{out:?}");
    }

    #[test]
    fn moving_the_mouse_is_not_typing() {
        let mut p = Presence::default();
        let out = run(&mut p, 2.0, true, 10);
        assert!(out.opacity > 0.99, "{out:?}");
    }

    #[test]
    fn hovering_keeps_it_clear_and_fullscreen_hides_it() {
        let mut p = Presence::default();
        run(&mut p, 1.0, false, 50);
        let hovered = (0..120)
            .map(|_| p.update(DT, false, Duration::from_millis(50), false, true))
            .last()
            .unwrap();
        assert!(hovered.opacity > 0.98);
        let full = p.update(DT, true, Duration::ZERO, true, false);
        assert!(!full.visible);
    }
}
