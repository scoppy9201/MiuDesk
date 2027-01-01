use std::f32::consts::{PI, TAU};

use crate::math::{Vec2, approach};
use crate::math3::{Vec3, angle_diff};
use crate::pose::Pose;
use crate::rig::Rig;

/// Trạng thái hành vi của thú cưng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Walk,
    Run,
    Sit,
    Sleep,
    Startled,
    /// Ngáp dài khi rảnh.
    Yawn,
    /// Liếm chân rửa mặt.
    Groom,
    /// Phục người, ngoáy mông trước khi vồ.
    Crouch,
    /// Đang nhảy vồ con trỏ.
    Pounce,
}

impl State {
    /// Các trạng thái "nghỉ": mèo không đuổi theo, có thể chuyển sang hành động rảnh rỗi.
    fn is_resting(self) -> bool {
        matches!(self, State::Idle | State::Sit | State::Yawn | State::Groom)
    }
}

/// Sự kiện phát ra trong một bước cập nhật, dùng để phát âm thanh hay hiệu ứng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Startled,
    Woke,
    Yawned,
    Pounced,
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
    /// Khoảng nghỉ giữa hai hành động rảnh rỗi (ngáp, liếm chân), giây.
    pub idle_action_every: (f32, f32),
    pub yawn_time: f32,
    pub groom_time: f32,
    /// Thời gian con trỏ lắc lư gần mèo để mèo nổi hứng vồ.
    pub pounce_interest: f32,
    pub crouch_time: f32,
    pub pounce_time: f32,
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
            idle_action_every: (4.0, 9.0),
            yawn_time: 1.8,
            groom_time: 2.8,
            pounce_interest: 0.7,
            crouch_time: 0.75,
            pounce_time: 0.38,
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
    idle_action_timer: f32,
    last_actions: [bool; 2],
    interest: f32,
    pounce_from: Vec2,
    pounce_to: Vec2,
    blink_timer: f32,
    blink_t: Option<f32>,
    rng: u64,
    prev_vel: Vec2,
    accel_smooth: Vec2,
    tail_swing_v: f32,
    events: Vec<Event>,
    pose: Pose,
    rig: Rig,
    /// Vị trí ở khung hình trước, để tính quãng đường cho quán tính của bộ xương.
    rig_pos: Vec2,
}

const BLINK_DURATION: f32 = 0.16;
/// Kích thước thiết kế gốc của `body_height`; dùng để đổi pixel màn hình ra đơn vị bộ xương.
const DESIGN_BODY_HEIGHT: f32 = 45.0;
/// Hệ số co của mặt đất khi đổi chuyển động dọc màn hình thành đi vào sâu.
const GROUND_DEPTH: f32 = 0.62;
/// Góc quay mặt về phía người xem, lệch 3/4 sang trái hoặc phải.
const FACE_VIEWER_RIGHT: f32 = -0.82;
const FACE_VIEWER_LEFT: f32 = -2.32;

impl Pet {
    pub fn new(cfg: PetConfig, pos: Vec2) -> Self {
        let first_action = cfg.idle_action_every.0;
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
            idle_action_timer: first_action,
            last_actions: [true, false],
            interest: 0.0,
            pounce_from: pos,
            pounce_to: pos,
            blink_timer: 2.0,
            blink_t: None,
            rng: 0x9E37_79B9_7F4A_7C15,
            prev_vel: Vec2::ZERO,
            accel_smooth: Vec2::ZERO,
            tail_swing_v: 0.0,
            events: Vec::new(),
            pose: Pose::default(),
            rig: Rig::default(),
            rig_pos: pos,
        }
    }

    /// Bộ xương 3D đã qua lò xo, theo đơn vị thiết kế.
    pub fn rig(&self) -> &Rig {
        &self.rig
    }

    /// Số pixel màn hình cho một đơn vị bộ xương.
    pub fn scale(&self) -> f32 {
        self.cfg.body_height / DESIGN_BODY_HEIGHT * crate::rig::PIXELS_PER_UNIT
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

    /// Đổi thông số (kích thước, tốc độ) mà không làm mất vị trí và trạng thái.
    pub fn set_config(&mut self, cfg: PetConfig) {
        self.cfg = cfg;
    }

    /// Mèo đang gừ gừ (khi ngủ).
    pub fn is_purring(&self) -> bool {
        self.state == State::Sleep && self.pose.sleep > 0.6
    }

    /// Lấy và xoá các sự kiện phát sinh từ lần gọi trước.
    pub fn drain_events(&mut self) -> std::vec::Drain<'_, Event> {
        self.events.drain(..)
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
                    self.startle();
                } else if self.wake_accum > self.cfg.wake_distance {
                    self.still_time = 0.0;
                    self.events.push(Event::Woke);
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
            State::Crouch => {
                self.vel = self.vel * (-12.0 * dt).exp();
                self.face(to.x);
                if near_click {
                    self.startle();
                } else if dist > self.cfg.follow_distance * 2.5 {
                    self.chase(dt, to, dist);
                } else if self.state_time >= self.cfg.crouch_time {
                    // Vồ tới ngay trước con trỏ, không đè lên nó.
                    let reach = (dist - self.cfg.follow_distance * 0.3).max(0.0);
                    self.pounce_from = self.pos;
                    self.pounce_to = self.pos + to * (reach / dist.max(1.0));
                    self.events.push(Event::Pounced);
                    self.enter(State::Pounce);
                }
            }
            State::Pounce => {
                let t = (self.state_time / self.cfg.pounce_time).min(1.0);
                let eased = 1.0 - (1.0 - t) * (1.0 - t);
                let next = self.pounce_from + (self.pounce_to - self.pounce_from) * eased;
                self.vel = if dt > 0.0 {
                    (next - self.pos) * (1.0 / dt)
                } else {
                    Vec2::ZERO
                };
                self.pos = next;
                if t >= 1.0 {
                    self.vel = Vec2::ZERO;
                    self.interest = 0.0;
                    self.still_time = 0.0;
                    self.enter(State::Idle);
                }
            }
            _ if near_click => self.startle(),
            State::Yawn | State::Groom => {
                self.vel = self.vel * (-10.0 * dt).exp();
                let length = if self.state == State::Yawn {
                    self.cfg.yawn_time
                } else {
                    self.cfg.groom_time
                };
                self.still_time += dt;
                if dist > self.cfg.follow_distance * 1.6 {
                    self.chase(dt, to, dist);
                } else if self.still_time > self.cfg.sleep_after {
                    self.enter(State::Sleep);
                } else if self.state_time >= length {
                    let rest = self.resting_state();
                    self.enter(rest);
                } else {
                    self.watch_for_play(dt, moved, dist);
                }
            }
            _ => {
                self.chase(dt, to, dist);
                if self.state.is_resting() {
                    self.watch_for_play(dt, moved, dist);
                    self.maybe_idle_action(dt);
                }
            }
        }

        if self.state != State::Pounce {
            self.pos += self.vel * dt;
        }
        self.update_pose(dt, to, dist);
    }

    fn enter(&mut self, state: State) {
        if self.state != state {
            self.state = state;
            self.state_time = 0.0;
            self.wake_accum = 0.0;
        }
    }

    fn startle(&mut self) {
        self.vel = Vec2::ZERO;
        self.interest = 0.0;
        self.events.push(Event::Startled);
        self.enter(State::Startled);
    }

    fn face(&mut self, dx: f32) {
        if dx.abs() > 1.0 {
            self.facing = dx.signum();
        }
    }

    fn resting_state(&self) -> State {
        if self.still_time > self.cfg.sit_after {
            State::Sit
        } else {
            State::Idle
        }
    }

    /// Con trỏ lắc lư ngay cạnh mèo đủ lâu thì mèo phục xuống chuẩn bị vồ.
    fn watch_for_play(&mut self, dt: f32, moved: f32, dist: f32) {
        let c = &self.cfg;
        let speed = if dt > 0.0 { moved / dt } else { 0.0 };
        let near = dist < c.follow_distance * 1.4;
        let jiggling = speed > c.still_speed * 3.0 && speed < c.max_speed * 2.0;
        if near && jiggling {
            self.interest += dt;
        } else {
            self.interest = (self.interest - dt * 0.5).max(0.0);
        }
        if self.interest >= c.pounce_interest {
            self.interest = 0.0;
            self.enter(State::Crouch);
        }
    }

    fn maybe_idle_action(&mut self, dt: f32) {
        self.idle_action_timer -= dt;
        if self.idle_action_timer > 0.0 || self.still_time < 1.5 {
            return;
        }
        let (lo, hi) = self.cfg.idle_action_every;
        self.idle_action_timer = lo + (hi - lo) * self.next_random();
        // Bốc ngẫu nhiên, nhưng không lặp một động tác quá hai lần liền.
        let mut yawn = self.next_random() < 0.45;
        if self.last_actions == [yawn, yawn] {
            yawn = !yawn;
        }
        self.last_actions = [self.last_actions[1], yawn];
        if yawn {
            self.events.push(Event::Yawned);
            self.enter(State::Yawn);
        } else {
            self.enter(State::Groom);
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
            // Đang ngáp hay liếm chân thì để hết động tác rồi mới đổi.
            if !matches!(self.state, State::Yawn | State::Groom) || idle == State::Sleep {
                self.enter(idle);
            }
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
        let speed = if self.state == State::Pounce {
            0.0
        } else {
            self.vel.length()
        };
        let c = &self.cfg;
        let (run_speed, stride) = (c.run_speed, c.stride);
        let walk_full = c.still_speed * 6.0;
        let state = self.state;
        let t = self.state_time;
        let startle_on = state == State::Startled && t < c.startle_time * 0.7;
        // Ngáp: há dần, giữ, rồi khép lại.
        let yawn_target = if state == State::Yawn {
            (PI * (t / c.yawn_time).min(1.0)).sin().powf(0.6)
        } else {
            0.0
        };
        let hop = if state == State::Pounce {
            (PI * (t / c.pounce_time).min(1.0)).sin()
        } else {
            0.0
        };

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
        let sitting = state == State::Sit || (state == State::Groom && p.sit > 0.5);
        p.sit = approach(p.sit, f32::from(sitting), 5.0, dt);
        p.sleep = approach(p.sleep, f32::from(state == State::Sleep), 2.5, dt);
        p.startle = approach(p.startle, f32::from(startle_on), 18.0, dt);
        p.yawn = approach(p.yawn, yawn_target, 12.0, dt);
        p.groom = approach(p.groom, f32::from(state == State::Groom), 6.0, dt);
        p.crouch = approach(p.crouch, f32::from(state == State::Crouch), 10.0, dt);
        p.hop = hop;
        p.tail_phase +=
            dt * (1.8 + 4.0 * p.gait + 4.0 * p.startle + 6.0 * p.crouch) * (1.0 - 0.8 * p.sleep);
        p.tail_phase %= TAU * 8.0;
        p.breath = (p.breath + dt * (2.4 - 1.1 * p.sleep)) % TAU;

        let look_target = if matches!(state, State::Sleep | State::Groom | State::Yawn) {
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
        let p = &mut self.pose;
        let squint = (p.yawn * 1.3).min(1.0).max(p.groom * 0.9);
        p.blink = blink.max(p.sleep).max(squint);

        self.update_heading(dt, to, speed);
        let scale = self.scale().max(1e-3);
        let moved = self.pos - self.rig_pos;
        self.rig_pos = self.pos;
        let ground = Vec3::new(moved.x / scale, -moved.y / (scale * GROUND_DEPTH), 0.0);
        self.rig.update(dt, &self.pose, self.state, ground);
    }

    /// Hướng mặt 3D: quay theo hướng chạy như bị dắt dây, quay về phía người xem khi
    /// đứng yên, và khi phải quay ngược chiều thì luôn quay qua phía trước để thấy mặt.
    fn update_heading(&mut self, dt: f32, to: Vec2, speed: f32) {
        let c = &self.cfg;
        let toward = |d: Vec2| (-d.y / GROUND_DEPTH).atan2(d.x);
        let side = if to.x >= 0.0 {
            FACE_VIEWER_RIGHT
        } else {
            FACE_VIEWER_LEFT
        };
        let target = match self.state {
            State::Crouch | State::Pounce => Some(toward(to)),
            State::Sleep | State::Startled => None,
            _ if speed > c.still_speed * 1.5 => Some(toward(self.vel)),
            _ if self.still_time > 0.35 => Some(side),
            _ => None,
        };
        let Some(target) = target else { return };
        let current = self.pose.heading;
        let mut d = angle_diff(current, target);
        if d.abs() > 2.2 {
            // Đường ngắn mà đi qua phía sau lưng thì đổi sang đường vòng qua phía trước.
            let front = angle_diff(current, -std::f32::consts::FRAC_PI_2);
            let passes_front = front.signum() == d.signum() && front.abs() <= d.abs();
            if !passes_front {
                d -= d.signum() * std::f32::consts::TAU;
            }
        }
        let step = (d * (1.0 - (-9.0 * dt).exp())).clamp(-12.0 * dt, 12.0 * dt);
        self.pose.heading = angle_diff(0.0, current + step);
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

    /// Chạy và ghi lại mọi trạng thái đã đi qua.
    fn states_seen(pet: &mut Pet, cursor: impl Fn(f32) -> Vec2, seconds: f32) -> Vec<State> {
        let mut seen = Vec::new();
        for i in 0..(seconds / DT) as usize {
            pet.update(
                DT,
                Input {
                    cursor: cursor(i as f32 * DT),
                    clicked: false,
                },
            );
            if seen.last() != Some(&pet.state()) {
                seen.push(pet.state());
            }
        }
        seen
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
        assert!(pet.is_purring());
    }

    #[test]
    fn yawns_and_grooms_while_resting() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let seen = states_seen(&mut pet, |_| Vec2::new(30.0, -40.0), 24.0);
        assert!(seen.contains(&State::Yawn), "{seen:?}");
        assert!(seen.contains(&State::Groom), "{seen:?}");
        assert!(
            !seen.contains(&State::Walk),
            "không được tự đi lung tung: {seen:?}"
        );
        let events: Vec<_> = pet.drain_events().collect();
        assert!(events.contains(&Event::Yawned));
        assert_eq!(
            pet.drain_events().count(),
            0,
            "sự kiện chỉ lấy được một lần"
        );
    }

    #[test]
    fn jiggling_the_cursor_nearby_makes_it_pounce() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let rest = Vec2::new(60.0, -20.0);
        run(&mut pet, rest, 1.0);
        let jiggle = |t: f32| rest + Vec2::new((t * 25.0).sin() * 12.0, (t * 31.0).cos() * 8.0);
        let before = (rest - pet.position()).length();
        let seen = states_seen(&mut pet, jiggle, 2.5);
        assert!(seen.contains(&State::Crouch), "{seen:?}");
        assert!(seen.contains(&State::Pounce), "{seen:?}");
        assert!(pet.drain_events().any(|e| e == Event::Pounced));
        let after = (rest - pet.position()).length();
        assert!(
            after < before,
            "vồ phải tiến lại gần con trỏ: {before} → {after}"
        );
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
        assert!(pet.drain_events().any(|e| e == Event::Startled));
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
        pet.drain_events().for_each(drop);
        run(&mut pet, here + Vec2::new(300.0, 0.0), 0.1);
        assert_ne!(pet.state(), State::Sleep);
        assert!(pet.drain_events().any(|e| e == Event::Woke));
    }

    #[test]
    fn faces_the_direction_it_walks() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        run(&mut pet, Vec2::new(-600.0, 0.0), 1.0);
        assert!(pet.pose().facing < -0.9);
    }

    fn heading_after(pet: &mut Pet, cursor: Vec2, seconds: f32) -> f32 {
        run(pet, cursor, seconds);
        pet.pose().heading
    }

    #[test]
    fn heading_follows_the_walking_direction() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let h = heading_after(&mut pet, Vec2::new(900.0, 0.0), 0.8);
        assert!(h.abs() < 0.3, "đi sang phải: {h}");
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let h = heading_after(&mut pet, Vec2::new(-900.0, 0.0), 0.8);
        assert!(h.abs() > std::f32::consts::PI - 0.3, "đi sang trái: {h}");
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let h = heading_after(&mut pet, Vec2::new(0.0, 900.0), 0.8);
        assert!(
            (h + std::f32::consts::FRAC_PI_2).abs() < 0.3,
            "đi xuống màn hình là đi về phía người xem: {h}"
        );
    }

    #[test]
    fn resting_cat_turns_to_face_the_viewer() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let h = heading_after(&mut pet, Vec2::new(40.0, -30.0), 2.0);
        assert!(h.sin() < -0.6, "đứng yên phải quay mặt ra: {h}");
        assert!(h.cos() > 0.0, "nghiêng về phía con trỏ bên phải: {h}");
    }

    #[test]
    fn turning_around_goes_through_the_front() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        run(&mut pet, Vec2::new(900.0, 0.0), 1.0);
        let mut most_front = 0.0_f32;
        let mut most_back = 0.0_f32;
        let here = pet.position();
        for _ in 0..90 {
            pet.update(
                DT,
                Input {
                    cursor: here + Vec2::new(-900.0, 0.0),
                    clicked: false,
                },
            );
            let s = pet.pose().heading.sin();
            most_front = most_front.min(s);
            most_back = most_back.max(s);
        }
        assert!(pet.pose().heading.cos() < -0.8, "phải quay hẳn sang trái");
        assert!(most_front < -0.9, "phải quay qua phía trước: {most_front}");
        assert!(
            most_back < 0.3,
            "không được quay lưng lại người xem: {most_back}"
        );
    }

    #[test]
    fn rig_stays_finite_and_grounded_over_a_long_run() {
        let mut pet = Pet::new(PetConfig::default().scaled(1.5), Vec2::ZERO);
        for i in 0..4000 {
            let t = i as f32 * DT;
            let cursor = match (i / 500) % 3 {
                0 => Vec2::new((t * 0.9).sin() * 1200.0, (t * 1.7).cos() * 500.0),
                1 => pet.position() + Vec2::new(60.0 + (t * 25.0).sin() * 14.0, -25.0),
                _ => pet.position() + Vec2::new(40.0, -30.0),
            };
            pet.update(
                DT,
                Input {
                    cursor,
                    clicked: i % 900 == 450,
                },
            );
            for p in pet.rig().skeleton().points() {
                assert!(p.is_finite(), "khớp NaN ở {:?}", pet.state());
                assert!(
                    p.z > -1.0 && p.z < 140.0,
                    "khớp bay khỏi khung: {p:?} ở {:?}",
                    pet.state()
                );
            }
        }
    }

    #[test]
    fn pose_values_stay_in_range() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        for i in 0..6000 {
            let t = i as f32 * DT;
            // Xen kẽ chạy xa, lắc lư gần và đứng yên để đi qua mọi trạng thái.
            let cursor = match (i / 600) % 3 {
                0 => Vec2::new((t * 0.7).sin() * 900.0, (t * 1.3).cos() * 300.0),
                1 => pet.position() + Vec2::new(50.0 + (t * 25.0).sin() * 12.0, -20.0),
                _ => pet.position() + Vec2::new(40.0, -30.0),
            };
            pet.update(
                DT,
                Input {
                    cursor,
                    clicked: i % 700 == 0,
                },
            );
            let p = pet.pose();
            for v in [
                p.gait, p.run, p.sit, p.sleep, p.startle, p.blink, p.yawn, p.groom, p.crouch, p.hop,
            ] {
                assert!(
                    (0.0..=1.0).contains(&v),
                    "ra ngoài 0..1: {v} ở {:?}",
                    pet.state()
                );
            }
            assert!(p.look.length() <= 1.0);
            assert!(pet.position().x.is_finite());
        }
    }

    #[test]
    fn rig_scale_matches_the_pixels_per_unit() {
        let pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        assert!((pet.scale() - crate::rig::PIXELS_PER_UNIT).abs() < 1e-6);
        let big = Pet::new(PetConfig::default().scaled(2.0), Vec2::ZERO);
        assert!((big.scale() - 2.0 * crate::rig::PIXELS_PER_UNIT).abs() < 1e-5);
    }
}
