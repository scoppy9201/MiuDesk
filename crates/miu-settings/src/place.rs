//! Đổi chỗ và cỡ cửa sổ cài đặt: mở rộng khi vào trình tạo nhân vật, thu lại khi rời đi.
//!
//! GPUI chỉ đổi được cỡ (giữ nguyên góc trái trên), nên hộp ở góc phải dưới màn hình sẽ
//! tràn ra ngoài. Trên Windows tự đặt cả vị trí lẫn cỡ cho cửa sổ nằm gọn trong màn hình.

use gpui::{App, Bounds, Pixels, Size, Window, point, px, size};

/// Cỡ mong muốn của trình tạo nhân vật.
pub const STUDIO: Size<Pixels> = size(px(1120.), px(780.));

/// Chỗ mới cho cửa sổ cỡ `want`: giữ mép phải và mép dưới của cửa sổ hiện tại, rồi ép
/// vào vùng làm việc của màn hình.
pub fn grown(current: Bounds<Pixels>, want: Size<Pixels>, area: Bounds<Pixels>) -> Bounds<Pixels> {
    let margin = px(12.);
    let w = want.width.min(area.size.width - margin * 2.);
    let h = want.height.min(area.size.height - margin * 2.);
    let right = current.origin.x + current.size.width;
    let bottom = current.origin.y + current.size.height;
    let min_x = area.origin.x + margin;
    let min_y = area.origin.y + margin;
    let max_x = area.origin.x + area.size.width - margin - w;
    let max_y = area.origin.y + area.size.height - margin - h;
    let x = (right - w).max(min_x).min(max_x);
    let y = (bottom - h).max(min_y).min(max_y);
    Bounds {
        origin: point(x, y),
        size: size(w, h),
    }
}

/// Đặt cửa sổ vào `to`; nơi không đặt được vị trí thì chỉ đổi cỡ.
pub fn move_to(window: &mut Window, to: Bounds<Pixels>) {
    #[cfg(windows)]
    if set_native(window, to) {
        return;
    }
    window.resize(to.size);
}

/// Vùng làm việc của màn hình đang chứa cửa sổ.
pub fn work_area(window: &Window, cx: &App) -> Option<Bounds<Pixels>> {
    window
        .display(cx)
        .or_else(|| cx.primary_display())
        .map(|d| d.visible_bounds())
}

#[cfg(windows)]
fn set_native(window: &Window, to: Bounds<Pixels>) -> bool {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos};
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return false;
    };
    let RawWindowHandle::Win32(h) = handle.as_raw() else {
        return false;
    };
    let k = window.scale_factor();
    let px = |v: Pixels| (f32::from(v) * k).round() as i32;
    let hwnd = HWND(h.hwnd.get() as *mut _);
    // AN TOÀN: hwnd là cửa sổ của chính tiến trình này, lấy từ GPUI ngay trước khi gọi.
    unsafe {
        SetWindowPos(
            hwnd,
            None,
            px(to.origin.x),
            px(to.origin.y),
            px(to.size.width),
            px(to.size.height),
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds {
            origin: point(px(x), px(y)),
            size: size(px(w), px(h)),
        }
    }

    #[test]
    fn growing_keeps_the_corner_and_stays_on_screen() {
        let area = b(0., 0., 1920., 1040.);
        let got = grown(b(1448., 308., 460., 720.), STUDIO, area);
        assert_eq!(got, b(788., 248., 1120., 780.));
        let small = grown(b(500., 100., 460., 720.), STUDIO, b(0., 0., 1280., 700.));
        assert_eq!(small, b(12., 12., 1120., 676.));
    }
}
