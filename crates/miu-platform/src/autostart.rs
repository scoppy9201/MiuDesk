//! Chạy cùng Windows qua khoá `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
//! Chỉ ghi cho người dùng hiện tại, không cần quyền quản trị.

use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::{HSTRING, PCWSTR, w};

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const VALUE: PCWSTR = w!("MiuDesk");

pub fn is_enabled() -> bool {
    // AN TOÀN: chuỗi UTF-16 kết thúc bằng 0 và bộ đệm sống đến hết lời gọi registry.
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            VALUE,
            RRF_RT_REG_SZ,
            None,
            None,
            None,
        )
        .is_ok()
    }
}

/// Bật hoặc tắt tự chạy; khi bật, ghi đường dẫn của tệp đang chạy.
pub fn set_enabled(enabled: bool) -> Result<(), String> {
    // AN TOÀN: chuỗi UTF-16 kết thúc bằng 0 và bộ đệm sống đến hết lời gọi registry.
    unsafe {
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let command = HSTRING::from(format!("\"{}\"", exe.display()));
            let bytes = (command.len() + 1) * 2; // kể cả ký tự kết thúc
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN_KEY,
                VALUE,
                REG_SZ.0,
                Some(command.as_ptr().cast()),
                bytes as u32,
            )
            .ok()
            .map_err(|e| e.to_string())
        } else if is_enabled() {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, VALUE)
                .ok()
                .map_err(|e| e.to_string())
        } else {
            Ok(())
        }
    }
}
