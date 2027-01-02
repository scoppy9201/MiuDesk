use std::error::Error;
use std::thread::sleep;
use std::time::{Duration, Instant};

use miu_audio::{Player, Sound, Voice};
use miu_config::{Config, Watcher};
use miu_core::{Button, Event, Input, Pet, State, Trick, Vec2};
use miu_platform::{MouseButton, Overlay};
use miu_render::speech::Speech;
use miu_render::{CatRenderer, Palette, Species};

use crate::pacing::{self, Pacer, Wait};
use crate::presence::Presence;
use crate::screens::roam_area;
use crate::tray::{Action, Tray};

const RAISE_EVERY: Duration = Duration::from_secs(2);
const CONFIG_POLL: Duration = Duration::from_millis(500);
/// Bao lâu hỏi lại một lần xem có ứng dụng toàn màn hình không.
const FULLSCREEN_POLL: Duration = Duration::from_millis(400);

/// Những gì phụ thuộc cấu hình và DPI; dựng lại khi một trong hai đổi.
struct Look {
    dpi: f32,
    cfg: Config,
}

impl Look {
    fn apply(
        &self,
        overlay: &mut Overlay,
        renderer: &mut CatRenderer,
        pet: &mut Pet,
        player: &mut Option<Player>,
        tray: &Tray,
    ) -> Result<(), Box<dyn Error>> {
        renderer.set_appearance(miu_render::appearance(&self.cfg));
        renderer.set_scale(self.cfg.render_scale(self.dpi));
        let (w, h) = renderer.size();
        overlay.resize(w, h)?;
        let mut pc = self.cfg.pet_config(self.dpi);
        renderer.appearance().species.tune(&mut pc);
        pet.set_config(pc);
        if let Some(p) = player {
            p.set_voice(voice_of(renderer.appearance().species));
            p.set_volume(self.cfg.volume);
            p.set_muted(self.cfg.muted);
        }
        tray.set_food(renderer.appearance().species.food());
        tray.set_muted(self.cfg.muted);
        tray.set_size(self.cfg.size);
        Ok(())
    }

    /// Lưu cấu hình (để cửa sổ cài đặt cũng thấy) rồi áp dụng.
    fn commit(
        &self,
        overlay: &mut Overlay,
        renderer: &mut CatRenderer,
        pet: &mut Pet,
        player: &mut Option<Player>,
        tray: &Tray,
    ) -> Result<(), Box<dyn Error>> {
        if let Err(e) = self.cfg.save() {
            eprintln!("Không lưu được cấu hình: {e}");
        }
        self.apply(overlay, renderer, pet, player, tray)
    }
}

/// Không có thiết bị âm thanh thì vẫn chạy, chỉ không có tiếng.
fn open_player(volume: f32, tray: &Tray) -> Option<Player> {
    let player = Player::new(volume)
        .map_err(|e| eprintln!("Không mở được âm thanh: {e}"))
        .ok();
    if player.is_none() {
        tray.set_sound_available(false);
    }
    player
}

/// Giọng kêu theo loài của nhân vật đang chọn.
fn voice_of(species: Species) -> Voice {
    match species {
        Species::Cat => Voice::Cat,
        Species::Tiger | Species::Goat | Species::Dragon | Species::Cow | Species::Lion => {
            Voice::Tiger
        }
        Species::Fox | Species::Raccoon | Species::RedPanda | Species::Otter => Voice::Fox,
        Species::Bunny
        | Species::Hamster
        | Species::Mouse
        | Species::Deer
        | Species::Bee
        | Species::Squirrel
        | Species::Hedgehog => Voice::Bunny,
        Species::Bear | Species::Panda | Species::Pig | Species::Koala | Species::Elephant => {
            Voice::Bear
        }
        Species::Puppy | Species::Wolf => Voice::Dog,
    }
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let mut cfg = Config::load();
    // `--name <tên>` vẫn dùng được để thử nhanh một chú mèo, không ghi vào cấu hình.
    if let Some(name) = name_from_args(std::env::args()) {
        cfg.name = name;
    }
    let mut watcher = Config::default_path().map(Watcher::new);

    let mut overlay = Overlay::new(1, 1)?;
    let mut look = Look {
        dpi: overlay.dpi_scale(),
        cfg,
    };
    let mut renderer = CatRenderer::new(look.cfg.render_scale(look.dpi), Palette::default());
    let tray = Tray::new(&Palette::default())?;
    let mut player = open_player(look.cfg.volume, &tray);
    let mut speech = load_speech();
    let (cx, cy) = overlay.cursor();
    let spawn = Vec2::new(cx, cy + 90.0 * look.cfg.render_scale(look.dpi));
    let mut pet = Pet::new(look.cfg.pet_config(look.dpi), spawn);
    look.apply(&mut overlay, &mut renderer, &mut pet, &mut player, &tray)?;

    let mut last = Instant::now();
    let mut last_raise = last;
    let mut last_poll = last;
    let mut paused = false;
    let mut frame = FrameState::new(overlay.cursor());
    let mut guard = Guard::new(last);
    let mut trimmer = crate::trim::Trimmer::new(last);
    let mut pacer = Pacer::default();

    if !overlay.register_toggle_hotkey() {
        eprintln!("Phím tắt Ctrl+Alt+Shift+M đang bị ứng dụng khác dùng.");
    }

    while overlay.pump() {
        let action = tray
            .poll()
            .or_else(|| overlay.take_hotkey().then_some(Action::TogglePause));
        match action {
            Some(Action::Quit) => break,
            Some(Action::OpenSettings) => {
                if let Err(e) = open_settings() {
                    eprintln!("Không mở được cửa sổ cài đặt: {e}");
                }
            }
            Some(Action::TogglePause) => {
                paused = !paused;
                overlay.set_visible(!paused);
                tray.set_paused(paused);
                hush(&player);
            }
            Some(Action::ToggleMute) => {
                look.cfg.muted = !look.cfg.muted;
                look.commit(&mut overlay, &mut renderer, &mut pet, &mut player, &tray)?;
            }
            Some(Action::Feed) => pet.perform(Trick::Eat),
            Some(Action::SetSize(size)) => {
                look.cfg.size = size;
                look.commit(&mut overlay, &mut renderer, &mut pet, &mut player, &tray)?;
            }
            None => {}
        }

        let now = Instant::now();
        let dt = (now - last).as_secs_f32();
        last = now;
        let hidden = paused || guard.fullscreen;
        if trimmer.due(now, hidden || pet.state() == State::Sleep) {
            miu_platform::trim_memory();
        }

        // Cửa sổ cài đặt vừa lưu, hoặc đổi sang màn hình có DPI khác.
        if now - last_poll > CONFIG_POLL {
            last_poll = now;
            if let Some(w) = &mut watcher
                && w.changed()
            {
                look.cfg = Config::load_from(w.path());
                look.apply(&mut overlay, &mut renderer, &mut pet, &mut player, &tray)?;
            }
        }
        let dpi = overlay.dpi_scale();
        if (dpi - look.dpi).abs() > 0.01 {
            look.dpi = dpi;
            look.apply(&mut overlay, &mut renderer, &mut pet, &mut player, &tray)?;
        }

        if paused {
            hush(&player);
            sleep(Duration::from_millis(100));
            continue;
        }

        if !guard.show(now, dt, &mut overlay, &frame, &look.cfg) {
            // Nhường trọn màn hình cho phim, game, trình chiếu: không vẽ, không kêu.
            hush(&player);
            pet.drain_events().for_each(drop);
            frame.cursor = overlay.cursor();
            sleep(FULLSCREEN_POLL);
            continue;
        }

        step(&mut overlay, &mut pet, &mut frame, dt);
        play_sounds(&mut pet, &player, &look.cfg, &mut speech);
        if let Some(sp) = &mut speech {
            sp.tick(dt);
        }
        frame.present(&mut overlay, &mut renderer, &pet, speech.as_ref())?;

        if now - last_raise > RAISE_EVERY {
            overlay.raise();
            last_raise = now;
        }
        let interval = pacing::frame_interval(pet.state(), frame.cursor_speed, frame.hovered);
        wait_next_frame(&overlay, &mut pacer, interval, look.cfg.max_fps, now);
    }
    Ok(())
}

/// Ẩn nhân vật khi có ứng dụng toàn màn hình, làm mờ khi người dùng đang gõ phím.
struct Guard {
    presence: Presence,
    fullscreen: bool,
    last_check: Instant,
}

impl Guard {
    fn new(now: Instant) -> Self {
        Self {
            presence: Presence::default(),
            fullscreen: false,
            last_check: now,
        }
    }

    /// Áp độ đục và hiện/ẩn cửa sổ; trả về `false` nếu khung này không cần vẽ.
    /// `cfg` cho biết số giây tự ẩn (0 là tắt) và độ rõ khi gõ phím.
    fn show(
        &mut self,
        now: Instant,
        dt: f32,
        overlay: &mut Overlay,
        frame: &FrameState,
        cfg: &Config,
    ) -> bool {
        // Hỏi cửa sổ đang chọn vài lần mỗi giây là đủ; không cần mỗi khung hình.
        if now - self.last_check > FULLSCREEN_POLL {
            self.last_check = now;
            self.fullscreen = overlay.fullscreen_app_active();
        }
        let hide_after = cfg.hide_after;
        self.presence.hide_after = (hide_after > 0).then(|| Duration::from_secs(hide_after.into()));
        self.presence.typing_opacity = cfg.typing_opacity;
        let shown = self.presence.update(
            dt,
            frame.cursor_speed > 0.0,
            overlay.last_input_age(),
            self.fullscreen,
            frame.hovered,
        );
        overlay.set_visible(shown.visible);
        overlay.set_opacity(shown.opacity);
        shown.visible
    }
}

/// Những gì vòng lặp nhớ giữa hai khung hình.
struct FrameState {
    cursor: (f32, f32),
    cursor_speed: f32,
    /// Góc trên trái của cửa sổ ở khung vừa vẽ.
    window: (f32, f32),
    /// Con trỏ đang nằm trên hình mèo (hoặc đang giữ mèo).
    hovered: bool,
}

impl FrameState {
    fn new(cursor: (f32, f32)) -> Self {
        Self {
            cursor,
            cursor_speed: 0.0,
            window: (f32::MIN, f32::MIN),
            hovered: false,
        }
    }

    /// Vẽ mèo; cửa sổ dời theo pixel nguyên, phần lẻ được vẽ bên trong khung.
    fn present(
        &mut self,
        overlay: &mut Overlay,
        renderer: &mut CatRenderer,
        pet: &Pet,
        speech: Option<&Speech>,
    ) -> Result<(), Box<dyn Error>> {
        let (ox, oy) = renderer.origin_px();
        let at = pet.position();
        let (wx, wy) = ((at.x - ox).floor(), (at.y - oy).floor());
        let (dx, dy) = (at.x - ox - wx, at.y - oy - wy);
        let skel = pet.rig().skeleton();
        let image = match speech {
            Some(sp) => {
                renderer.render_rig(skel, pet.pose(), dx, dy);
                renderer.draw_speech(sp, skel, dx, dy)
            }
            None => renderer.render_rig(skel, pet.pose(), dx, dy),
        };
        overlay.present(wx as i32, wy as i32, image.data())?;
        self.window = (wx, wy);
        // Chỉ bắt chuột khi con trỏ nằm đúng trên phần có màu của mèo (chừa 3 pixel cho dễ
        // trúng), hoặc đang giữ mèo. Còn lại mọi cú bấm đi xuyên qua như không có mèo.
        let (cx, cy) = self.cursor;
        let reach = 3.0 * renderer.scale();
        self.hovered = pet.is_held() || renderer.is_opaque_near(cx - wx, cy - wy, reach);
        overlay.set_click_through(!self.hovered);
        Ok(())
    }
}

/// Đọc chuột, cập nhật mèo, giữ mèo trong vùng làm việc và quyết định có bắt chuột không.
fn step(overlay: &mut Overlay, pet: &mut Pet, frame: &mut FrameState, dt: f32) {
    let (cx, cy) = overlay.cursor();
    let moved = ((cx - frame.cursor.0).powi(2) + (cy - frame.cursor.1).powi(2)).sqrt();
    frame.cursor_speed = if dt > 0.0 { moved / dt } else { 0.0 };
    frame.cursor = (cx, cy);

    let mouse = overlay.take_mouse();
    pet.update(
        dt,
        Input {
            press: mouse.press.map(|b| match b {
                MouseButton::Left => Button::Left,
                MouseButton::Right => Button::Right,
                MouseButton::Middle => Button::Middle,
            }),
            held: mouse.held,
            scroll: mouse.scroll,
            ..Input::at(Vec2::new(cx, cy))
        },
    );

    // Không để mèo lọt xuống dưới thanh tác vụ hay ra ngoài màn hình (trừ lúc đang xách).
    if pet.state() != State::Dragged {
        let at = pet.position();
        let own = overlay.work_area(at.x, at.y);
        let target = overlay.work_area(cx, cy);
        let (l, t, r, b) = roam_area(at.x, own, target);
        let h = pet.config().body_height;
        pet.confine(Vec2::new(l + h, t + h * 1.8), Vec2::new(r - h, b));
    }
}

/// Im tiếng khi nhân vật bị ẩn; im đủ lâu thì đóng thiết bị âm thanh.
/// Chờ tới khung hình sau, không nhanh hơn `max_fps`.
fn wait_next_frame(
    overlay: &Overlay,
    pacer: &mut Pacer,
    interval: Option<Duration>,
    max_fps: u32,
    started: Instant,
) {
    match pacer.plan(interval, max_fps, started, Instant::now()) {
        Wait::Sleep(d) => sleep(d),
        // Bám nhịp màn hình; không có DWM thì tự ngủ cho đủ khoảng giới hạn.
        Wait::Vsync => {
            if overlay.wait_vsync() {
                pacer.vsynced(Instant::now());
            } else {
                sleep(pacing::budget(max_fps).saturating_sub(started.elapsed()));
            }
        }
    }
}

fn hush(player: &Option<Player>) {
    if let Some(p) = player {
        p.set_purring(false);
        p.rest();
    }
}

/// Font hệ thống cho bong bóng lời nói; máy thiếu font thì con vật chỉ im lặng.
fn load_speech() -> Option<Speech> {
    let dir =
        std::env::var_os("WINDIR").map_or_else(|| "C:\\Windows".into(), std::path::PathBuf::from);
    ["segoeui.ttf", "arial.ttf", "tahoma.ttf"]
        .iter()
        .find_map(|f| std::fs::read(dir.join("Fonts").join(f)).ok())
        .and_then(Speech::new)
}

/// Câu cửa miệng của nhân vật tự tạo đang dùng; trống là không nói.
fn says_of(cfg: &Config) -> String {
    cfg.custom().map(|s| s.says.clone()).unwrap_or_default()
}

fn play_sounds(pet: &mut Pet, player: &Option<Player>, cfg: &Config, speech: &mut Option<Speech>) {
    let events: Vec<Event> = pet.drain_events().collect();
    if let Some(sp) = speech
        && events.iter().any(|e| matches!(e, Event::Petted))
    {
        sp.say(&says_of(cfg));
    }
    let Some(p) = player else {
        return;
    };
    let bite = Sound::bite_of(pet.config().food);
    for event in events {
        let (group, sound) = match event {
            Event::Woke => ("calls", Sound::Meow),
            Event::Startled | Event::Picked | Event::Dizzy => ("calls", Sound::Mew),
            Event::Pounced | Event::Swatted | Event::Rolled => ("play", Sound::Chirp),
            Event::Yawned => ("yawn", Sound::Yawn),
            Event::Howled => ("calls", Sound::Howl),
            // Vuốt ve thì gừ gừ (qua `is_purring`), thả xuống thì im lặng.
            Event::Petted | Event::Ate => ("purr", Sound::Happy),
            Event::Munched => ("purr", bite),
            Event::Dropped => continue,
        };
        if cfg.sound_on(group) {
            p.play(sound);
        }
    }
    p.set_purring(pet.is_purring() && cfg.sound_on("purr"));
    p.rest();
}

/// Tệp cửa sổ cài đặt, đặt cùng thư mục với `miudesk.exe`.
const SETTINGS_EXE: &str = "miudesk-settings.exe";

/// Mở cửa sổ cài đặt trong tiến trình riêng (`miudesk-settings.exe` nằm cạnh), để con vật
/// không phải nạp GPUI và vòng lặp vẽ không bị chặn.
pub fn open_settings() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let path = exe.with_file_name(SETTINGS_EXE);
    std::process::Command::new(&path)
        .spawn()
        .map(drop)
        .map_err(|e| format!("không mở được {}: {e}", path.display()))
}

fn name_from_args(args: impl Iterator<Item = String>) -> Option<String> {
    let mut args = args.skip(1);
    while let Some(a) = args.next() {
        if let Some(v) = a.strip_prefix("--name=") {
            return Some(v.to_string());
        }
        if a == "--name" {
            return args.next();
        }
    }
    None
}
