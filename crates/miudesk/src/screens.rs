//! Chọn vùng nhân vật được đi khi có nhiều màn hình.

/// Vùng được đi: màn hình đang đứng, nới sang màn hình có con trỏ nếu hai màn hình
/// nằm cạnh nhau theo chiều ngang, để nhân vật đi qua được chỗ nối thay vì kẹt ở mép.
/// Sang tới nơi thì lấy sàn của màn hình mới.
pub fn roam_area(x: f32, own: Area, target: Area) -> Area {
    let side_by_side = own.2 <= target.0 + 1.0 || target.2 <= own.0 + 1.0;
    if own == target || !side_by_side {
        return own;
    }
    let (top, bottom) = if (target.0..=target.2).contains(&x) {
        (target.1, target.3)
    } else {
        (own.1, own.3)
    };
    (own.0.min(target.0), top, own.2.max(target.2), bottom)
}

/// Trái, trên, phải, dưới, pixel màn hình.
pub type Area = (f32, f32, f32, f32);

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: Area = (0.0, 0.0, 1920.0, 1040.0);
    const RIGHT: Area = (1920.0, 200.0, 3200.0, 960.0);
    const ABOVE: Area = (0.0, -1080.0, 1920.0, -40.0);

    #[test]
    fn walks_across_to_the_screen_beside() {
        // Con trỏ ở màn phải: được đi tới mép xa của màn phải, sàn vẫn là màn trái.
        assert_eq!(roam_area(1800.0, LEFT, RIGHT), (0.0, 0.0, 3200.0, 1040.0));
        // Bước qua chỗ nối rồi thì đứng trên sàn màn phải.
        assert_eq!(roam_area(1950.0, LEFT, RIGHT), (0.0, 200.0, 3200.0, 960.0));
    }

    #[test]
    fn stays_on_its_screen_otherwise() {
        assert_eq!(roam_area(500.0, LEFT, LEFT), LEFT);
        // Màn hình xếp chồng: không nhảy lên màn trên.
        assert_eq!(roam_area(500.0, LEFT, ABOVE), LEFT);
    }
}
