//! Nhịp vẽ theo việc mèo đang làm: càng ít chuyển động càng ít khung hình, để đỡ tốn pin.

use std::time::Duration;

use miu_core::State;

/// Ngủ: 15 khung hình mỗi giây là đủ cho nhịp thở.
pub const SLEEPING: Duration = Duration::from_micros(66_667);
/// Ngồi hay đứng yên, con trỏ cũng yên: 30 khung hình mỗi giây.
pub const RESTING: Duration = Duration::from_micros(33_333);
/// Con trỏ dịch dưới tốc độ này (pixel mỗi giây) coi như đang yên.
const STILL_CURSOR: f32 = 30.0;

/// Khoảng cách giữa hai khung hình. `None` nghĩa là bám nhịp màn hình (60 Hz trở lên).
pub fn frame_interval(state: State, cursor_speed: f32, hovered: bool) -> Option<Duration> {
    if hovered {
        // Con trỏ nằm trên mèo: sắp có cú bấm, vẽ đủ nhịp để phản hồi tức thì.
        return None;
    }
    match state {
        State::Sleep => Some(SLEEPING),
        State::Idle | State::Sit if cursor_speed < STILL_CURSOR => Some(RESTING),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_states_follow_the_display() {
        for state in [
            State::Walk,
            State::Run,
            State::Pounce,
            State::Crouch,
            State::Startled,
            State::Dragged,
            State::Swat,
            State::Petted,
            State::Rolling,
            State::Dizzy,
            State::Yawn,
            State::Groom,
        ] {
            assert_eq!(frame_interval(state, 0.0, false), None, "{state:?}");
        }
    }

    #[test]
    fn resting_slows_down_and_sleeping_slows_down_more() {
        assert_eq!(frame_interval(State::Sit, 0.0, false), Some(RESTING));
        assert_eq!(frame_interval(State::Idle, 10.0, false), Some(RESTING));
        assert_eq!(frame_interval(State::Sleep, 500.0, false), Some(SLEEPING));
        assert!(SLEEPING > RESTING);
    }

    #[test]
    fn a_moving_cursor_or_hovering_restores_full_speed() {
        assert_eq!(frame_interval(State::Sit, 400.0, false), None);
        assert_eq!(frame_interval(State::Sleep, 0.0, true), None);
        assert_eq!(frame_interval(State::Sit, 0.0, true), None);
    }
}
