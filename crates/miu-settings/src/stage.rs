//! Sân khấu xem trước: một nhân vật sống thật trong khung nhỏ của cửa sổ cài đặt.
//!
//! Chạy đúng bộ hành vi của app (`miu_core::Pet`) nên thấy được nhân vật đi, ngồi,
//! ngáp, chơi đồ chơi... như trên màn hình. Phần này không phụ thuộc GPUI.

use miu_config::Config;
use miu_core::{Button, Input, Pet, PetConfig, State, Trick, Vec2};
use miu_render::{Appearance, CatRenderer, Palette, Species};

use std::time::Duration;

use crate::preview::{Portrait, crop};

/// Kích thước sân khấu, pixel logic.
/// Vừa hộp cài đặt nhỏ ở góc màn hình (460 px trừ lề).
/// Bề rộng mặc định; sân khấu thật rộng theo khung chứa (`set_width`).
pub const WIDTH: f32 = 400.0;
pub const HEIGHT: f32 = 250.0;
/// Mặt đất cách đáy khung.
pub const GROUND: f32 = HEIGHT - 44.0;
/// Tỉ lệ vẽ cố định, để nhân vật vừa khung dù người dùng chọn cỡ nào.
const SCALE: f32 = 1.45;

/// Một khung hình: ảnh nhân vật và chỗ đặt góc trên trái trong sân khấu.
pub struct Frame {
    pub image: Portrait,
    pub x: f32,
    pub y: f32,
    /// Co giãn ngang, dọc quanh điểm chạm đất `foot`; 1 là giữ nguyên.
    pub squash: (f32, f32),
    pub foot: (f32, f32),
}

impl Frame {
    /// Góc trên trái và cỡ ảnh sau khi co giãn quanh điểm chạm đất.
    pub fn placed(&self) -> (f32, f32, f32, f32) {
        let (sx, sy) = self.squash;
        let (fx, fy) = self.foot;
        (
            fx + (self.x - fx) * sx,
            fy + (self.y - fy) * sy,
            self.image.width as f32 * sx,
            self.image.height as f32 * sy,
        )
    }
}

/// Đổi loài: nhún xuống chừng này giây rồi đổi hình...
const SWAP_DOWN: f32 = 0.12;
/// ...rồi bật lên, nảy quá một chút, chừng này giây.
const SWAP_UP: f32 = 0.24;

/// Co giãn (ngang, dọc) ở giây `t` của lần đổi loài.
fn swap_squash(t: f32) -> (f32, f32) {
    let sy = if t < SWAP_DOWN {
        let u = t / SWAP_DOWN;
        1.0 - 0.55 * u * u
    } else {
        let u = ((t - SWAP_DOWN) / SWAP_UP).min(1.0) - 1.0;
        // Ra kiểu "back": vượt quá 1 một chút rồi về đúng 1.
        let (c1, c3) = (1.70158, 2.70158);
        0.45 + 0.55 * (1.0 + c3 * u * u * u + c1 * u * u)
    };
    // Giữ thể tích: dẹt xuống thì bè ra, vươn lên thì thon lại.
    (1.0 + (1.0 - sy) * 0.4, sy)
}

pub struct Stage {
    pet: Pet,
    renderer: CatRenderer,
    /// Chỗ nhân vật hướng tới, đóng vai con trỏ chuột.
    target: Vec2,
    /// Lần bấm đang chờ gửi vào nhân vật ở khung sau.
    tap: Option<Vec2>,
    /// Ngoại hình đích. Số đo dáng trên sân khấu nhích dần về đây, không nhảy bậc.
    goal: Appearance,
    /// Đang đổi loài: số giây đã qua. Hết nửa đầu mới đổi sang hình loài mới.
    swap: Option<f32>,
    /// Góc nhìn người dùng kéo xoay, radian. Chỉ đổi cách vẽ, không đổi hành vi.
    turn: f32,
    /// Hình ở khung trước thò sang trái, sang phải điểm chạm đất bao xa. Dùng để giữ cả
    /// hình trong sân khấu: gấu quay ngang, rồng xoè cánh rộng hơn nhiều so với chiều cao.
    reach: (f32, f32),
    /// Bề rộng sân khấu đang hiện, pixel.
    width: f32,
}

/// Góc nhìn mặc định: nghiêng ba phần tư về phía người xem.
pub const DEFAULT_TURN: f32 = -0.85;
/// Kéo một điểm ảnh thì xoay bấy nhiêu radian.
const TURN_PER_PX: f32 = 0.012;

fn pet_config(cfg: &Config, species: Species) -> PetConfig {
    let mut c = PetConfig::default().scaled(SCALE);
    cfg.tune(&mut c);
    c.toy = cfg.toy_kind();
    species.tune(&mut c);
    c
}

impl Stage {
    pub fn new(cfg: &Config) -> Self {
        let home = Vec2::new(WIDTH * 0.5, GROUND);
        let mut renderer = CatRenderer::new(SCALE, Palette::default());
        let look = miu_render::appearance(cfg);
        let species = look.species;
        renderer.set_appearance(look.clone());
        Self {
            pet: Pet::new(pet_config(cfg, species), home),
            renderer,
            target: home + Vec2::new(30.0, -40.0),
            tap: None,
            goal: look,
            swap: None,
            turn: DEFAULT_TURN,
            reach: (0.0, 0.0),
            width: WIDTH,
        }
    }

    /// Áp dụng cấu hình mới: ngoại hình, tốc độ, đồ chơi.
    pub fn configure(&mut self, cfg: &Config) {
        self.show(cfg, miu_render::appearance(cfg));
    }

    /// Cho sân khấu vẽ một ngoại hình bất kỳ, như bản nháp trong trình tạo nhân vật.
    pub fn show(&mut self, cfg: &Config, look: Appearance) {
        let species = look.species;
        let cur = self.renderer.appearance();
        if cur.species != species {
            // Đổi loài: con cũ nhún xuống, đổi hình ở đáy cú nhún, con mới bật lên.
            // Đang nhún dở mà đổi tiếp thì đi tiếp từ chỗ đang nhún.
            self.swap = Some(self.swap.filter(|&t| t < SWAP_DOWN).unwrap_or(0.0));
        } else if self.swap.is_some_and(|t| t < SWAP_DOWN) {
            // Chưa tới lúc đổi hình: đích mới sẽ được áp ở đáy cú nhún.
        } else if *cur != look {
            // Màu, hoa văn, phụ kiện đổi ngay; chỉ số đo dáng là chuyển dần.
            let shape = (cur.chubby, cur.ear_size, cur.eye_size, cur.tail_length);
            let mut now = look.clone();
            (now.chubby, now.ear_size, now.eye_size, now.tail_length) = shape;
            self.renderer.set_appearance(now);
        }
        self.goal = look;
        self.pet.set_config(pet_config(cfg, species));
    }

    /// Đang chuyển dáng dở dang về bản nháp, hoặc đang nhún đổi loài.
    fn morphing(&self) -> bool {
        self.swap.is_some() || *self.renderer.appearance() != self.goal
    }

    /// Chạy cú nhún đổi loài; trả về co giãn của khung này.
    fn step_swap(&mut self, dt: f32) -> (f32, f32) {
        let Some(t) = self.swap else {
            return (1.0, 1.0);
        };
        let next = t + dt;
        if t < SWAP_DOWN && next >= SWAP_DOWN {
            self.renderer.set_appearance(self.goal.clone());
        }
        if next >= SWAP_DOWN + SWAP_UP {
            self.swap = None;
            return (1.0, 1.0);
        }
        self.swap = Some(next);
        swap_squash(next)
    }

    /// Nhích số đo dáng về đích, đi gần hết quãng trong chừng 0,25 giây.
    fn ease_shape(&mut self, dt: f32) {
        // Đang nhún trước lúc đổi hình thì giữ nguyên con cũ.
        if self.swap.is_some_and(|t| t < SWAP_DOWN) || !self.morphing() {
            return;
        }
        let cur = self.renderer.appearance();
        let k = 1.0 - (-12.0 * dt).exp();
        let mut next = self.goal.clone();
        for (to, from) in [
            (&mut next.chubby, cur.chubby),
            (&mut next.ear_size, cur.ear_size),
            (&mut next.eye_size, cur.eye_size),
            (&mut next.tail_length, cur.tail_length),
        ] {
            let gap = *to - from;
            if gap.abs() > 0.002 {
                *to = from + gap * k;
            }
        }
        self.renderer.set_appearance(next);
    }

    /// Thông số hành vi của nhân vật đang đứng trên sân khấu.
    pub fn config(&self) -> &PetConfig {
        self.pet.config()
    }

    pub fn perform(&mut self, trick: Trick) {
        self.pet.perform(trick);
    }

    /// Đổi bề rộng sân khấu theo khung chứa; không hẹp hơn bề rộng mặc định.
    pub fn set_width(&mut self, width: f32) {
        self.width = width.max(WIDTH);
    }

    /// Cho nhân vật đi sang phía bên kia sân khấu.
    pub fn walk(&mut self) {
        let x = self.pet.position().x;
        // Đích nằm ngoài khung để nhân vật đi hẳn tới mép rồi dừng.
        let to = if x < self.width * 0.5 {
            self.width + 40.0
        } else {
            -40.0
        };
        self.target = Vec2::new(to, GROUND - 40.0);
    }

    /// Kéo ngang `dx` điểm ảnh để xoay góc nhìn.
    pub fn drag_turn(&mut self, dx: f32) {
        self.turn = (self.turn + dx * TURN_PER_PX).rem_euclid(std::f32::consts::TAU);
    }

    /// Trả góc nhìn về ba phần tư.
    pub fn reset_view(&mut self) {
        self.turn = DEFAULT_TURN;
    }

    #[cfg(test)]
    fn turn(&self) -> f32 {
        self.turn
    }

    /// Bấm vào sân khấu tại `(x, y)`: trúng nhân vật là vuốt ve.
    pub fn tap(&mut self, x: f32, y: f32) {
        self.tap = Some(Vec2::new(x, y));
    }

    /// Chạy tới khung sau rồi vẽ.
    pub fn step(&mut self, dt: f32) -> Frame {
        if let Some(at) = self.tap.take() {
            self.pet.update(dt * 0.5, Input::tap(at, Button::Left));
            self.pet.update(dt * 0.5, Input::at(at));
        } else {
            self.pet.update(dt, Input::at(self.target));
        }
        self.pet.drain_events().for_each(drop);
        let squash = self.step_swap(dt);
        self.ease_shape(dt);
        let h = self.pet.config().body_height * 0.9;
        let (left, right) = (self.reach.0.max(h) + 2.0, self.reach.1.max(h) + 2.0);
        self.pet.confine(
            Vec2::new(left, GROUND),
            Vec2::new(self.width - right, GROUND),
        );
        let (ox, oy) = self.renderer.origin_px();
        let pos = self.pet.position();
        let mut pose = *self.pet.pose();
        pose.heading += self.turn;
        let skel = self.pet.rig().skeleton().turned(self.turn);
        let pm = self.renderer.render_rig(&skel, &pose, 0.0, 0.0);
        // Cắt sát hình: ảnh nhỏ hơn nhiều lần, đẩy lên GPU ít hơn.
        let (image, cx, cy) = crop(pm.width(), pm.height(), pm.data(), 1);
        let x = pos.x - ox + cx as f32;
        let w = image.width as f32;
        self.reach = (pos.x - x, x + w - pos.x);
        Frame {
            // Khung đầu sau khi đổi dáng chưa kịp đẩy nhân vật vào: dời hình cho khỏi bị cắt.
            x: x.clamp(0.0, (self.width - w).max(0.0)),
            y: pos.y - oy + cy as f32,
            squash,
            foot: (pos.x, pos.y),
            image,
        }
    }

    /// Khoảng cách tới khung hình sau: nhân vật đứng yên thì vẽ thưa hơn.
    pub fn frame_interval(&self) -> Duration {
        if self.morphing() {
            return Duration::from_millis(16);
        }
        let ms = match self.pet.state() {
            State::Sleep => 100,
            State::Sit | State::Idle if self.pet.velocity().length() < 1.0 => 50,
            _ => 33,
        };
        Duration::from_millis(ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(stage: &mut Stage, seconds: f32) -> Frame {
        let mut frame = stage.step(0.0);
        for _ in 0..(seconds * 30.0) as usize {
            frame = stage.step(1.0 / 30.0);
        }
        frame
    }

    #[test]
    fn pet_stays_inside_the_stage_and_draws_something() {
        let mut stage = Stage::new(&Config::default());
        stage.walk();
        let f = run(&mut stage, 4.0);
        let p = stage.pet.position();
        assert!(p.x > 0.0 && p.x < WIDTH, "{p:?}");
        assert!(f.image.rgba.chunks_exact(4).any(|px| px[3] > 200));
    }

    #[test]
    fn sleeping_pet_is_drawn_less_often() {
        let mut stage = Stage::new(&Config::default());
        run(&mut stage, 0.5);
        let awake = stage.frame_interval();
        stage.perform(Trick::Sleep);
        run(&mut stage, 0.5);
        assert!(stage.frame_interval() > awake);
    }

    #[test]
    fn frames_are_cropped_tight() {
        let mut stage = Stage::new(&Config::default());
        let f = run(&mut stage, 1.0);
        let (w, h) = stage.renderer.size();
        assert!(
            f.image.width * f.image.height * 2 < w * h,
            "ảnh chưa được cắt"
        );
    }

    #[test]
    fn every_character_stays_whole_at_the_edges() {
        let roster = miu_render::Appearance::roster();
        for species in Species::ALL {
            let Some(character) = roster.iter().find(|c| c.look.species == species) else {
                continue;
            };
            let cfg = Config {
                name: character.name.to_string(),
                ..Config::default()
            };
            let mut stage = Stage::new(&cfg);
            for trick in Trick::ALL {
                stage.walk();
                stage.perform(trick);
                for _ in 0..60 {
                    let f = stage.step(1.0 / 30.0);
                    let right = f.x + f.image.width as f32;
                    assert!(
                        f.x >= 0.0 && right <= WIDTH + 0.5,
                        "{} {trick:?}: {}..{right}",
                        character.name,
                        f.x
                    );
                }
            }
        }
    }

    #[test]
    fn walking_crosses_the_stage() {
        let mut stage = Stage::new(&Config::default());
        stage.set_width(800.0);
        let start = stage.pet.position().x;
        stage.walk();
        run(&mut stage, 5.0);
        // Đi dạo là đi sang hẳn một bên (dừng cách đích một quãng như khi theo con trỏ).
        let x = stage.pet.position().x;
        assert!((x - start).abs() > 80.0, "từ {start} tới {x}");
    }

    #[test]
    fn shape_sliders_morph_smoothly() {
        let cfg = Config::default();
        let mut stage = Stage::new(&cfg);
        let start = stage.renderer.appearance().ear_size;
        let mut look = stage.goal.clone();
        look.ear_size = start + 0.4;
        stage.show(&cfg, look);
        // Ngay sau khi kéo: chưa nhảy tới đích, khung vẽ dày hơn.
        assert_eq!(stage.renderer.appearance().ear_size, start);
        assert_eq!(stage.frame_interval(), Duration::from_millis(16));
        stage.step(1.0 / 60.0);
        let mid = stage.renderer.appearance().ear_size;
        assert!(mid > start && mid < start + 0.4, "{mid}");
        run(&mut stage, 1.0);
        assert!(!stage.morphing());
        assert!((stage.renderer.appearance().ear_size - (start + 0.4)).abs() < 1e-6);
    }

    #[test]
    fn switching_species_squashes_then_pops() {
        let cfg = Config::default();
        let mut stage = Stage::new(&cfg);
        run(&mut stage, 0.5);
        let mut look = Appearance::from_name("Bánh Bao");
        look.chubby = stage.goal.chubby;
        let old = stage.renderer.appearance().species;
        assert_ne!(look.species, old);
        stage.show(&cfg, look.clone());
        // Đầu cú nhún: vẫn là con cũ, đang dẹt xuống.
        let f = stage.step(0.06);
        assert_eq!(stage.renderer.appearance().species, old);
        assert!(f.squash.1 < 1.0 && f.squash.0 > 1.0, "{:?}", f.squash);
        // Qua đáy cú nhún là thành loài mới, rồi về đúng cỡ.
        stage.step(0.08);
        assert_eq!(stage.renderer.appearance().species, look.species);
        let mut peak: f32 = 0.0;
        for _ in 0..20 {
            peak = peak.max(stage.step(1.0 / 60.0).squash.1);
        }
        assert!(peak > 1.0, "phải nảy quá một chút: {peak}");
        let f = run(&mut stage, 0.5);
        assert_eq!(f.squash, (1.0, 1.0));
        assert!(!stage.morphing());
    }

    #[test]
    fn squash_keeps_the_feet_on_the_ground() {
        let f = Frame {
            image: Portrait {
                width: 100,
                height: 80,
                rgba: Vec::new(),
            },
            x: 150.0,
            y: 120.0,
            squash: (1.2, 0.5),
            foot: (200.0, 200.0),
        };
        let (x, y, w, h) = f.placed();
        assert!((y + h - 200.0).abs() < 1e-3, "chân rời đất: {}", y + h);
        assert!((x + w * 0.5 - 200.0).abs() < 1e-3);
    }

    #[test]
    fn dragging_turns_the_view_and_reset_brings_it_back() {
        let mut stage = Stage::new(&Config::default());
        let before = run(&mut stage, 0.3);
        stage.drag_turn(120.0);
        assert!(
            (stage.turn() - (DEFAULT_TURN + 120.0 * TURN_PER_PX).rem_euclid(std::f32::consts::TAU))
                .abs()
                < 1e-4
        );
        let after = stage.step(1.0 / 60.0);
        assert_ne!(before.image.width, 0);
        assert_ne!(after.image.width, 0);
        stage.reset_view();
        assert_eq!(stage.turn(), DEFAULT_TURN);
    }

    #[test]
    fn tapping_the_pet_pets_it() {
        let mut stage = Stage::new(&Config::default());
        run(&mut stage, 1.0);
        let p = stage.pet.position();
        let on_body = p + Vec2::new(0.0, -stage.pet.config().body_height * 0.6);
        assert!(stage.pet.hits(on_body));
        stage.tap(on_body.x, on_body.y);
        stage.step(1.0 / 30.0);
        assert_eq!(stage.pet.state(), State::Petted);
    }
}
