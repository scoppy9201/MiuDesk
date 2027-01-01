//! Cửa sổ layered của Win32: mỗi điểm ảnh có alpha riêng, chuột bấm xuyên qua,
//! không lấy focus và không hiện trên thanh tác vụ.

use std::ffi::c_void;
use std::ptr;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, HBITMAP,
    HDC, HGDIOBJ, ReleaseDC, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, HWND_TOPMOST,
    MSG, PM_REMOVE, PeekMessageW, PostQuitMessage, RegisterClassW, SW_HIDE, SW_SHOWNOACTIVATE,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos, ShowWindow, TranslateMessage, ULW_ALPHA,
    UpdateLayeredWindow, WM_DESTROY, WM_QUIT, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::w;

pub type Error = windows::core::Error;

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
}

// AN TOÀN: Windows gọi hàm này với đúng chữ ký WNDPROC.
unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // AN TOÀN: chỉ chuyển tiếp tham số hệ thống đưa vào.
    unsafe {
        if msg == WM_DESTROY {
            PostQuitMessage(0);
            return LRESULT(0);
        }
        DefWindowProcW(hwnd, msg, wp, lp)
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
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        true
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

    /// Nút chuột trái đang được giữ (ở bất kỳ ứng dụng nào).
    pub fn left_down(&self) -> bool {
        // AN TOÀN: GetAsyncKeyState không nhận con trỏ nào.
        unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0 }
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
            SourceConstantAlpha: 255,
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
            ReleaseDC(None, self.screen);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
