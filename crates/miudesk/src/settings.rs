//! Cửa sổ cài đặt: chạy `miudesk --settings` (khay mở nó thành tiến trình riêng, nên
//! đóng cửa sổ là trả hết bộ nhớ). Giao diện nằm ở crate `miu-settings`.

pub fn run() -> Result<(), String> {
    miu_settings::run(miu_settings::Hooks {
        autostart_get: Some(miu_platform::autostart::is_enabled),
        autostart_set: Some(miu_platform::autostart::set_enabled),
    });
    Ok(())
}
