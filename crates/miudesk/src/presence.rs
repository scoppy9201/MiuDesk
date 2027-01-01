//! Lúc nào nên ẩn hay làm mờ nhân vật để không cản việc của người dùng.
//!
//! - Đang gõ phím (có thao tác mà chuột đứng yên): mờ dần còn `TYPING_OPACITY`.
//! - Có ứng dụng toàn màn hình (phim, game, trình chiếu): ẩn hẳn.
//!
//! Chỉ dựa vào mốc thời gian của lần thao tác cuối, không đọc phím nào được bấm.

use std::time::Duration;

/// Độ đục khi đang gõ phím.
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
}

impl Default for Presence {
    fn default() -> Self {
        Self {
            still: 0.0,
            opacity: 1.0,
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
        let target = if typing && !hovered {
            TYPING_OPACITY
        } else {
            1.0
        };
        self.opacity += (target - self.opacity) * (1.0 - (-dt / FADE).exp());
        Shown {
            visible: !fullscreen,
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
