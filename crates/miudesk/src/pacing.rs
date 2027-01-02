//! Nhịp vẽ theo việc mèo đang làm: càng ít chuyển động càng ít khung hình, để đỡ tốn pin.

use std::time::{Duration, Instant};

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

/// Cứ chừng này lại bám nhịp màn hình vài khung để đo lại tần số quét (đổi màn hình, đổi chế độ).
const PROBE_EVERY: Duration = Duration::from_secs(2);
/// Hai lần chờ nhịp màn hình cách nhau lâu hơn mức này thì không dùng để đo.
const PROBE_MAX_GAP: Duration = Duration::from_millis(50);

/// Cách chờ tới khung hình sau.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wait {
    /// Chờ màn hình quét xong (DWM), rồi báo lại bằng `Pacer::vsynced`.
    Vsync,
    /// Ngủ một quãng.
    Sleep(Duration),
}

/// Thời gian tối thiểu giữa hai khung hình khi giới hạn `max_fps` khung mỗi giây.
pub fn budget(max_fps: u32) -> Duration {
    Duration::from_secs(1) / max_fps.max(1)
}

/// Giữ nhịp vẽ không vượt `max_fps`: màn hình quét chậm hơn mức đó thì bám nhịp màn hình
/// cho mượt, quét nhanh hơn (120, 144 Hz) thì tự ngủ cho đủ khoảng.
#[derive(Debug, Default)]
pub struct Pacer {
    /// Chu kỳ quét đo được của màn hình.
    period: Option<Duration>,
    last_vsync: Option<Instant>,
    probed_at: Option<Instant>,
}

impl Pacer {
    /// `interval` lấy từ `frame_interval`; `started` là lúc bắt đầu khung hình này.
    pub fn plan(
        &mut self,
        interval: Option<Duration>,
        max_fps: u32,
        started: Instant,
        now: Instant,
    ) -> Wait {
        let budget = budget(max_fps);
        let elapsed = now.saturating_duration_since(started);
        if let Some(interval) = interval {
            self.last_vsync = None;
            return Wait::Sleep(interval.max(budget).saturating_sub(elapsed));
        }
        let stale = self
            .probed_at
            .is_none_or(|at| now.saturating_duration_since(at) > PROBE_EVERY);
        match self.period {
            Some(period) if !stale && period * 10 < budget * 9 => {
                self.last_vsync = None;
                Wait::Sleep(budget.saturating_sub(elapsed))
            }
            _ => Wait::Vsync,
        }
    }

    /// Báo vừa chờ xong nhịp màn hình lúc `at`; hai lần liền nhau cho biết chu kỳ quét.
    pub fn vsynced(&mut self, at: Instant) {
        if let Some(prev) = self.last_vsync {
            let gap = at.saturating_duration_since(prev);
            if gap < PROBE_MAX_GAP {
                self.period = Some(match self.period {
                    Some(p) => (p * 3 + gap) / 4,
                    None => gap,
                });
                self.probed_at = Some(at);
            }
        }
        self.last_vsync = Some(at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    /// Chạy `frames` khung, mỗi khung vẽ mất 2 ms, màn hình quét mỗi `period`; trả về số
    /// khung hình đã vẽ trong một giây.
    fn simulate(period: Duration, max_fps: u32, interval: Option<Duration>) -> usize {
        let t0 = Instant::now();
        let mut pacer = Pacer::default();
        let mut now = t0;
        let mut frames = 0;
        while now - t0 < Duration::from_secs(1) {
            let started = now;
            frames += 1;
            now += 2 * MS;
            match pacer.plan(interval, max_fps, started, now) {
                Wait::Sleep(d) => now += d,
                Wait::Vsync => {
                    // Tới lần quét kế tiếp tính từ t0.
                    let k = (now - t0).as_nanos() / period.as_nanos() + 1;
                    now = t0 + period * k as u32;
                    pacer.vsynced(now);
                }
            }
        }
        frames
    }

    #[test]
    fn never_renders_faster_than_the_cap_on_a_fast_display() {
        let hz144 = Duration::from_micros(6_944);
        for cap in [30, 60, 120] {
            let n = simulate(hz144, cap, None);
            // Vài khung đầu bám nhịp màn hình để đo tần số quét.
            assert!(n <= cap as usize + 4, "{cap}: {n}");
            assert!(n + 6 >= cap as usize, "{cap}: {n}");
        }
    }

    #[test]
    fn a_slow_display_keeps_vsync_and_its_own_rate() {
        let hz60 = Duration::from_micros(16_667);
        let n = simulate(hz60, 120, None);
        assert!((58..=61).contains(&n), "{n}");
        let n = simulate(hz60, 30, None);
        assert!((29..=33).contains(&n), "{n}");
    }

    #[test]
    fn resting_interval_is_never_shorter_than_the_cap() {
        let hz60 = Duration::from_micros(16_667);
        assert!(simulate(hz60, 30, Some(Duration::from_millis(10))) <= 31);
        assert!(simulate(hz60, 120, Some(SLEEPING)) <= 16);
        assert_eq!(budget(0), Duration::from_secs(1));
    }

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
