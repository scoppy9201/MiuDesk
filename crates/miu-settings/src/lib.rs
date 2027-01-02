//! Cửa sổ cài đặt của MiuDesk, dựng bằng GPUI và gpui-component như ZEXA.
//!
//! Chạy được trên Windows, Linux và macOS. Phần riêng của từng hệ điều hành (chạy cùng
//! Windows) được truyền vào qua `Hooks`, nên crate này không phụ thuộc `miu-platform`.

mod look;
mod preview;
mod stage;
mod stage_view;
mod theme;
mod view;

use gpui::{App, AppContext as _, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use gpui_component::Root;

pub use look::{appearance, to_saved, to_style};
pub use preview::{Portrait, portrait, portrait_of};

/// Những việc phụ thuộc hệ điều hành, do app truyền vào.
#[derive(Clone, Copy, Default)]
pub struct Hooks {
    /// Đọc trạng thái chạy cùng hệ điều hành; `None` là không hỗ trợ.
    pub autostart_get: Option<fn() -> bool>,
    /// Bật/tắt chạy cùng hệ điều hành; `None` là ẩn tuỳ chọn này.
    pub autostart_set: Option<fn(bool) -> Result<(), String>>,
}

/// Mở cửa sổ cài đặt và chạy tới khi người dùng đóng nó.
pub fn run(hooks: Hooks) {
    gpui_platform::application().run(move |cx: &mut App| {
        gpui_component::init(cx);
        theme::apply(theme::palette(&miu_config::Config::load().theme), cx);
        let bounds = Bounds::centered(None, size(px(980.), px(720.)), cx);
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Cài đặt MiuDesk".into()),
                ..Default::default()
            }),
            window_min_size: Some(size(px(880.), px(640.))),
            app_id: Some("miudesk".into()),
            ..Default::default()
        };
        cx.spawn(async move |cx| {
            let opened = cx
                .open_window(opts, move |window, cx| {
                    let view = cx.new(|cx| view::SettingsView::new(hooks, window, cx));
                    cx.new(|cx| Root::new(view, window, cx))
                })
                .await;
            if let Err(e) = opened {
                eprintln!("Không mở được cửa sổ cài đặt: {e}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        // Đóng cửa sổ là thoát hẳn.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
    });
}
