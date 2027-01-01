//! Cửa sổ layered của Win32: mỗi điểm ảnh có alpha riêng, không lấy focus và không
//! hiện trên thanh tác vụ.
//!
//! Bình thường chuột bấm xuyên qua cửa sổ. Khi con trỏ nằm đúng trên hình mèo, ứng dụng
//! tắt chế độ bấm xuyên để cú bấm, lăn chuột tới mèo qua thông điệp của chính cửa sổ này.
//! Không có móc chuột toàn hệ thống: ngoài hình mèo, MiuDesk không thấy cú bấm nào.

use std::cell::Cell;
use std::ffi::c_void;
use std::ptr;
use std::time::Duration;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC,
    GetMonitorInfoW, HBITMAP, HDC, HGDIOBJ, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromPoint, MonitorFromWindow, ReleaseDC, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetLastInputInfo, LASTINPUTINFO, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey,
    ReleaseCapture, SetCapture, UnregisterHotKey,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWL_EXSTYLE, GetClassNameW,
    GetCursorPos, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, HWND_TOPMOST, IDC_HAND,
    LoadCursorW, MA_NOACTIVATE, MSG, PM_REMOVE, PeekMessageW, PostQuitMessage, RegisterClassW,
    SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetCursor,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, TranslateMessage, ULW_ALPHA, UpdateLayeredWindow,
    WM_CAPTURECHANGED, WM_DESTROY, WM_HOTKEY, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN,
    WM_MOUSEACTIVATE, WM_MOUSEWHEEL, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SETCURSOR,
    WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
    WS_POPUP,
};
use windows::core::w;

pub type Error = windows::core::Error;

/// Nút chuột bấm trên mèo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// Chuột trên mèo kể từ lần đọc trước.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MouseInput {
    /// Nút bấm xuống đầu tiên (nếu có).
    pub press: Option<MouseButton>,
    /// Nút trái đang giữ (cửa sổ đang bắt chuột).
    pub held: bool,
    /// Số nấc lăn chuột, dương là lăn lên.
    pub scroll: f32,
}

thread_local! {
    // Thủ tục cửa sổ chạy trên cùng luồng với vòng lặp, nên chỉ cần biến theo luồng.
    static MOUSE: Cell<MouseInput> = const { Cell::new(MouseInput { press: None, held: false, scroll: 0.0 }) };
}

fn record(f: impl FnOnce(&mut MouseInput)) {
    MOUSE.with(|m| {
        let mut v = m.get();
        f(&mut v);
        m.set(v);
    });
}

fn press(button: MouseButton) {
    record(|m| {
        if m.press.is_none() {
            m.press = Some(button);
        }
    });
}

struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    w: i32,
    h: i32,
}

impl Surface {
    fn new(screen: HDC, w: u32, h: u32) -> Result<Self, Error> {
        let (w, h) = (w.max(1) as i32, h.max(1) as i32);
        // AN TOÀN: gọi Win32 trên luồng sở hữu cửa sổ, mọi con trỏ trỏ tới dữ liệu còn sống.
        unsafe {
            let dc = CreateCompatibleDC(Some(screen));
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // từ trên xuống
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits: *mut c_void = ptr::null_mut();
            let bitmap = match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)
            {
                Ok(b) => b,
                Err(e) => {
                    let _ = DeleteDC(dc);
                    return Err(e);
                }
            };
            let old = SelectObject(dc, bitmap.into());
            Ok(Self {
                dc,
                bitmap,
                old,
                bits: bits.cast(),
                w,
                h,
            })
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // AN TOÀN: gọi Win32 trên luồng sở hữu cửa sổ, mọi con trỏ trỏ tới dữ liệu còn sống.
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

pub struct Overlay {
    hwnd: HWND,
    screen: HDC,
    surface: Surface,
    visible: bool,
    click_through: bool,
    /// Độ đục chung của cửa sổ, 0..255.
    opacity: u8,
    /// Đã đăng ký được phím tắt bật/tắt.
    hotkey: bool,
    /// Phím tắt vừa được bấm, chờ app lấy.
    hotkey_pressed: bool,
}

/// Mã phím tắt bật/tắt nhân vật (Ctrl+Alt+Shift+M).
const TOGGLE_HOTKEY: i32 = 1;

// AN TOÀN: Windows gọi hàm này với đúng chữ ký WNDPROC.
unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // AN TOÀN: chỉ dùng hwnd và tham số hệ thống đưa vào, trên luồng sở hữu cửa sổ.
    unsafe {
        match msg {
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            // Bấm vào mèo không kéo focus khỏi ứng dụng đang dùng.
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_SETCURSOR => {
                if let Ok(hand) = LoadCursorW(None, IDC_HAND) {
                    SetCursor(Some(hand));
                }
                LRESULT(1)
            }
            WM_LBUTTONDOWN => {
                press(MouseButton::Left);
                record(|m| m.held = true);
                // Bắt chuột để nhận được lúc nhả dù con trỏ đã ra khỏi hình mèo.
                SetCapture(hwnd);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                record(|m| m.held = false);
                let _ = ReleaseCapture();
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                record(|m| m.held = false);
                LRESULT(0)
            }
            WM_RBUTTONDOWN => {
                press(MouseButton::Right);
                LRESULT(0)
            }
            // Nuốt luôn cú nhả chuột phải để không bật menu ngữ cảnh mặc định.
            WM_RBUTTONUP => LRESULT(0),
            WM_MBUTTONDOWN => {
                press(MouseButton::Middle);
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let delta = ((wp.0 >> 16) & 0xffff) as u16 as i16;
                record(|m| m.scroll += f32::from(delta) / 120.0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

impl Overlay {
    pub fn new(width: u32, height: u32) -> Result<Self, Error> {
        // AN TOÀN: hwnd do chính cửa sổ này tạo và còn hợp lệ.
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let instance = GetModuleHandleW(None)?;
            let class = w!("MiuDeskOverlay");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(wndproc),
                hInstance: instance.into(),
                lpszClassName: class,
                ..Default::default()
            };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE,
                class,
                w!("MiuDesk"),
                WS_POPUP,
                0,
                0,
                width as i32,
                height as i32,
                None,
                None,
                Some(instance.into()),
                None,
            )?;
            let screen = GetDC(None);
            let surface = Surface::new(screen, width, height)?;
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            Ok(Self {
                hwnd,
                screen,
                surface,
                visible: true,
                click_through: true,
                opacity: 255,
                hotkey: false,
                hotkey_pressed: false,
            })
        }
    }

    /// Đổi kích thước vùng vẽ, ví dụ khi đổi tỉ lệ DPI.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), Error> {
        self.surface = Surface::new(self.screen, width, height)?;
        Ok(())
    }

    /// Tỉ lệ DPI của màn hình đang chứa cửa sổ (1.0 = 96 DPI).
    pub fn dpi_scale(&self) -> f32 {
        // AN TOÀN: hwnd còn hợp lệ trong suốt vòng đời Window.
        let dpi = unsafe { GetDpiForWindow(self.hwnd) };
        if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 }
    }

    /// Xử lý thông điệp Windows đang chờ. Trả về `false` khi cần thoát.
    pub fn pump(&mut self) -> bool {
        // AN TOÀN: hwnd còn hợp lệ trong suốt vòng đời Window.
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    return false;
                }
                if msg.message == WM_HOTKEY && msg.wParam.0 == TOGGLE_HOTKEY as usize {
                    self.hotkey_pressed = true;
                    continue;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        true
    }

    /// Đăng ký phím tắt toàn hệ thống Ctrl+Alt+Shift+M để ẩn/hiện nhân vật.
    /// Trả `false` nếu ứng dụng khác đã giữ tổ hợp này; app vẫn chạy bình thường.
    pub fn register_toggle_hotkey(&mut self) -> bool {
        if !self.hotkey {
            let mods = MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT;
            // AN TOÀN: hwnd còn hợp lệ; phím tắt được gỡ trong Drop.
            self.hotkey =
                unsafe { RegisterHotKey(Some(self.hwnd), TOGGLE_HOTKEY, mods, u32::from(b'M')) }
                    .is_ok();
        }
        self.hotkey
    }

    /// Phím tắt bật/tắt có được bấm từ lần gọi trước không.
    pub fn take_hotkey(&mut self) -> bool {
        std::mem::take(&mut self.hotkey_pressed)
    }

    /// Vị trí con trỏ trên toàn màn hình, pixel vật lý.
    pub fn cursor(&self) -> (f32, f32) {
        let mut pt = POINT::default();
        // AN TOÀN: hwnd còn hợp lệ trong suốt vòng đời Window.
        unsafe {
            let _ = GetCursorPos(&mut pt);
        }
        (pt.x as f32, pt.y as f32)
    }

    /// Lấy cú bấm và lăn chuột trên mèo từ lần gọi trước. `held` giữ nguyên tới khi nhả.
    pub fn take_mouse(&self) -> MouseInput {
        MOUSE.with(|m| {
            let v = m.get();
            m.set(MouseInput {
                press: None,
                scroll: 0.0,
                ..v
            });
            v
        })
    }

    /// Bật hay tắt chế độ bấm xuyên qua cửa sổ. Tắt khi con trỏ nằm trên hình mèo.
    pub fn set_click_through(&mut self, on: bool) {
        if on == self.click_through {
            return;
        }
        self.click_through = on;
        // AN TOÀN: hwnd còn hợp lệ; chỉ đổi một bit kiểu mở rộng của chính cửa sổ này.
        unsafe {
            let style = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            let bit = WS_EX_TRANSPARENT.0 as isize;
            let next = if on { style | bit } else { style & !bit };
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, next);
        }
    }

    /// Vùng làm việc (trừ thanh tác vụ) của màn hình gần điểm (x, y) nhất:
    /// trái, trên, phải, dưới, pixel vật lý.
    pub fn work_area(&self, x: f32, y: f32) -> (f32, f32, f32, f32) {
        let pt = POINT {
            x: x as i32,
            y: y as i32,
        };
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // AN TOÀN: info là biến cục bộ có cbSize đúng; HMONITOR do hệ thống trả về.
        let ok = unsafe {
            let monitor = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
            GetMonitorInfoW(monitor, &mut info).as_bool()
        };
        let r = info.rcWork;
        if ok && r.right > r.left && r.bottom > r.top {
            (r.left as f32, r.top as f32, r.right as f32, r.bottom as f32)
        } else {
            (f32::MIN, f32::MIN, f32::MAX, f32::MAX)
        }
    }

    pub fn set_visible(&mut self, visible: bool) {
        if visible != self.visible {
            self.visible = visible;
            // AN TOÀN: hwnd còn hợp lệ trong suốt vòng đời Window.
            unsafe {
                let _ = ShowWindow(self.hwnd, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE });
            }
        }
    }

    /// Đưa cửa sổ lên trên cùng lần nữa, phòng khi cửa sổ khác cũng "luôn nằm trên".
    pub fn raise(&self) {
        // AN TOÀN: hwnd còn hợp lệ trong suốt vòng đời Window.
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    /// Độ đục chung của mèo, 0 (trong suốt) tới 1; áp dụng từ lần `present` kế tiếp.
    pub fn set_opacity(&mut self, opacity: f32) {
        self.opacity = (opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
    }

    /// Thời gian kể từ lần cuối người dùng bấm phím hoặc dùng chuột, ở mọi ứng dụng.
    /// Chỉ đọc một mốc thời gian của hệ thống, không đọc phím nào được bấm.
    pub fn last_input_age(&self) -> Duration {
        let mut info = LASTINPUTINFO {
            cbSize: size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        // AN TOÀN: info là biến cục bộ có cbSize đúng.
        let ok = unsafe { GetLastInputInfo(&mut info).as_bool() };
        if !ok {
            return Duration::MAX;
        }
        // AN TOÀN: GetTickCount không nhận tham số. Hai mốc cùng quấn vòng 49 ngày nên trừ kiểu wrapping.
        let now = unsafe { GetTickCount() };
        Duration::from_millis(now.wrapping_sub(info.dwTime) as u64)
    }

    /// Cửa sổ đang được chọn phủ kín cả màn hình của nó (xem phim, chơi game, trình chiếu).
    /// Màn hình nền và chính cửa sổ mèo không tính.
    pub fn fullscreen_app_active(&self) -> bool {
        // AN TOÀN: chỉ đọc thông tin của cửa sổ do hệ thống trả về; các bộ đệm là biến cục bộ.
        unsafe {
            let fg = GetForegroundWindow();
            if fg.is_invalid() || fg == self.hwnd {
                return false;
            }
            let mut class = [0u16; 32];
            let n = GetClassNameW(fg, &mut class) as usize;
            let class = String::from_utf16_lossy(&class[..n]);
            // Màn hình nền của Explorer cũng phủ kín màn hình.
            if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") {
                return false;
            }
            let mut rect = RECT::default();
            if GetWindowRect(fg, &mut rect).is_err() {
                return false;
            }
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let monitor = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
            if !GetMonitorInfoW(monitor, &mut info).as_bool() {
                return false;
            }
            let m = info.rcMonitor;
            rect.left <= m.left
                && rect.top <= m.top
                && rect.right >= m.right
                && rect.bottom >= m.bottom
        }
    }

    /// Chờ tới lần làm tươi màn hình kế tiếp của trình tổng hợp (DWM).
    /// Trả về `false` nếu DWM không sẵn sàng, khi đó người gọi tự ngủ.
    pub fn wait_vsync(&self) -> bool {
        // AN TOÀN: DwmFlush không nhận tham số.
        unsafe { DwmFlush().is_ok() }
    }

    /// Hiển thị ảnh RGBA đã nhân trước alpha tại (x, y) trên màn hình.
    pub fn present(&mut self, x: i32, y: i32, rgba: &[u8]) -> Result<(), Error> {
        let s = &self.surface;
        let len = (s.w * s.h * 4) as usize;
        assert_eq!(rgba.len(), len, "ảnh không khớp kích thước vùng vẽ");
        // Windows cần BGRA.
        // AN TOÀN: bits do CreateDIBSection cấp, dài đúng len byte và chỉ luồng này ghi.
        let dst = unsafe { std::slice::from_raw_parts_mut(s.bits, len) };
        for (d, c) in dst.chunks_exact_mut(4).zip(rgba.chunks_exact(4)) {
            d[0] = c[2];
            d[1] = c[1];
            d[2] = c[0];
            d[3] = c[3];
        }
        let pos = POINT { x, y };
        let size = SIZE { cx: s.w, cy: s.h };
        let src = POINT::default();
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: self.opacity,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        // AN TOÀN: DC và bitmap do Surface sở hữu, còn sống đến lúc giải phóng.
        unsafe {
            UpdateLayeredWindow(
                self.hwnd,
                Some(self.screen),
                Some(&pos),
                Some(&size),
                Some(s.dc),
                Some(&src),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        // AN TOÀN: DC và bitmap do Surface sở hữu, chỉ giải phóng một lần.
        unsafe {
            if self.hotkey {
                let _ = UnregisterHotKey(Some(self.hwnd), TOGGLE_HOTKEY);
            }
            ReleaseDC(None, self.screen);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
