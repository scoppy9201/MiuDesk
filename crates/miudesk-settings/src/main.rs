//! Cửa sổ cài đặt MiuDesk. Khay của `miudesk.exe` mở tệp này thành tiến trình riêng:
//! con vật không phải nạp GPUI, còn đóng cửa sổ là trả hết bộ nhớ.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() {
    #[cfg(windows)]
    let hooks = miu_settings::Hooks {
        autostart_get: Some(miu_platform::autostart::is_enabled),
        autostart_set: Some(miu_platform::autostart::set_enabled),
    };
    #[cfg(not(windows))]
    let hooks = miu_settings::Hooks::default();
    miu_settings::run(hooks);
}
