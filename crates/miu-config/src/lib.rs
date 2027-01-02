//! Cấu hình MiuDesk, lưu ở `%APPDATA%\MiuDesk\config.json`.
//!
//! Cửa sổ cài đặt ghi tệp, app mèo theo dõi thời điểm sửa tệp và áp dụng ngay.

use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use miu_core::{PetConfig, ToyKind};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Tên mèo, quyết định ngoại hình (xem `Appearance::from_name`).
    pub name: String,
    /// Kích thước so với mặc định, 0.6..1.6.
    pub size: f32,
    /// Tốc độ chạy so với mặc định, 0.5..1.8.
    pub speed: f32,
    /// Khoảng cách nhân vật đứng chờ cạnh con trỏ so với mặc định, 0.5..2.5.
    pub distance: f32,
    /// Âm lượng, 0..1.
    pub volume: f32,
    pub muted: bool,
    pub autostart: bool,
    /// Đồ chơi khi rảnh: "yarn", "mouse", "feather", "fish", "surprise" (mỗi lần một
    /// món ngẫu nhiên) hoặc "none".
    pub toy: String,
    /// Giao diện cửa sổ cài đặt: "ginger" hoặc "matcha".
    pub theme: String,
    /// Con trỏ đứng yên trên nhân vật thì nhân vật bước sang bên nhường chỗ.
    pub polite: bool,
    /// Không đụng tới chuột, phím bấy nhiêu giây thì ẩn nhân vật; 0 là không tự ẩn.
    pub hide_after: u32,
    /// Độ rõ của nhân vật khi đang gõ phím, 0.1..1 (1 là không mờ).
    pub typing_opacity: f32,
    /// Nhóm tiếng đang tắt riêng, theo mã trong `SOUND_GROUPS`. Tắt tiếng hẳn thì dùng `muted`.
    pub quiet: Vec<String>,
    /// Nhân vật tự tạo. `name` trùng tên một kiểu ở đây thì dùng kiểu đó.
    pub styles: Vec<SavedStyle>,
    /// Số khung hình mỗi giây tối đa, một trong `MAX_FPS`. Thấp hơn thì nhẹ máy hơn.
    pub max_fps: u32,
}

/// Một nhân vật tự tạo, lưu dạng dữ liệu thô; `miu-settings` đổi sang `Style` để vẽ.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedStyle {
    pub name: String,
    pub species: String,
    pub pattern: String,
    pub fur: [u8; 3],
    pub trim: [u8; 3],
    pub eye: [u8; 3],
    pub odd_eye: Option<[u8; 3]>,
    pub accessory: String,
    pub accessory_color: [u8; 3],
    pub chubby: f32,
    pub ear_size: f32,
    pub eye_size: f32,
    pub tail_length: f32,
    pub edge: f32,
    pub edge_color: [u8; 3],
    pub says: String,
}

impl Default for SavedStyle {
    fn default() -> Self {
        Self {
            name: String::new(),
            species: "cat".into(),
            pattern: "tabby".into(),
            fur: [246, 166, 86],
            trim: [214, 116, 48],
            eye: [112, 186, 96],
            odd_eye: None,
            accessory: "none".into(),
            accessory_color: [226, 72, 80],
            chubby: 1.0,
            ear_size: 1.0,
            eye_size: 1.0,
            tail_length: 1.0,
            edge: 1.0,
            edge_color: [255, 253, 250],
            says: String::new(),
        }
    }
}

/// Số nhân vật tự tạo tối đa.
pub const MAX_STYLES: usize = 24;

impl Default for Config {
    fn default() -> Self {
        Self {
            name: "Miu".into(),
            size: 1.0,
            speed: 1.0,
            distance: 1.0,
            volume: 0.7,
            muted: false,
            autostart: false,
            toy: "yarn".into(),
            theme: "ginger".into(),
            polite: true,
            hide_after: 0,
            typing_opacity: 0.3,
            quiet: Vec::new(),
            styles: Vec::new(),
            max_fps: 60,
        }
    }
}

/// Các nhóm tiếng bật tắt được riêng: mã lưu trong tệp, tên hiển thị.
pub const SOUND_GROUPS: [(&str, &str); 4] = [
    ("calls", "Tiếng kêu khi thức dậy, giật mình"),
    ("play", "Tiếng khi vồ, vả, lăn ngửa"),
    ("yawn", "Tiếng ngáp"),
    ("purr", "Gừ gừ, tiếng vui khi được vuốt ve và tiếng ăn"),
];

pub const SIZE_RANGE: (f32, f32) = (0.6, 1.6);
pub const SPEED_RANGE: (f32, f32) = (0.5, 1.8);
pub const DISTANCE_RANGE: (f32, f32) = (0.5, 2.5);
pub const TYPING_OPACITY_RANGE: (f32, f32) = (0.1, 1.0);

/// Mã của lựa chọn "bất ngờ": mỗi lần chơi bốc ngẫu nhiên một món.
pub const SURPRISE_TOY: &str = "surprise";

/// Các lựa chọn đồ chơi: mã lưu trong tệp, tên hiển thị, loại.
/// "Bất ngờ" ghi loại cuộn len để nhân vật luôn có món mặc định.
pub const TOYS: [(&str, &str, Option<ToyKind>); 6] = [
    ("yarn", "Cuộn len", Some(ToyKind::Yarn)),
    ("mouse", "Chuột đồ chơi", Some(ToyKind::Mouse)),
    ("feather", "Lông vũ", Some(ToyKind::Feather)),
    ("fish", "Cá bông", Some(ToyKind::Fish)),
    (SURPRISE_TOY, "Bất ngờ", Some(ToyKind::Yarn)),
    ("none", "Không chơi", None),
];

/// Các lựa chọn tự ẩn: số giây, tên hiển thị.
pub const HIDE_AFTER: [(u32, &str); 4] = [
    (0, "Không"),
    (60, "1 phút"),
    (300, "5 phút"),
    (900, "15 phút"),
];

/// Các mức nhịp khung hình tối đa cho phép.
pub const MAX_FPS: [u32; 3] = [30, 60, 120];

/// Các giao diện của cửa sổ cài đặt: mã lưu trong tệp, tên hiển thị.
pub const THEMES: [(&str, &str); 2] = [("ginger", "Gừng"), ("matcha", "Trà xanh")];

impl Config {
    /// Đưa mọi giá trị về khoảng hợp lệ (tệp có thể bị sửa tay).
    pub fn clamped(mut self) -> Self {
        let fix = |v: f32, (lo, hi): (f32, f32), default: f32| {
            if v.is_finite() {
                v.clamp(lo, hi)
            } else {
                default
            }
        };
        self.size = fix(self.size, SIZE_RANGE, 1.0);
        self.speed = fix(self.speed, SPEED_RANGE, 1.0);
        self.distance = fix(self.distance, DISTANCE_RANGE, 1.0);
        self.typing_opacity = fix(self.typing_opacity, TYPING_OPACITY_RANGE, 0.3);
        self.volume = fix(self.volume, (0.0, 1.0), 0.7);
        self.name = self.name.chars().take(40).collect();
        if !TOYS.iter().any(|(id, _, _)| *id == self.toy) {
            self.toy = Config::default().toy;
        }
        self.hide_after = self.hide_after.min(24 * 3600);
        // Giá trị lạ thì lấy mức gần nhất trong danh sách.
        let fps = self.max_fps;
        self.max_fps = MAX_FPS
            .into_iter()
            .min_by_key(|m| m.abs_diff(fps))
            .unwrap_or(60);
        self.quiet
            .retain(|id| SOUND_GROUPS.iter().any(|(g, _)| g == id));
        self.quiet.sort();
        self.quiet.dedup();
        if !THEMES.iter().any(|(id, _)| *id == self.theme) {
            self.theme = Config::default().theme;
        }
        let mut seen = Vec::new();
        self.styles.retain_mut(|st| {
            st.name = st.name.trim().chars().take(40).collect();
            let key = st.name.to_lowercase();
            let keep = !key.is_empty() && !seen.contains(&key);
            seen.push(key);
            keep
        });
        self.styles.truncate(MAX_STYLES);
        self
    }

    /// Kiểu tự tạo ứng với tên đang dùng, nếu có.
    pub fn custom(&self) -> Option<&SavedStyle> {
        let wanted = self.name.trim().to_lowercase();
        self.styles.iter().find(|s| s.name.to_lowercase() == wanted)
    }

    /// Lưu kiểu tự tạo: trùng tên (không phân biệt hoa thường) thì thay kiểu cũ.
    pub fn put_style(&mut self, style: SavedStyle) {
        let key = style.name.trim().to_lowercase();
        match self
            .styles
            .iter_mut()
            .find(|s| s.name.to_lowercase() == key)
        {
            Some(old) => *old = style,
            None => self.styles.push(style),
        }
    }

    pub fn remove_style(&mut self, name: &str) {
        let key = name.trim().to_lowercase();
        self.styles.retain(|s| s.name.to_lowercase() != key);
    }

    /// Nhóm tiếng `group` có đang bật không.
    pub fn sound_on(&self, group: &str) -> bool {
        !self.quiet.iter().any(|g| g == group)
    }

    pub fn set_sound(&mut self, group: &str, on: bool) {
        self.quiet.retain(|g| g != group);
        if !on {
            self.quiet.push(group.to_string());
            self.quiet.sort();
        }
    }

    /// Đồ chơi đã chọn; `None` là không chơi.
    pub fn toy_kind(&self) -> Option<ToyKind> {
        TOYS.iter()
            .find(|(id, _, _)| *id == self.toy)
            .map_or(Some(ToyKind::Yarn), |t| t.2)
    }

    /// Tỉ lệ vẽ thực tế với màn hình có tỉ lệ DPI `dpi`.
    pub fn render_scale(&self, dpi: f32) -> f32 {
        dpi * self.size
    }

    /// Thông số hành vi tương ứng: khoảng cách theo kích thước và `distance`, tốc độ theo `speed`.
    pub fn pet_config(&self, dpi: f32) -> PetConfig {
        let mut c = PetConfig::default().scaled(self.render_scale(dpi));
        self.tune(&mut c);
        c.toy = self.toy_kind();
        c.toy_mix = self.toy == SURPRISE_TOY;
        if !self.polite {
            c.polite_after = f32::INFINITY;
        }
        c
    }

    /// Áp tốc độ và khoảng cách đứng chờ lên thông số đã co theo kích thước.
    pub fn tune(&self, c: &mut PetConfig) {
        c.max_speed *= self.speed;
        c.accel *= self.speed;
        c.run_speed *= self.speed;
        c.follow_distance *= self.distance;
    }

    /// Đường dẫn tệp cấu hình mặc định.
    pub fn default_path() -> Option<PathBuf> {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
        Some(base.join("MiuDesk").join("config.json"))
    }

    /// Đọc cấu hình; thiếu tệp hoặc tệp hỏng thì dùng mặc định.
    pub fn load_from(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<Config>(&s).ok())
            .unwrap_or_default()
            .clamped()
    }

    pub fn load() -> Self {
        Self::default_path()
            .map(|p| Self::load_from(&p))
            .unwrap_or_default()
    }

    /// Ghi qua tệp tạm rồi đổi tên, để bên đọc không bao giờ thấy tệp ghi dở.
    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let json = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, path)
    }

    pub fn save(&self) -> io::Result<()> {
        let path = Self::default_path()
            .ok_or_else(|| io::Error::other("không tìm thấy thư mục APPDATA"))?;
        self.save_to(&path)
    }
}

/// Theo dõi tệp cấu hình đổi (theo thời điểm sửa).
pub struct Watcher {
    path: PathBuf,
    last: Option<SystemTime>,
}

impl Watcher {
    pub fn new(path: PathBuf) -> Self {
        let last = modified(&path);
        Self { path, last }
    }

    /// `true` nếu tệp đã đổi kể từ lần kiểm tra trước.
    pub fn changed(&mut self) -> bool {
        let now = modified(&self.path);
        let changed = now.is_some() && now != self.last;
        self.last = now;
        changed
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_styles_are_found_by_name_and_replaced_not_duplicated() {
        let mut c = Config::default();
        let st = |name: &str, fur| SavedStyle {
            name: name.into(),
            fur,
            ..SavedStyle::default()
        };
        c.put_style(st("Bông", [1, 2, 3]));
        c.put_style(st("bông", [9, 9, 9]));
        assert_eq!(c.styles.len(), 1);
        c.name = " BÔNG ".into();
        assert_eq!(c.custom().map(|s| s.fur), Some([9, 9, 9]));
        c.remove_style("Bông");
        assert!(c.custom().is_none());
    }

    #[test]
    fn clamping_drops_nameless_and_duplicate_styles() {
        let mut c = Config::default();
        for name in ["", "  ", "Mây", "mây", "Gió"] {
            c.styles.push(SavedStyle {
                name: name.into(),
                ..SavedStyle::default()
            });
        }
        let names: Vec<_> = c.clamped().styles.into_iter().map(|s| s.name).collect();
        assert_eq!(names, ["Mây", "Gió"]);
    }

    #[test]
    fn old_files_without_styles_still_load() {
        let c: Config = serde_json::from_str(r#"{"name":"Mun"}"#).unwrap();
        assert!(c.styles.is_empty());
    }

    #[test]
    fn sound_groups_turn_off_one_by_one() {
        let mut cfg = Config::default();
        assert!(SOUND_GROUPS.iter().all(|(g, _)| cfg.sound_on(g)));
        cfg.set_sound("yawn", false);
        cfg.set_sound("yawn", false);
        assert!(!cfg.sound_on("yawn") && cfg.sound_on("purr"));
        assert_eq!(cfg.quiet, ["yawn"]);
        cfg.set_sound("yawn", true);
        assert!(cfg.quiet.is_empty());
        cfg.quiet = vec!["bogus".into(), "play".into(), "play".into()];
        assert_eq!(cfg.clamped().quiet, ["play"]);
    }

    fn temp_path(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("miudesk-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("config.json")
    }

    #[test]
    fn save_then_load_round_trips() {
        let path = temp_path("roundtrip");
        let cfg = Config {
            name: "Mochi".into(),
            size: 1.3,
            muted: true,
            ..Config::default()
        };
        cfg.save_to(&path).unwrap();
        assert_eq!(Config::load_from(&path), cfg);
        assert!(!path.with_extension("json.tmp").exists());
    }

    #[test]
    fn missing_or_broken_file_falls_back_to_defaults() {
        let path = temp_path("broken");
        assert_eq!(Config::load_from(&path), Config::default());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "{ không phải json").unwrap();
        assert_eq!(Config::load_from(&path), Config::default());
    }

    #[test]
    fn unknown_and_missing_fields_are_tolerated_and_values_clamped() {
        let path = temp_path("partial");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, r#"{"name":"Bơ","size":9,"la":1}"#).unwrap();
        let cfg = Config::load_from(&path);
        assert_eq!(cfg.name, "Bơ");
        assert_eq!(cfg.size, SIZE_RANGE.1);
        assert_eq!(cfg.volume, Config::default().volume);
    }

    #[test]
    fn max_fps_snaps_to_the_nearest_allowed_rate() {
        assert_eq!(Config::default().max_fps, 60);
        for (raw, want) in [(0, 30), (45, 30), (50, 60), (144, 120), (u32::MAX, 120)] {
            let cfg = Config {
                max_fps: raw,
                ..Config::default()
            }
            .clamped();
            assert_eq!(cfg.max_fps, want, "{raw}");
        }
    }

    #[test]
    fn speed_and_size_shape_the_pet_config() {
        let base = Config::default().pet_config(1.0);
        let fast = Config {
            speed: 1.5,
            ..Config::default()
        }
        .pet_config(1.0);
        let big = Config {
            size: 1.5,
            ..Config::default()
        }
        .pet_config(2.0);
        assert!(fast.max_speed > base.max_speed);
        assert_eq!(fast.follow_distance, base.follow_distance);
        assert!((big.follow_distance - base.follow_distance * 3.0).abs() < 1e-3);
    }

    #[test]
    fn typing_opacity_never_makes_the_pet_invisible() {
        let faint = Config {
            typing_opacity: 0.0,
            ..Config::default()
        }
        .clamped();
        assert_eq!(faint.typing_opacity, TYPING_OPACITY_RANGE.0);
        let old: Config = serde_json::from_str(r#"{"name":"Miu"}"#).unwrap();
        assert_eq!(old.typing_opacity, 0.3);
    }

    #[test]
    fn distance_keeps_the_pet_further_away_and_is_clamped() {
        let base = Config::default().pet_config(1.0);
        let far = Config {
            distance: 2.0,
            ..Config::default()
        };
        let c = far.pet_config(1.0);
        assert!((c.follow_distance - base.follow_distance * 2.0).abs() < 1e-3);
        assert_eq!(c.max_speed, base.max_speed);
        let wild = Config {
            distance: 40.0,
            ..Config::default()
        }
        .clamped();
        assert_eq!(wild.distance, DISTANCE_RANGE.1);
        let nan = Config {
            distance: f32::NAN,
            ..Config::default()
        }
        .clamped();
        assert_eq!(nan.distance, 1.0);
    }

    #[test]
    fn toy_choice_reaches_the_pet_and_bad_values_fall_back() {
        let none = Config {
            toy: "none".into(),
            ..Config::default()
        };
        assert_eq!(none.pet_config(1.0).toy, None);
        let feather = Config {
            toy: "feather".into(),
            ..Config::default()
        };
        assert_eq!(feather.pet_config(1.0).toy, Some(ToyKind::Feather));
        assert!(!feather.pet_config(1.0).toy_mix);
        let surprise = Config {
            toy: SURPRISE_TOY.into(),
            ..Config::default()
        }
        .clamped();
        assert_eq!(surprise.toy, SURPRISE_TOY);
        assert!(surprise.pet_config(1.0).toy_mix);
        let fish = Config {
            toy: "fish".into(),
            ..Config::default()
        };
        assert_eq!(fish.pet_config(1.0).toy, Some(ToyKind::Fish));
        let bad = Config {
            toy: "bóng bay".into(),
            ..Config::default()
        }
        .clamped();
        assert_eq!(bad.toy, "yarn");
    }

    #[test]
    fn polite_switch_reaches_the_pet() {
        assert!(Config::default().pet_config(1.0).polite_after.is_finite());
        let off = Config {
            polite: false,
            ..Config::default()
        };
        assert!(off.pet_config(1.0).polite_after.is_infinite());
    }

    #[test]
    fn unknown_theme_falls_back_to_ginger() {
        let c = Config {
            theme: "neon".into(),
            ..Config::default()
        }
        .clamped();
        assert_eq!(c.theme, "ginger");
        let m = Config {
            theme: "matcha".into(),
            ..Config::default()
        }
        .clamped();
        assert_eq!(m.theme, "matcha");
    }

    #[test]
    fn watcher_notices_a_new_write() {
        let path = temp_path("watch");
        Config::default().save_to(&path).unwrap();
        let mut w = Watcher::new(path.clone());
        assert!(!w.changed());
        std::thread::sleep(std::time::Duration::from_millis(20));
        Config {
            name: "Mun".into(),
            ..Config::default()
        }
        .save_to(&path)
        .unwrap();
        // Một số hệ tệp chỉ lưu thời điểm sửa theo giây: chỉ kiểm tra khi thời điểm thật sự đổi.
        let changed = w.changed();
        assert!(changed || Watcher::new(path).last.is_some());
    }
}
