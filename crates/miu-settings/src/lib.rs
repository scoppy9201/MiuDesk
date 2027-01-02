//! Cửa sổ cài đặt của MiuDesk, dựng bằng GPUI và gpui-component như ZEXA.
//!
//! Chạy được trên Windows, Linux và macOS. Phần riêng của từng hệ điều hành (chạy cùng
//! Windows) được truyền vào qua `Hooks`, nên crate này không phụ thuộc `miu-platform`.

mod place;
mod preview;
mod stage;
mod stage_view;
mod theme;
mod view;

use gpui::{
    App, AppContext as _, Bounds, Pixels, Size, TitlebarOptions, WindowBounds, WindowOptions,
    point, px, size,
};
use gpui_component::{Root, TitleBar};

pub use miu_render::{appearance, to_saved, to_style};
pub use preview::{Portrait, portrait, portrait_of};

/// Những việc phụ thuộc hệ điều hành, do app truyền vào.
#[derive(Clone, Copy, Default)]
pub struct Hooks {
    /// Đọc trạng thái chạy cùng hệ điều hành; `None` là không hỗ trợ.
    pub autostart_get: Option<fn() -> bool>,
    /// Bật/tắt chạy cùng hệ điều hành; `None` là ẩn tuỳ chọn này.
    pub autostart_set: Option<fn(bool) -> Result<(), String>>,
}

/// Cỡ hộp cài đặt khi mới mở.
const PANEL: Size<Pixels> = size(px(460.), px(720.));

/// Hộp nhỏ ở góc phải dưới màn hình chính, ngay trên thanh tác vụ, như bảng bật ra từ
/// biểu tượng ở khay hệ thống. Màn hình thấp thì hộp thấp lại cho vừa.
fn corner_bounds(cx: &App) -> Bounds<Pixels> {
    let Some(display) = cx.primary_display() else {
        return Bounds::centered(None, PANEL, cx);
    };
    let area = display.visible_bounds();
    let margin = px(12.);
    let h = PANEL.height.min(area.size.height - margin * 2.);
    let sz = size(PANEL.width, h);
    let origin = point(
        area.origin.x + area.size.width - sz.width - margin,
        area.origin.y + area.size.height - sz.height - margin,
    );
    Bounds { origin, size: sz }
}

/// Mở cửa sổ cài đặt và chạy tới khi người dùng đóng nó.
pub fn run(hooks: Hooks) {
    gpui_platform::application().run(move |cx: &mut App| {
        gpui_component::init(cx);
        view::bind_keys(cx);
        theme::apply(theme::palette(&miu_config::Config::load().theme), cx);
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(corner_bounds(cx))),
            titlebar: Some(TitlebarOptions {
                title: Some("Cài đặt MiuDesk".into()),
                ..TitleBar::title_bar_options()
            }),
            window_min_size: Some(size(px(400.), px(480.))),
            app_id: Some("miudesk".into()),
            ..TitleBar::window_options()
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
