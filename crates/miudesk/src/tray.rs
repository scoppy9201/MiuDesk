use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use miu_core::Food;
use miu_render::Palette;

/// Nhãn mục tạm ẩn, kèm phím tắt toàn hệ thống đăng ký ở `Overlay`.
const PAUSE: &str = "Tạm ẩn\tCtrl+Alt+Shift+M";
const RESUME: &str = "Hiện lại\tCtrl+Alt+Shift+M";

/// Các cỡ chọn nhanh trong menu khay, theo tỉ lệ `size` của cấu hình.
pub const SIZES: [(f32, &str); 4] = [(0.75, "Nhỏ"), (1.0, "Vừa"), (1.3, "To"), (1.6, "Rất to")];

pub enum Action {
    OpenSettings,
    SetSize(f32),
    Feed,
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
    sizes: Vec<CheckMenuItem>,
    feed: MenuItem,
    quit: MenuItem,
}

impl Tray {
    pub fn new(palette: &Palette) -> Result<Self, Box<dyn std::error::Error>> {
        let settings = MenuItem::new("Cài đặt…", true, None);
        let pause = MenuItem::new(PAUSE, true, None);
        let mute = MenuItem::new("Tắt tiếng", true, None);
        let feed = MenuItem::new(Food::default().feed_label(), true, None);
        let quit = MenuItem::new("Thoát MiuDesk", true, None);
        let sizes: Vec<_> = SIZES
            .iter()
            .map(|(_, label)| CheckMenuItem::new(*label, true, false, None))
            .collect();
        let size_menu = Submenu::new("Kích thước", true);
        for item in &sizes {
            size_menu.append(item)?;
        }
        let menu = Menu::new();
        menu.append_items(&[
            &settings,
            &PredefinedMenuItem::separator(),
            &feed,
            &size_menu,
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
            sizes,
            feed,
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
        } else if event.id == *self.feed.id() {
            Some(Action::Feed)
        } else {
            let i = self.sizes.iter().position(|s| *s.id() == event.id)?;
            Some(Action::SetSize(SIZES[i].0))
        }
    }

    pub fn set_paused(&self, paused: bool) {
        self.pause.set_text(if paused { RESUME } else { PAUSE });
    }

    /// Đánh dấu cỡ gần với `size` nhất, bỏ dấu các cỡ khác.
    pub fn set_size(&self, size: f32) {
        let nearest = nearest_size(size);
        for (i, item) in self.sizes.iter().enumerate() {
            item.set_checked(i == nearest);
        }
    }

    /// Đổi nhãn mục cho ăn theo món của loài: "Cho ăn cá khô", "Cho gặm xương"...
    pub fn set_food(&self, food: Food) {
        self.feed.set_text(food.feed_label());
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

/// Chỉ số của cỡ trong `SIZES` gần `size` nhất.
fn nearest_size(size: f32) -> usize {
    SIZES
        .iter()
        .enumerate()
        .min_by(|a, b| (a.1.0 - size).abs().total_cmp(&(b.1.0 - size).abs()))
        .map_or(1, |(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_closest_size() {
        assert_eq!(nearest_size(1.0), 1);
        assert_eq!(nearest_size(0.6), 0);
        assert_eq!(nearest_size(1.2), 2);
        assert_eq!(nearest_size(9.0), 3);
    }
}
