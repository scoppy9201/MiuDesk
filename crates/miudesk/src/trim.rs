//! Khi nào trả bộ nhớ thừa cho hệ điều hành.
//!
//! App chạy nền cả ngày nên chỉ nên giữ phần bộ nhớ đang thật sự dùng. Lúc khởi động
//! (nạp phông, tổng hợp âm thanh, dựng cửa sổ) dùng nhiều hơn hẳn lúc chạy đều, nên
//! trả lại một lần sau khi đã ổn định, rồi mỗi khi nhân vật chuyển sang lúc yên:
//! ngủ, tạm dừng, nhường màn hình cho ứng dụng toàn màn hình.

use std::time::{Duration, Instant};

/// Chờ bấy nhiêu sau khi khởi động rồi mới trả bộ nhớ lần đầu.
const AFTER_START: Duration = Duration::from_secs(5);
/// Không trả dồn dập: mỗi lần cách nhau ít nhất chừng này.
const MIN_GAP: Duration = Duration::from_secs(60);

pub struct Trimmer {
    started: Instant,
    last: Option<Instant>,
    was_quiet: bool,
}

impl Trimmer {
    pub fn new(now: Instant) -> Self {
        Self {
            started: now,
            last: None,
            was_quiet: false,
        }
    }

    /// Gọi mỗi khung hình; `quiet` là nhân vật đang ngủ, tạm dừng hoặc bị ẩn.
    /// Trả `true` khi nên trả bộ nhớ ngay lúc này.
    pub fn due(&mut self, now: Instant, quiet: bool) -> bool {
        let became_quiet = quiet && !self.was_quiet;
        self.was_quiet = quiet;
        let want = match self.last {
            None => now.duration_since(self.started) >= AFTER_START,
            Some(last) => became_quiet && now.duration_since(last) >= MIN_GAP,
        };
        if want {
            self.last = Some(now);
        }
        want
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_once_after_start_then_only_when_going_quiet() {
        let t0 = Instant::now();
        let mut t = Trimmer::new(t0);
        assert!(!t.due(t0 + Duration::from_secs(1), false));
        assert!(t.due(t0 + Duration::from_secs(6), false));
        assert!(!t.due(t0 + Duration::from_secs(7), false));
        // Ngủ quá sớm sau lần trước: bỏ qua.
        assert!(!t.due(t0 + Duration::from_secs(20), true));
        assert!(!t.due(t0 + Duration::from_secs(21), false));
        // Đủ lâu rồi mới ngủ lại: trả bộ nhớ đúng một lần.
        assert!(t.due(t0 + Duration::from_secs(100), true));
        assert!(!t.due(t0 + Duration::from_secs(101), true));
        assert!(!t.due(t0 + Duration::from_secs(300), true));
    }
}
