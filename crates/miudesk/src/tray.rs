use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use miu_render::Palette;

/// Nhãn mục tạm ẩn, kèm phím tắt toàn hệ thống đăng ký ở `Overlay`.
const PAUSE: &str = "Tạm ẩn\tCtrl+Alt+Shift+M";
const RESUME: &str = "Hiện lại\tCtrl+Alt+Shift+M";

pub enum Action {
    OpenSettings,
    TogglePause,
    ToggleMute,
    Quit,
}

/// Biểu tượng ở khay hệ thống với menu tiếng Việt.
pub struct Tray {
    _icon: TrayIcon,
    settings: MenuItem,
    pause: MenuItem,
    mute: MenuItem,
    quit: MenuItem,
}

impl Tray {
    pub fn new(palette: &Palette) -> Result<Self, Box<dyn std::error::Error>> {
        let settings = MenuItem::new("Cài đặt…", true, None);
        let pause = MenuItem::new(PAUSE, true, None);
        let mute = MenuItem::new("Tắt tiếng", true, None);
        let quit = MenuItem::new("Thoát MiuDesk", true, None);
        let menu = Menu::new();
        menu.append_items(&[
            &settings,
            &PredefinedMenuItem::separator(),
            &pause,
            &mute,
            &PredefinedMenuItem::separator(),
            &quit,
        ])?;
        let icon = Icon::from_rgba(miu_render::icon_rgba(palette, 32), 32, 32)?;
        let tray = TrayIconBuilder::new()
            .with_tooltip("MiuDesk – người bạn nhỏ trên màn hình")
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .build()?;
        Ok(Self {
            _icon: tray,
            settings,
            pause,
            mute,
            quit,
        })
    }

    pub fn poll(&self) -> Option<Action> {
        let event = MenuEvent::receiver().try_recv().ok()?;
        if event.id == *self.quit.id() {
            Some(Action::Quit)
        } else if event.id == *self.settings.id() {
            Some(Action::OpenSettings)
        } else if event.id == *self.pause.id() {
            Some(Action::TogglePause)
        } else if event.id == *self.mute.id() {
            Some(Action::ToggleMute)
        } else {
            None
        }
    }

    pub fn set_paused(&self, paused: bool) {
        self.pause.set_text(if paused { RESUME } else { PAUSE });
    }

    pub fn set_muted(&self, muted: bool) {
        self.mute.set_text(if muted {
            "Bật tiếng"
        } else {
            "Tắt tiếng"
        });
    }

    pub fn set_sound_available(&self, available: bool) {
        self.mute.set_enabled(available);
        if !available {
            self.mute.set_text("Không có âm thanh");
        }
    }
}
