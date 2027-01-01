use std::error::Error;
use std::thread::sleep;
use std::time::{Duration, Instant};

use miu_core::{Input, Pet, PetConfig, State, Vec2};
use miu_platform::Overlay;
use miu_render::{CatRenderer, Palette};

use crate::tray::{Action, Tray};

const FRAME: Duration = Duration::from_micros(16_667);
const SLEEP_FRAME: Duration = Duration::from_millis(50);
const RAISE_EVERY: Duration = Duration::from_secs(2);

pub fn run() -> Result<(), Box<dyn Error>> {
    let palette = Palette::default();
    let mut overlay = Overlay::new(1, 1)?;
    let mut scale = overlay.dpi_scale();
    let mut renderer = CatRenderer::new(scale, palette);
    let (w, h) = renderer.size();
    overlay.resize(w, h)?;

    let tray = Tray::new(&palette)?;
    let (cx, cy) = overlay.cursor();
    let mut pet = Pet::new(
        PetConfig::default().scaled(scale),
        Vec2::new(cx, cy + 90.0 * scale),
    );

    let mut last = Instant::now();
    let mut last_raise = last;
    let mut was_down = false;
    let mut paused = false;

    while overlay.pump() {
        match tray.poll() {
            Some(Action::Quit) => break,
            Some(Action::TogglePause) => {
                paused = !paused;
                overlay.set_visible(!paused);
                tray.set_paused(paused);
            }
            None => {}
        }

        let now = Instant::now();
        let dt = (now - last).as_secs_f32();
        last = now;
        if paused {
            sleep(Duration::from_millis(100));
            continue;
        }

        // Đổi màn hình có DPI khác thì vẽ lại ở tỉ lệ mới.
        let dpi = overlay.dpi_scale();
        if (dpi - scale).abs() > 0.01 {
            scale = dpi;
            renderer.set_scale(scale);
            let (w, h) = renderer.size();
            overlay.resize(w, h)?;
            pet = Pet::new(PetConfig::default().scaled(scale), pet.position());
        }

        let (cx, cy) = overlay.cursor();
        let down = overlay.left_down();
        pet.update(
            dt,
            Input {
                cursor: Vec2::new(cx, cy),
                clicked: down && !was_down,
            },
        );
        was_down = down;

        // Cửa sổ dời theo pixel nguyên, phần lẻ được vẽ bên trong khung.
        let (ox, oy) = renderer.origin_px();
        let at = pet.position();
        let (wx, wy) = ((at.x - ox).floor(), (at.y - oy).floor());
        let frame = renderer.render_at(pet.pose(), at.x - ox - wx, at.y - oy - wy);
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
