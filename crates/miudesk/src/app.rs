use std::error::Error;
use std::thread::sleep;
use std::time::{Duration, Instant};

use miu_audio::{Player, Sound};
use miu_config::{Config, Watcher};
use miu_core::{Button, Event, Input, Pet, State, Vec2};
use miu_platform::Overlay;
use miu_render::{Appearance, CatRenderer, Palette};

use crate::tray::{Action, Tray};

const FRAME: Duration = Duration::from_micros(16_667);
const SLEEP_FRAME: Duration = Duration::from_millis(50);
const RAISE_EVERY: Duration = Duration::from_secs(2);
const CONFIG_POLL: Duration = Duration::from_millis(500);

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
        renderer.set_appearance(Appearance::from_name(&self.cfg.name));
        renderer.set_scale(self.cfg.render_scale(self.dpi));
        let (w, h) = renderer.size();
        overlay.resize(w, h)?;
        pet.set_config(self.cfg.pet_config(self.dpi));
        if let Some(p) = player {
            p.set_volume(self.cfg.volume);
            p.set_muted(self.cfg.muted);
        }
        tray.set_muted(self.cfg.muted);
        Ok(())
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
    // Không có thiết bị âm thanh thì vẫn chạy, chỉ không có tiếng.
    let mut player = Player::new(look.cfg.volume)
        .map_err(|e| eprintln!("Không mở được âm thanh: {e}"))
        .ok();
    if player.is_none() {
        tray.set_sound_available(false);
    }
    let (cx, cy) = overlay.cursor();
    let spawn = Vec2::new(cx, cy + 90.0 * look.cfg.render_scale(look.dpi));
    let mut pet = Pet::new(look.cfg.pet_config(look.dpi), spawn);
    look.apply(&mut overlay, &mut renderer, &mut pet, &mut player, &tray)?;

    let mut last = Instant::now();
    let mut last_raise = last;
    let mut last_poll = last;
    let mut was_down = false;
    let mut paused = false;

    while overlay.pump() {
        match tray.poll() {
            Some(Action::Quit) => break,
            Some(Action::OpenSettings) => open_settings(),
            Some(Action::TogglePause) => {
                paused = !paused;
                overlay.set_visible(!paused);
                tray.set_paused(paused);
                if let Some(p) = &player {
                    p.set_purring(false);
                }
            }
            Some(Action::ToggleMute) => {
                // Lưu vào cấu hình để cửa sổ cài đặt cũng thấy.
                look.cfg.muted = !look.cfg.muted;
                if let Err(e) = look.cfg.save() {
                    eprintln!("Không lưu được cấu hình: {e}");
                }
                look.apply(&mut overlay, &mut renderer, &mut pet, &mut player, &tray)?;
            }
            None => {}
        }

        let now = Instant::now();
        let dt = (now - last).as_secs_f32();
        last = now;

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
            sleep(Duration::from_millis(100));
            continue;
        }

        let (cx, cy) = overlay.cursor();
        let down = overlay.left_down();
        pet.update(
            dt,
            Input {
                press: (down && !was_down).then_some(Button::Left),
                held: down,
                ..Input::at(Vec2::new(cx, cy))
            },
        );
        was_down = down;
        if let Some(p) = &player {
            for event in pet.drain_events() {
                p.play(match event {
                    Event::Woke => Sound::Meow,
                    Event::Startled => Sound::Mew,
                    Event::Pounced => Sound::Chirp,
                    Event::Yawned => Sound::Yawn,
                    Event::Swatted | Event::Rolled => Sound::Chirp,
                    Event::Picked | Event::Dizzy => Sound::Mew,
                    // Vuốt ve thì gừ gừ (qua `is_purring`), thả xuống thì im lặng.
                    Event::Petted | Event::Dropped => continue,
                });
            }
            p.set_purring(pet.is_purring());
        } else {
            pet.drain_events().for_each(drop);
        }

        // Cửa sổ dời theo pixel nguyên, phần lẻ được vẽ bên trong khung.
        let (ox, oy) = renderer.origin_px();
        let at = pet.position();
        let (wx, wy) = ((at.x - ox).floor(), (at.y - oy).floor());
        let frame = renderer.render_rig(
            pet.rig().skeleton(),
            pet.pose(),
            at.x - ox - wx,
            at.y - oy - wy,
        );
        overlay.present(wx as i32, wy as i32, frame.data())?;

        if now - last_raise > RAISE_EVERY {
            overlay.raise();
            last_raise = now;
        }
        // Khi thức: bám nhịp màn hình (60/120/144 Hz) cho mượt. Khi ngủ: 20 khung/giây cho nhẹ.
        if pet.state() == State::Sleep {
            sleep(SLEEP_FRAME.saturating_sub(now.elapsed()));
        } else if !overlay.wait_vsync() {
            sleep(FRAME.saturating_sub(now.elapsed()));
        }
    }
    Ok(())
}

/// Mở cửa sổ cài đặt trong một tiến trình riêng để vòng lặp vẽ mèo không bị chặn.
fn open_settings() {
    let result = std::env::current_exe()
        .and_then(|exe| std::process::Command::new(exe).arg("--settings").spawn());
    if let Err(e) = result {
        eprintln!("Không mở được cửa sổ cài đặt: {e}");
    }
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
