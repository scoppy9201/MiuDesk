//! Mở thử cửa sổ cài đặt: `cargo run -p miu-settings --example settings`.
//! Nên đặt `APPDATA` (hoặc `HOME`) sang thư mục tạm để không đụng cấu hình thật.

fn main() {
    miu_settings::run(miu_settings::Hooks::default());
}
