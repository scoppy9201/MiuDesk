use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use miu_render::Palette;

pub enum Action {
    TogglePause,
    Quit,
}

/// Biểu tượng ở khay hệ thống với menu tiếng Việt.
pub struct Tray {
    _icon: TrayIcon,
    pause: MenuItem,
    quit: MenuItem,
}

impl Tray {
    pub fn new(palette: &Palette) -> Result<Self, Box<dyn std::error::Error>> {
        let pause = MenuItem::new("Tạm ẩn", true, None);
        let quit = MenuItem::new("Thoát MiuDesk", true, None);
        let menu = Menu::new();
        menu.append_items(&[&pause, &PredefinedMenuItem::separator(), &quit])?;
        let icon = Icon::from_rgba(miu_render::icon_rgba(palette, 32), 32, 32)?;
        let tray = TrayIconBuilder::new()
            .with_tooltip("MiuDesk – người bạn nhỏ trên màn hình")
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .build()?;
        Ok(Self {
            _icon: tray,
            pause,
            quit,
        })
    }

    pub fn poll(&self) -> Option<Action> {
        let event = MenuEvent::receiver().try_recv().ok()?;
        if event.id == *self.quit.id() {
            Some(Action::Quit)
        } else if event.id == *self.pause.id() {
            Some(Action::TogglePause)
        } else {
            None
        }
    }

    pub fn set_paused(&self, paused: bool) {
        self.pause
            .set_text(if paused { "Hiện lại" } else { "Tạm ẩn" });
    }
}
