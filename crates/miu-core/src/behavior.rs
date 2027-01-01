use std::f32::consts::{PI, TAU};

use crate::math::{Vec2, approach};
use crate::pose::Pose;

/// Trạng thái hành vi của thú cưng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Walk,
    Run,
    Sit,
    Sleep,
    Startled,
}

/// Thông số hành vi. Khoảng cách tính bằng pixel màn hình, thời gian bằng giây.
#[derive(Clone, Debug)]
pub struct PetConfig {
    /// Khoảng cách tới con trỏ mà thú cưng dừng lại.
    pub follow_distance: f32,
    /// Vùng giảm tốc trước khi dừng.
    pub slow_radius: f32,
    pub max_speed: f32,
    pub accel: f32,
    /// Tốc độ bắt đầu chuyển sang chạy.
    pub run_speed: f32,
    /// Dưới tốc độ này coi như đứng yên.
    pub still_speed: f32,
    /// Độ dài một bước chân, quyết định nhịp chân theo tốc độ.
    pub stride: f32,
    pub sit_after: f32,
    pub sleep_after: f32,
    /// Chiều cao từ chân tới giữa thân, dùng để đo cú bấm chuột.
    pub body_height: f32,
    pub startle_radius: f32,
    pub startle_time: f32,
    /// Con trỏ phải di chuyển tổng quãng này mới đánh thức được.
    pub wake_distance: f32,
}

impl Default for PetConfig {
    fn default() -> Self {
        Self {
            follow_distance: 70.0,
            slow_radius: 160.0,
            max_speed: 720.0,
            accel: 2400.0,
            run_speed: 360.0,
            still_speed: 20.0,
            stride: 55.0,
            sit_after: 2.5,
            sleep_after: 25.0,
            body_height: 45.0,
            startle_radius: 60.0,
            startle_time: 0.8,
            wake_distance: 150.0,
        }
    }
}

impl PetConfig {
    /// Nhân mọi khoảng cách theo tỉ lệ DPI hoặc kích thước nhân vật.
    pub fn scaled(mut self, k: f32) -> Self {
        for v in [
            &mut self.follow_distance,
            &mut self.slow_radius,
            &mut self.max_speed,
            &mut self.accel,
            &mut self.run_speed,
            &mut self.still_speed,
            &mut self.stride,
            &mut self.body_height,
            &mut self.startle_radius,
            &mut self.wake_distance,
        ] {
            *v *= k;
        }
        self
    }
}

/// Dữ liệu vào ở mỗi khung hình.
#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub cursor: Vec2,
    /// Vừa bấm chuột trái ở khung hình này.
    pub clicked: bool,
}

/// Một thú cưng: vị trí là điểm giữa hai chân trên mặt đất.
#[derive(Clone, Debug)]
pub struct Pet {
    cfg: PetConfig,
    pos: Vec2,
    vel: Vec2,
    facing: f32,
    state: State,
    state_time: f32,
    still_time: f32,
    wake_accum: f32,
    last_cursor: Vec2,
    blink_timer: f32,
    blink_t: Option<f32>,
    rng: u64,
    prev_vel: Vec2,
    accel_smooth: Vec2,
    tail_swing_v: f32,
    pose: Pose,
}

const BLINK_DURATION: f32 = 0.16;

impl Pet {
    pub fn new(cfg: PetConfig, pos: Vec2) -> Self {
        Self {
            cfg,
            pos,
            vel: Vec2::ZERO,
            facing: 1.0,
            state: State::Idle,
            state_time: 0.0,
            still_time: 0.0,
            wake_accum: 0.0,
            last_cursor: pos,
            blink_timer: 2.0,
            blink_t: None,
            rng: 0x9E37_79B9_7F4A_7C15,
            prev_vel: Vec2::ZERO,
            accel_smooth: Vec2::ZERO,
            tail_swing_v: 0.0,
            pose: Pose::default(),
        }
    }

    pub fn position(&self) -> Vec2 {
        self.pos
    }

    pub fn velocity(&self) -> Vec2 {
        self.vel
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn pose(&self) -> &Pose {
        &self.pose
    }

    pub fn config(&self) -> &PetConfig {
        &self.cfg
    }

    /// Tiến một bước mô phỏng `dt` giây.
    pub fn update(&mut self, dt: f32, input: Input) {
        let dt = dt.clamp(0.0, 0.1);
        let moved = (input.cursor - self.last_cursor).length();
        self.last_cursor = input.cursor;

        let to = input.cursor - self.pos;
        let dist = to.length();
        let body = self.pos + Vec2::new(0.0, -self.cfg.body_height);
        let near_click = input.clicked && (input.cursor - body).length() < self.cfg.startle_radius;

        self.state_time += dt;
        match self.state {
            State::Sleep => {
                self.vel = Vec2::ZERO;
                self.wake_accum += moved;
                if near_click {
                    self.enter(State::Startled);
                } else if self.wake_accum > self.cfg.wake_distance {
                    self.still_time = 0.0;
                    self.enter(State::Idle);
                }
            }
            State::Startled => {
                self.vel = self.vel * (-8.0 * dt).exp();
                if self.state_time >= self.cfg.startle_time {
                    self.still_time = 0.0;
                    self.enter(State::Idle);
                }
            }
            _ if near_click => {
                self.vel = Vec2::ZERO;
                self.enter(State::Startled);
            }
            _ => self.chase(dt, to, dist),
        }

        self.pos += self.vel * dt;
        self.update_pose(dt, to, dist);
    }

    fn enter(&mut self, state: State) {
        if self.state != state {
            self.state = state;
            self.state_time = 0.0;
            self.wake_accum = 0.0;
        }
    }

    fn chase(&mut self, dt: f32, to: Vec2, dist: f32) {
        let c = &self.cfg;
        let desired = if dist > c.follow_distance {
            let k = ((dist - c.follow_distance) / c.slow_radius).clamp(0.0, 1.0);
            to * (c.max_speed * k / dist)
        } else {
            Vec2::ZERO
        };
        self.vel += (desired - self.vel).clamp_length(c.accel * dt);

        let speed = self.vel.length();
        if self.vel.x.abs() > c.still_speed * 1.5 {
            self.facing = self.vel.x.signum();
        } else if speed < c.still_speed && to.x.abs() > c.follow_distance * 0.5 {
            self.facing = to.x.signum();
        }

        let next = if speed > c.run_speed {
            State::Run
        } else if speed > c.still_speed {
            State::Walk
        } else {
            State::Idle
        };
        if next == State::Idle {
            self.still_time += dt;
            let idle = if self.still_time > c.sleep_after {
                State::Sleep
            } else if self.still_time > c.sit_after {
                State::Sit
            } else {
                State::Idle
            };
            self.enter(idle);
        } else {
            self.still_time = 0.0;
            self.enter(next);
        }
    }

    fn next_random(&mut self) -> f32 {
        // xorshift64*: đủ cho hoạt ảnh, lại cho kết quả lặp lại được khi kiểm thử.
        self.rng ^= self.rng >> 12;
        self.rng ^= self.rng << 25;
        self.rng ^= self.rng >> 27;
        (self.rng.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / (1u64 << 24) as f32
    }

    fn update_pose(&mut self, dt: f32, to: Vec2, dist: f32) {
        let speed = self.vel.length();
        let c = &self.cfg;
        let (run_speed, stride) = (c.run_speed, c.stride);
        let walk_full = c.still_speed * 6.0;
        let state = self.state;
        let startle_on = state == State::Startled && self.state_time < c.startle_time * 0.7;

        // Gia tốc làm mượt, dùng cho nghiêng thân và lò xo đuôi.
        if dt > 0.0 {
            let a = (self.vel - self.prev_vel) * (1.0 / dt);
            self.accel_smooth.x = approach(self.accel_smooth.x, a.x, 10.0, dt);
            self.accel_smooth.y = approach(self.accel_smooth.y, a.y, 10.0, dt);
        }
        self.prev_vel = self.vel;
        let forward_accel = (self.accel_smooth.x * self.facing / c.accel).clamp(-1.0, 1.0);

        let p = &mut self.pose;
        p.time += dt;
        p.facing = approach(p.facing, self.facing, 16.0, dt);
        p.lean = approach(p.lean, forward_accel * 7.0, 8.0, dt);
        // Lò xo tắt dần: đuôi bị hất ngược khi tăng tốc rồi đung đưa về chỗ cũ.
        let target = -forward_accel;
        let force = (target - p.tail_swing) * 70.0 - self.tail_swing_v * 7.0;
        self.tail_swing_v += force * dt;
        p.tail_swing = (p.tail_swing + self.tail_swing_v * dt).clamp(-1.0, 1.0);
        p.gait_phase = (p.gait_phase + speed * dt / stride * TAU) % TAU;
        p.gait = approach(p.gait, (speed / walk_full).clamp(0.0, 1.0), 10.0, dt);
        let run_target = ((speed - run_speed * 0.8) / (run_speed * 0.6)).clamp(0.0, 1.0);
        p.run = approach(p.run, run_target, 6.0, dt);
        p.sit = approach(p.sit, f32::from(state == State::Sit), 5.0, dt);
        p.sleep = approach(p.sleep, f32::from(state == State::Sleep), 2.5, dt);
        p.startle = approach(p.startle, f32::from(startle_on), 18.0, dt);
        p.tail_phase += dt * (1.8 + 4.0 * p.gait + 4.0 * p.startle) * (1.0 - 0.8 * p.sleep);
        p.tail_phase %= TAU * 8.0;
        p.breath = (p.breath + dt * (2.4 - 1.1 * p.sleep)) % TAU;

        let look_target = if state == State::Sleep {
            Vec2::ZERO
        } else {
            to * (1.0 / (dist + walk_full * 4.0))
        };
        p.look.x = approach(p.look.x, look_target.x, 8.0, dt);
        p.look.y = approach(p.look.y, look_target.y, 8.0, dt);

        // Chớp mắt ngẫu nhiên mỗi 2–6 giây.
        let mut blink = 0.0;
        match self.blink_t {
            Some(t) if t < BLINK_DURATION => {
                blink = (PI * t / BLINK_DURATION).sin();
                self.blink_t = Some(t + dt);
            }
            Some(_) => self.blink_t = None,
            None => {
                self.blink_timer -= dt;
                if self.blink_timer <= 0.0 {
                    self.blink_t = Some(0.0);
                    self.blink_timer = 2.0 + 4.0 * self.next_random();
                }
            }
        }
        self.pose.blink = blink.max(self.pose.sleep);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn run(pet: &mut Pet, cursor: Vec2, seconds: f32) {
        let frames = (seconds / DT) as usize;
        for _ in 0..frames {
            pet.update(
                DT,
                Input {
                    cursor,
                    clicked: false,
                },
            );
        }
    }

    fn click(pet: &mut Pet, cursor: Vec2) {
        pet.update(
            DT,
            Input {
                cursor,
                clicked: true,
            },
        );
    }

    #[test]
    fn chases_a_far_cursor_and_stops_near_it() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let cursor = Vec2::new(800.0, 0.0);
        pet.update(
            DT,
            Input {
                cursor,
                clicked: false,
            },
        );
        run(&mut pet, cursor, 0.3);
        assert!(matches!(pet.state(), State::Walk | State::Run));
        assert!(pet.velocity().x > 0.0);

        run(&mut pet, cursor, 3.0);
        let dist = (cursor - pet.position()).length();
        let follow = pet.config().follow_distance;
        assert!(dist > follow * 0.8 && dist < follow * 1.5, "dist = {dist}");
    }

    #[test]
    fn sits_then_sleeps_when_left_alone() {
        let cfg = PetConfig::default();
        let (sit, sleep) = (cfg.sit_after, cfg.sleep_after);
        let mut pet = Pet::new(cfg, Vec2::ZERO);
        let cursor = Vec2::new(30.0, -40.0);
        run(&mut pet, cursor, sit + 0.5);
        assert_eq!(pet.state(), State::Sit);
        run(&mut pet, cursor, sleep - sit);
        assert_eq!(pet.state(), State::Sleep);
        run(&mut pet, cursor, 3.0);
        assert!(pet.pose().sleep > 0.9 && pet.pose().blink > 0.9);
    }

    #[test]
    fn click_on_the_pet_startles_it_but_a_far_click_does_not() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let on_body = Vec2::new(0.0, -45.0);
        run(&mut pet, on_body, 0.2);
        click(&mut pet, Vec2::new(400.0, 400.0));
        assert_ne!(pet.state(), State::Startled);

        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        run(&mut pet, on_body, 0.2);
        click(&mut pet, on_body);
        assert_eq!(pet.state(), State::Startled);
        run(&mut pet, on_body, 1.0);
        assert_ne!(pet.state(), State::Startled);
    }

    #[test]
    fn cursor_movement_wakes_a_sleeping_pet() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let here = Vec2::new(20.0, -30.0);
        run(&mut pet, here, 30.0);
        assert_eq!(pet.state(), State::Sleep);

        run(&mut pet, here + Vec2::new(40.0, 0.0), 0.1);
        assert_eq!(
            pet.state(),
            State::Sleep,
            "một cử động nhỏ chưa đủ đánh thức"
        );
        run(&mut pet, here + Vec2::new(300.0, 0.0), 0.1);
        assert_ne!(pet.state(), State::Sleep);
    }

    #[test]
    fn faces_the_direction_it_walks() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        run(&mut pet, Vec2::new(-600.0, 0.0), 1.0);
        assert!(pet.pose().facing < -0.9);
    }

    #[test]
    fn pose_values_stay_in_range() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        for i in 0..3000 {
            let t = i as f32 * DT;
            let cursor = Vec2::new((t * 0.7).sin() * 900.0, (t * 1.3).cos() * 300.0);
            pet.update(
                DT,
                Input {
                    cursor,
                    clicked: i % 400 == 0,
                },
            );
            let p = pet.pose();
            for v in [p.gait, p.run, p.sit, p.sleep, p.startle, p.blink] {
                assert!((0.0..=1.0).contains(&v), "ra ngoài 0..1: {v}");
            }
            assert!(p.look.length() <= 1.0);
            assert!(pet.position().x.is_finite());
        }
    }
}
